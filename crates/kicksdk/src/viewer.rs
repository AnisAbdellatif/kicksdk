//! Viewer presence: how kick.com's player makes a viewer count.
//!
//! Kick does not count video segment fetches. Its web player opens a second
//! socket next to the video, `wss://websockets.kick.com/viewer/v1/connect`,
//! says which livestream it is watching and keeps the socket alive; the live
//! count is made from those sockets (`docs/KICK.md` §6.5, recorded 2026-12-08).
//! A player that only pulls HLS is never one of them.
//!
//! This is for a **real viewer's player**: one socket per stream actually
//! being watched, open only while it plays, closed when it stops. It is not a
//! way to add viewers; nothing here repeats, fans out or hides the client.
//!
//! The steps, all of which need `Origin: https://kick.com` on the socket
//! ([`REQUIRED_ORIGIN`]):
//!
//! 1. Get the **client token**: Kick's own front end sends it as
//!    `X-CLIENT-TOKEN` and ships it inside its JavaScript, as the default of
//!    the `NEXT_PUBLIC_WEBSOCKET_CLIENT_TOKEN` setting. Nothing here embeds
//!    it, because Kick can change it: [`page_request`] fetches a channel page,
//!    [`bundle_urls`] lists the scripts it loads, and [`find_client_token`]
//!    reads the token out of the one that has it. Keep the result for the
//!    process and look again only when [`parse_token`] says 401/403.
//! 2. [`watch_request`] / [`parse_watch`]: which livestream the channel is on
//!    right now (its ids), or an error if it is not live. Ask again on every
//!    connection: a stream that restarted has new ids.
//! 3. [`token_request`] / [`parse_token`]: the connection token. No login.
//! 4. Open [`connect_url`] and drive a [`Session`]: send what it asks, give it
//!    what arrives, call [`Session::tick`] about once a second.
//! 5. When the socket ends, wait with [`crate::realtime::Backoff`] and start
//!    again from step 2. Step 1's answer is still good unless step 3 refused it.
//!
//! What a [`Session`] sends is what the recorded web player sent, no more:
//! the watch event once, a channel handshake every 15 s and a ping every 30 s.

use crate::http::{self, Endpoints, Error, Method, Request};
use crate::ids::ChannelId;
use crate::lenient::string;
use serde::{Deserialize, Serialize};
use serde_json::json;

/// The Origin the presence socket and its token endpoint expect.
pub const REQUIRED_ORIGIN: &str = crate::realtime::REQUIRED_ORIGIN;
/// How often the web player repeats its channel handshake (milliseconds).
pub const HANDSHAKE_EVERY_MS: u64 = 15_000;
/// How often it pings (milliseconds).
pub const PING_EVERY_MS: u64 = 30_000;
/// How long a ping may go unanswered before the connection counts as dead.
pub const PONG_GRACE_MS: u64 = 20_000;

/// The setting Kick's bundle carries the client token under.
const TOKEN_KEY: &str = "NEXT_PUBLIC_WEBSOCKET_CLIENT_TOKEN";

/// Kick's channel page, which lists the scripts the player runs. `slug` is the
/// channel's. The answer is HTML: give it to [`bundle_urls`].
pub fn page_request(endpoints: &Endpoints, slug: &str) -> Result<Request, Error> {
    let url = format!("{}/{}", endpoints.website.trim_end_matches('/'), http::segment("channel", slug)?);
    let mut req = Request::new(Method::Get, url);
    req.headers[0].1 = "text/html".into();
    Ok(req)
}

/// The scripts a page loads from Kick (`…/_next/static/chunks/<name>.js`),
/// absolute, in page order, each once. Anything off `kick.com` and its
/// subdomains is left out, and so is anything not `https`: the host fetches
/// what this returns, so it must not return a URL a page can aim elsewhere.
pub fn bundle_urls(html: &str) -> Vec<String> {
    const MARK: &str = "/_next/static/chunks/";
    let mut out: Vec<String> = Vec::new();
    let mut from = 0;
    while let Some(i) = html[from..].find(MARK).map(|i| i + from) {
        from = i + MARK.len();
        let start = html[..i].rfind("https://").filter(|s| html[*s..i].bytes().all(url_byte));
        let Some(start) = start else { continue };
        let name_end = html[from..].bytes().position(|b| !(b.is_ascii_alphanumeric() || b"_-.".contains(&b)));
        let name_end = from + name_end.unwrap_or(html.len() - from);
        if !html[from..name_end].ends_with(".js") {
            continue;
        }
        let mut end = name_end;
        if html[end..].starts_with('?') {
            end +=
                1 + html[end + 1..].bytes().position(|b| !(url_byte(b) && b != b'/')).unwrap_or(html.len() - end - 1);
        }
        let url = &html[start..end];
        if kick_host(url) && !out.iter().any(|u| u == url) {
            out.push(url.to_owned());
        }
    }
    out
}

fn url_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b"-._~:/?#[]@!$&'()*+,;=%".contains(&b)
}

fn kick_host(url: &str) -> bool {
    let host = url.strip_prefix("https://").and_then(|r| r.split(['/', '?', '#']).next()).unwrap_or("");
    host == "kick.com" || host.strip_suffix(".kick.com").is_some_and(|h| !h.is_empty() && !h.contains('@'))
}

/// The client token inside one of Kick's scripts, if it is the one that has
/// it: the quoted default after `NEXT_PUBLIC_WEBSOCKET_CLIENT_TOKEN`.
///
/// Nothing but the key's name is assumed, not the file it is in, the
/// minifier's variable names or the token's length; only that the value is a
/// short run of printable characters with no whitespace.
pub fn find_client_token(js: &str) -> Option<String> {
    let mut from = 0;
    while let Some(i) = js[from..].find(TOKEN_KEY).map(|i| i + from) {
        from = i + TOKEN_KEY.len();
        // `…TOKEN:n.z.string().optional().default("<value>")`: the value is the
        // first quoted string after `default(`, and no other setting may start
        // in between (the next key's default is not this key's).
        let window = &js[from..(from + 160).min(js.len())];
        let Some(at) = window.find("default(\"") else { continue };
        if window[..at].contains("NEXT_PUBLIC_") {
            continue;
        }
        let rest = &window[at + "default(\"".len()..];
        let Some(close) = rest.find('"') else { continue };
        let value = &rest[..close];
        if (16..=256).contains(&value.len()) && value.bytes().all(|b| b.is_ascii_graphic() && b != b'\\') {
            return Some(value.to_owned());
        }
    }
    None
}

/// The connection token for a presence socket. `client_token` is Kick's
/// front-end token (see the module docs); one with a control character is
/// refused.
pub fn token_request(endpoints: &Endpoints, client_token: &str) -> Result<Request, Error> {
    http::header_value(client_token).map_err(|_| Error::Invalid("the client token has a control character".into()))?;
    let url = format!("{}/token", endpoints.viewer.trim_end_matches('/'));
    Ok(Request::new(Method::Get, url)
        .header("x-client-token", client_token)
        .header("origin", REQUIRED_ORIGIN)
        .header("referer", format!("{REQUIRED_ORIGIN}/")))
}

/// The connection token from a [`token_request`] answer. A 401 or 403 means
/// the client token is stale: look for it again.
pub fn parse_token(status: u16, body: &str) -> Result<String, Error> {
    let data = http::data(status, body)?;
    string(&data, "token").filter(|t| !t.is_empty()).ok_or_else(|| Error::shape("no `token`"))
}

/// The socket to open for `token`: `wss://websockets.kick.com/viewer/v1/connect?token=…`.
/// The token is percent-encoded. The host must send `Origin:` [`REQUIRED_ORIGIN`].
pub fn connect_url(endpoints: &Endpoints, token: &str) -> Result<String, Error> {
    http::header_value(token).map_err(|_| Error::Invalid("the token has a control character".into()))?;
    let base = endpoints.viewer.trim_end_matches('/');
    let base = base.strip_prefix("https://").map_or_else(|| base.to_owned(), |r| format!("wss://{r}"));
    Ok(format!("{base}/connect?token={}", http::encode(token)))
}

/// The channel's current livestream: `GET kick.com/api/v2/channels/<slug>/info`.
/// Not the plain `/channels/<slug>` that [`crate::website::channel_request`]
/// reads: that one's `livestream` has no `vod_id`, which the presence socket
/// names the stream by (recorded 2026-12-08, `docs/KICK.md` §6.5).
pub fn watch_request(endpoints: &Endpoints, slug: &str) -> Result<Request, Error> {
    let path = format!("/channels/{}/info", http::segment("slug", slug)?);
    Ok(Request::new(Method::Get, format!("{}/api/v2{path}", endpoints.website.trim_end_matches('/'))))
}

/// Reads a [`watch_request`] answer. A channel that is not live is an
/// `Error::Shape("the channel is not live")`, not a [`Watch`] with holes.
pub fn parse_watch(status: u16, body: &str) -> Result<Watch, Error> {
    let v = http::json(status, body)?;
    let live = crate::lenient::get(&v, "livestream")
        .filter(|l| l.is_object())
        .ok_or_else(|| Error::shape("the channel is not live"))?;
    let channel = crate::lenient::uint(&v, "id").ok_or_else(|| Error::shape("no channel `id`"))?;
    let id = crate::lenient::uint(live, "id").ok_or_else(|| Error::shape("no `livestream.id`"))?;
    let uuid =
        string(live, "vod_id").filter(|u| !u.is_empty()).ok_or_else(|| Error::shape("no `livestream.vod_id`"))?;
    Watch::new(ChannelId(channel), id, &uuid)
}

/// The livestream a viewer is watching, as Kick names it. All three come from
/// one answer, [`watch_request`]'s: `id`, `livestream.id`, `livestream.vod_id`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Watch {
    /// The channel.
    pub channel_id: ChannelId,
    /// The livestream's numeric id.
    pub livestream_id: u64,
    /// The livestream's UUID (`vod_id`).
    pub livestream_uuid: String,
}

impl Watch {
    /// A watch of `livestream_uuid`, refused if the UUID is empty.
    pub fn new(channel_id: ChannelId, livestream_id: u64, livestream_uuid: &str) -> Result<Self, Error> {
        if livestream_uuid.is_empty() {
            return Err(Error::Invalid("the livestream has no UUID (is the channel live?)".into()));
        }
        Ok(Self { channel_id, livestream_id, livestream_uuid: livestream_uuid.to_owned() })
    }
}

/// What the host should do next.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "action", rename_all = "snake_case")]
#[non_exhaustive]
pub enum Action {
    /// Send this text frame.
    Send {
        /// The frame.
        text: String,
    },
    /// Close the socket and reconnect: the server stopped answering.
    Close {
        /// Why, for a log line.
        reason: String,
    },
}

/// One presence connection's state: which frames are due. It is plain data
/// (`Serialize`/`Deserialize`), so a binding without a handle type keeps it
/// as JSON between calls (`viewer.open`, `viewer.receive`, `viewer.tick`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    watch: Watch,
    opened: bool,
    last_handshake: u64,
    last_ping: u64,
    ping_sent: Option<u64>,
}

impl Session {
    /// A session for `watch`. Nothing is due until [`open`](Self::open).
    pub fn new(watch: Watch) -> Self {
        Self { watch, opened: false, last_handshake: 0, last_ping: 0, ping_sent: None }
    }

    /// The socket is open at `now` (milliseconds, any clock that does not go
    /// back): say what is being watched, once per connection.
    pub fn open(&mut self, now: u64) -> Vec<Action> {
        self.opened = true;
        self.last_handshake = now;
        self.last_ping = now;
        self.ping_sent = None;
        let w = &self.watch;
        vec![
            send(json!({"type": "user_event", "data": {"message": {
                "name": "tracking.user.watch.livestream",
                "channel_id": w.channel_id.0,
                "livestream_id": w.livestream_id,
                "vod_id": w.livestream_uuid,
            }}})),
            self.handshake(),
        ]
    }

    /// A frame arrived. Only `pong` matters; the rest is ignored.
    pub fn receive(&mut self, text: &str) -> Vec<Action> {
        if serde_json::from_str::<serde_json::Value>(text).is_ok_and(|v| v["type"] == "pong") {
            self.ping_sent = None;
        }
        Vec::new()
    }

    /// Time has passed: send the handshake or ping that is due, or ask to
    /// close when a ping has gone unanswered for [`PONG_GRACE_MS`]. Call it
    /// about once a second.
    pub fn tick(&mut self, now: u64) -> Vec<Action> {
        if !self.opened {
            return Vec::new();
        }
        if self.ping_sent.is_some_and(|at| now.saturating_sub(at) >= PONG_GRACE_MS) {
            self.opened = false;
            return vec![Action::Close { reason: "no pong".into() }];
        }
        let mut out = Vec::new();
        // Ping first when both are due, as the recorded player did.
        if self.ping_sent.is_none() && now.saturating_sub(self.last_ping) >= PING_EVERY_MS {
            self.last_ping = now;
            self.ping_sent = Some(now);
            out.push(send(json!({"type": "ping"})));
        }
        if now.saturating_sub(self.last_handshake) >= HANDSHAKE_EVERY_MS {
            self.last_handshake = now;
            out.push(self.handshake());
        }
        out
    }

    fn handshake(&self) -> Action {
        // `channelId` is a string here and a number in the watch event, as recorded.
        send(
            json!({"type": "channel_handshake", "data": {"message": {"channelId": self.watch.channel_id.0.to_string()}}}),
        )
    }
}

/// The socket opened at `now`: a new [`Session`] for `watch` and what to send.
/// The same as [`Session::new`] and [`Session::open`], as plain data in and
/// out for the bindings that keep the state as JSON.
pub fn open(watch: Watch, now: u64) -> (Session, Vec<Action>) {
    let mut session = Session::new(watch);
    let actions = session.open(now);
    (session, actions)
}

/// [`Session::receive`] on a session passed by value.
pub fn receive(mut session: Session, text: &str) -> (Session, Vec<Action>) {
    let actions = session.receive(text);
    (session, actions)
}

/// [`Session::tick`] on a session passed by value.
pub fn tick(mut session: Session, now: u64) -> (Session, Vec<Action>) {
    let actions = session.tick(now);
    (session, actions)
}

fn send(v: serde_json::Value) -> Action {
    Action::Send { text: v.to_string() }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHUNK: &str = r#"…NEXT_PUBLIC_WEBSOCKET_CONNECTION_URL:n.z.string().optional().default("wss://websockets.kick.com/viewer/v1/connect"),NEXT_PUBLIC_WEBSOCKET_CLIENT_TOKEN:n.z.string().optional().default("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"),NEXT_PUBLIC_DD_ENV:…"#;

    #[test]
    fn token_is_read_by_its_key_not_its_position() {
        assert_eq!(
            find_client_token(CHUNK).as_deref(),
            Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef")
        );
        // The key used, not defined: no default after it.
        assert_eq!(
            find_client_token(r#"headers:{"X-CLIENT-TOKEN":h.f.NEXT_PUBLIC_WEBSOCKET_CLIENT_TOKEN,...r}"#),
            None
        );
        // Another key's default is not taken for it.
        assert_eq!(
            find_client_token(
                r#"NEXT_PUBLIC_WEBSOCKET_CLIENT_TOKEN:x,NEXT_PUBLIC_OTHER:n.default("aaaaaaaaaaaaaaaaaaaaaaaa")"#
            ),
            None
        );
        assert_eq!(find_client_token("nothing here"), None);
    }

    #[test]
    fn scripts_are_kick_only_and_unique() {
        let html = r#"<script src="https://assets.kick.com/main/_next/static/chunks/0a-b_c.js?dpl=9e9d"async=""></script>
            "\"https://assets.kick.com/main/_next/static/chunks/0a-b_c.js?dpl=9e9d\"" <link href="https://assets.kick.com/main/_next/static/chunks/s.css?dpl=1">
            <script src="https://evil.example/_next/static/chunks/x.js"></script>
            <script src="https://kick.com.evil.example/_next/static/chunks/y.js"></script>
            <script src="https://a@kick.com/_next/static/chunks/z.js"></script>
            <script src="http://assets.kick.com/_next/static/chunks/w.js"></script>
            <script src="https://assets.kick.com/main/_next/static/chunks/1d.js"></script>"#;
        assert_eq!(
            bundle_urls(html),
            [
                "https://assets.kick.com/main/_next/static/chunks/0a-b_c.js?dpl=9e9d",
                "https://assets.kick.com/main/_next/static/chunks/1d.js",
            ]
        );
    }

    #[test]
    fn requests_name_kick_as_the_origin() {
        let e = Endpoints::default();
        let p = page_request(&e, "gooba_off").unwrap();
        assert_eq!(p.url, "https://kick.com/gooba_off");
        assert!(page_request(&e, "..").is_err());
        let t = token_request(&e, "abc").unwrap();
        assert_eq!(t.url, "https://websockets.kick.com/viewer/v1/token");
        assert!(t.headers.contains(&("x-client-token".into(), "abc".into())));
        assert!(t.headers.contains(&("origin".into(), "https://kick.com".into())));
        assert!(token_request(&e, "a\r\nb").is_err());
        assert_eq!(connect_url(&e, "t k").unwrap(), "wss://websockets.kick.com/viewer/v1/connect?token=t%20k");
        assert_eq!(parse_token(200, r#"{"data":{"token":"t"},"message":"OK"}"#).unwrap(), "t");
        assert_eq!(parse_token(403, "{}").unwrap_err().status(), Some(403));
    }

    fn watch() -> Watch {
        Watch::new(ChannelId(28900931), 142574816, "01a25325-cd20-736d-9a83-a1191b5f12fc").unwrap()
    }

    #[test]
    fn a_session_sends_what_the_player_sent() {
        let mut s = Session::new(watch());
        let texts = |a: Vec<Action>| {
            a.into_iter()
                .map(|a| match a {
                    Action::Send { text } => text,
                    other => format!("{other:?}"),
                })
                .collect::<Vec<_>>()
        };
        let v = |t: &str| serde_json::from_str::<serde_json::Value>(t).unwrap();
        let first = texts(s.open(0));
        assert_eq!(v(&first[0])["data"]["message"]["vod_id"], "01a25325-cd20-736d-9a83-a1191b5f12fc");
        assert_eq!(v(&first[0])["data"]["message"]["channel_id"], 28900931);
        assert_eq!(v(&first[1])["data"]["message"]["channelId"], "28900931");
        assert!(s.tick(14_999).is_empty());
        assert_eq!(texts(s.tick(15_000)).len(), 1);
        let at30 = texts(s.tick(30_000));
        assert_eq!(at30.len(), 2);
        assert_eq!(v(&at30[0])["type"], "ping");
        assert_eq!(v(&at30[1])["type"], "channel_handshake");
        // A ping is not repeated while one is outstanding, and a pong clears it.
        assert!(texts(s.tick(31_000)).is_empty());
        s.receive(r#"{"type":"pong"}"#);
        assert_eq!(texts(s.tick(45_000)).len(), 1);
    }

    #[test]
    fn a_silent_server_is_given_up_on_once() {
        let mut s = Session::new(watch());
        s.open(0);
        s.tick(15_000);
        s.tick(30_000);
        assert!(matches!(s.tick(49_999).as_slice(), [Action::Send { .. }]));
        assert_eq!(s.tick(50_000), [Action::Close { reason: "no pong".into() }]);
        assert!(s.tick(60_000).is_empty());
    }

    #[test]
    fn the_watch_is_read_from_the_info_answer() {
        let e = Endpoints::default();
        assert_eq!(watch_request(&e, "somechannel").unwrap().url, "https://kick.com/api/v2/channels/somechannel/info");
        assert!(watch_request(&e, "a/b").is_ok_and(|r| r.url.ends_with("/a%2Fb/info")));
        let live = r#"{"id":7,"livestream":{"id":9,"vod_id":"u-1","is_live":true}}"#;
        let w = parse_watch(200, live).unwrap();
        assert_eq!((w.channel_id, w.livestream_id, w.livestream_uuid.as_str()), (ChannelId(7), 9, "u-1"));
        // Offline, or an answer without the UUID (the plain channel answer has none), is an error, never a half watch.
        assert!(
            matches!(parse_watch(200, r#"{"id":7,"livestream":null}"#), Err(Error::Shape(m)) if m.contains("not live"))
        );
        assert!(parse_watch(200, r#"{"id":7,"livestream":{"id":9}}"#).is_err());
        assert_eq!(parse_watch(404, "{}").unwrap_err().status(), Some(404));
    }

    #[test]
    fn an_empty_uuid_is_refused() {
        assert!(Watch::new(ChannelId(1), 2, "").is_err());
    }
}
