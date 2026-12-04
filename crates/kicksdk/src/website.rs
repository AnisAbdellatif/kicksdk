//! The endpoints kick.com's own frontend uses, `kick.com/api/v2`.
//!
//! Undocumented: Kick can change or block them at any time, and using them is
//! a grey area under Kick's terms. Treat a failure as a gap, never a zero.
//! They are here because some things exist nowhere else: the **chatroom id**
//! (which chat needs), the **follower total**, chat history and the pinned
//! message, followed channels ([`followed_request`]), channel search
//! ([`search_request`]), chat rules ([`chatroom_settings_request`]), several
//! streams' viewers ([`current_viewers_request`]), acting as a viewer
//! (moderating, sending, following), and any other session endpoint via [`session_request`].
//!
//! Reading needs nothing. Acting needs the viewer's session: kick.com keeps it
//! in the `session_token` cookie and sends it as a bearer token, and so do the
//! `*_request` builders that take a `session`. Never log or store it.
//!
//! Builders that put a slug, a username or a message id in the URL's path
//! refuse an empty one, `.` and `..` ([`Error::Invalid`]): those would
//! move the path to another endpoint.
//!
//! The channel answer carries a `playback_url` with a signed token. It is
//! passed on ([`WebsiteChannel::playback_url`]) because a player needs it;
//! treat it like a credential - never log or store it. [`WebsiteChannel`]'s
//! `Debug` prints it as `[redacted]`.

use crate::events::{self, ChatMessage, KickEvent};
use crate::http::{self, Endpoints, Error, Method, Request, segment};
use crate::ids::{ChannelId, ChatroomId, UserId};
use crate::lenient::{array, boolean, get, id_string, int, string, uint};
use serde::Serialize;
use serde_json::{Value, json};

fn v2(endpoints: &Endpoints, path: &str) -> String {
    format!("{}/api/v2{path}", endpoints.website)
}

fn acting(req: Request, session: &str) -> Result<Request, Error> {
    // Kick's frontend sends this on every call; the moderation endpoints
    // have been seen to want it.
    Ok(req.bearer(session)?.header("x-app-platform", "web"))
}

/// A subscriber badge tier of a channel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct SubscriberBadge {
    /// From this many months.
    pub months: i64,
    /// The image.
    pub src: String,
}

/// A channel, as the website API gives it.
///
/// `Debug` hides [`playback_url`](Self::playback_url).
#[derive(Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct WebsiteChannel {
    /// The channel id.
    pub id: ChannelId,
    /// The owner's user id.
    pub user_id: Option<UserId>,
    /// The slug.
    pub slug: Option<String>,
    /// The chatroom id: the one thing chat needs that no official endpoint gives.
    pub chatroom_id: ChatroomId,
    /// The follower total: a number in one answer, a string in another.
    pub followers_count: Option<u64>,
    /// Whether it is live now.
    pub live: bool,
    /// Viewers now, when live.
    pub viewer_count: Option<i64>,
    /// Kick's livestream id, when live.
    pub livestream_id: Option<u64>,
    /// The stream's title, when live.
    pub session_title: Option<String>,
    /// The owner's username, case kept.
    pub username: Option<String>,
    /// The owner's picture.
    pub profile_pic: Option<String>,
    /// The live stream's HLS master playlist, **signed**: a credential for the
    /// stream. Present while live. Never log or store it.
    pub playback_url: Option<String>,
    /// The channel's own subscriber badges, by months ascending.
    pub subscriber_badges: Vec<SubscriberBadge>,
    /// Verified.
    pub verified: Option<bool>,
    /// The owner's bio.
    pub bio: Option<String>,
    /// The live stream's preview image address as the answer carries it, when
    /// live. A plain client is refused it (403): use [`thumbnail_url()`].
    pub thumbnail_url: Option<String>,
    /// The live stream's category (its first), when live.
    pub category: Option<String>,
    /// When the live stream began, as Kick writes it (`2026-09-23 22:02:09`, UTC), when live.
    pub started_at: Option<String>,
    /// The live stream's spoken language by name (`Arabic`), when live.
    pub language: Option<String>,
    /// The same language as an ISO 639-1 code (`ar`), when live.
    pub language_code: Option<String>,
    /// The tags of the live stream's category (`["IRL", "Casual"]`), when
    /// live. Not the stream's own `tags`: those were empty in every recording.
    pub category_tags: Vec<String>,
    /// The owner's instagram link or handle as typed, if set.
    pub instagram: Option<String>,
    /// The owner's twitter link or handle as typed, if set.
    pub twitter: Option<String>,
    /// The owner's youtube link or handle as typed, if set.
    pub youtube: Option<String>,
    /// The owner's discord link or handle as typed, if set.
    pub discord: Option<String>,
    /// The owner's tiktok link or handle as typed, if set.
    pub tiktok: Option<String>,
    /// The owner's facebook link or handle as typed, if set.
    pub facebook: Option<String>,
    /// Whether Kick banned the channel.
    pub is_banned: Option<bool>,
    /// Whether the channel records past broadcasts (`vod_enabled`).
    pub vod_enabled: Option<bool>,
    /// Whether the channel takes subscriptions.
    pub subscription_enabled: Option<bool>,
    /// Whether the channel is an affiliate.
    pub is_affiliate: Option<bool>,
    /// Whether the channel can host others.
    pub can_host: Option<bool>,
    /// Whether the viewer is muted in the channel (`false` without a session).
    pub muted: Option<bool>,
    /// The live stream's mature flag, when live.
    pub is_mature: Option<bool>,
    /// Every category of the live stream (the first is [`category`](Self::category)), when live.
    pub categories: Vec<StreamCategory>,
    /// The categories the channel streamed in lately.
    pub recent_categories: Vec<StreamCategory>,
    /// The chatroom's mode (`chatroom.chat_mode`), as Kick writes it.
    pub chat_mode: Option<String>,
    /// Minutes a viewer must have followed to chat (`chatroom.following_min_duration`); `None` when unset.
    pub following_min_duration: Option<u64>,
}

impl std::fmt::Debug for WebsiteChannel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Destructured, so a new field cannot be left out of here unnoticed.
        let Self {
            id,
            user_id,
            slug,
            chatroom_id,
            followers_count,
            live,
            viewer_count,
            livestream_id,
            session_title,
            username,
            profile_pic,
            playback_url,
            subscriber_badges,
            verified,
            bio,
            thumbnail_url,
            category,
            started_at,
            language,
            language_code,
            category_tags,
            instagram,
            twitter,
            youtube,
            discord,
            tiktok,
            facebook,
            is_banned,
            vod_enabled,
            subscription_enabled,
            is_affiliate,
            can_host,
            muted,
            is_mature,
            categories,
            recent_categories,
            chat_mode,
            following_min_duration,
        } = self;
        f.debug_struct("WebsiteChannel")
            .field("id", id)
            .field("user_id", user_id)
            .field("slug", slug)
            .field("chatroom_id", chatroom_id)
            .field("followers_count", followers_count)
            .field("live", live)
            .field("viewer_count", viewer_count)
            .field("livestream_id", livestream_id)
            .field("session_title", session_title)
            .field("username", username)
            .field("profile_pic", profile_pic)
            .field("playback_url", &playback_url.as_ref().map(|_| "[redacted]"))
            .field("subscriber_badges", subscriber_badges)
            .field("verified", verified)
            .field("bio", bio)
            .field("thumbnail_url", thumbnail_url)
            .field("category", category)
            .field("started_at", started_at)
            .field("language", language)
            .field("language_code", language_code)
            .field("category_tags", category_tags)
            .field("instagram", instagram)
            .field("twitter", twitter)
            .field("youtube", youtube)
            .field("discord", discord)
            .field("tiktok", tiktok)
            .field("facebook", facebook)
            .field("is_banned", is_banned)
            .field("vod_enabled", vod_enabled)
            .field("subscription_enabled", subscription_enabled)
            .field("is_affiliate", is_affiliate)
            .field("can_host", can_host)
            .field("muted", muted)
            .field("is_mature", is_mature)
            .field("categories", categories)
            .field("recent_categories", recent_categories)
            .field("chat_mode", chat_mode)
            .field("following_min_duration", following_min_duration)
            .finish()
    }
}

/// A channel by slug. A rename makes the old slug 404 until the new one is known.
pub fn channel_request(endpoints: &Endpoints, slug: &str) -> Result<Request, Error> {
    Ok(Request::new(Method::Get, v2(endpoints, &format!("/channels/{}", segment("slug", slug)?))))
}

/// Reads a [`channel_request`] answer (not enveloped in `data`).
pub fn parse_channel(status: u16, body: &str) -> Result<WebsiteChannel, Error> {
    let v = http::json(status, body)?;
    let chatroom = get(&v, "chatroom").ok_or_else(|| Error::shape("no `chatroom`"))?;
    let livestream = get(&v, "livestream");
    let mut subscriber_badges: Vec<SubscriberBadge> = array(&v, "subscriber_badges")
        .iter()
        .filter_map(|b| {
            Some(SubscriberBadge {
                months: int(b, "months")?,
                src: get(b, "badge_image").and_then(|i| string(i, "src"))?,
            })
        })
        .collect();
    subscriber_badges.sort_by_key(|b| b.months);
    // Kick sends an unset link as "" (older recordings: `{}`): both mean none.
    let social = |key: &str| get(&v, "user").and_then(|u| string(u, key)).filter(|s| !s.is_empty());
    Ok(WebsiteChannel {
        id: ChannelId(uint(&v, "id").ok_or_else(|| Error::shape("no channel `id`"))?),
        user_id: uint(&v, "user_id").map(UserId),
        slug: string(&v, "slug"),
        chatroom_id: ChatroomId(uint(chatroom, "id").ok_or_else(|| Error::shape("no `chatroom.id`"))?),
        followers_count: uint(&v, "followers_count"),
        live: livestream.is_some_and(Value::is_object),
        viewer_count: livestream.and_then(|l| int(l, "viewer_count")),
        livestream_id: livestream.and_then(|l| uint(l, "id")),
        session_title: livestream.and_then(|l| string(l, "session_title")),
        username: get(&v, "user").and_then(|u| string(u, "username")),
        profile_pic: get(&v, "user").and_then(|u| string(u, "profile_pic")),
        playback_url: string(&v, "playback_url").filter(|u| !u.is_empty()),
        subscriber_badges,
        verified: boolean(&v, "verified").or_else(|| get(&v, "verified").map(Value::is_object)),
        bio: get(&v, "user").and_then(|u| string(u, "bio")),
        thumbnail_url: livestream.and_then(|l| get(l, "thumbnail")).and_then(|t| string(t, "url")),
        category: livestream.and_then(|l| array(l, "categories").first().and_then(|c| string(c, "name"))),
        started_at: livestream.and_then(|l| string(l, "start_time")),
        language: livestream.and_then(|l| string(l, "language")),
        language_code: livestream.and_then(|l| string(l, "lang_iso")),
        category_tags: livestream
            .and_then(|l| array(l, "categories").first().map(|c| array(c, "tags")))
            .unwrap_or_default()
            .iter()
            .filter_map(|t| t.as_str().map(str::to_owned))
            .collect(),
        instagram: social("instagram"),
        twitter: social("twitter"),
        youtube: social("youtube"),
        discord: social("discord"),
        tiktok: social("tiktok"),
        facebook: social("facebook"),
        is_banned: boolean(&v, "is_banned"),
        vod_enabled: boolean(&v, "vod_enabled"),
        subscription_enabled: boolean(&v, "subscription_enabled"),
        is_affiliate: boolean(&v, "is_affiliate"),
        can_host: boolean(&v, "can_host"),
        muted: boolean(&v, "muted"),
        is_mature: livestream.and_then(|l| boolean(l, "is_mature")),
        categories: livestream.map(|l| stream_categories(l, "categories")).unwrap_or_default(),
        recent_categories: stream_categories(&v, "recent_categories"),
        chat_mode: string(chatroom, "chat_mode").filter(|s| !s.is_empty()),
        following_min_duration: uint(chatroom, "following_min_duration"),
    })
}

/// The recent chat and the pinned message.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[non_exhaustive]
pub struct History {
    /// Recent messages, oldest first.
    pub messages: Vec<ChatMessage>,
    /// The pinned message, as a [`KickEvent::PinCreated`].
    pub pinned: Option<KickEvent>,
}

/// A channel's recent chat and its pin, by channel id.
pub fn history_request(endpoints: &Endpoints, channel: ChannelId) -> Request {
    Request::new(Method::Get, v2(endpoints, &format!("/channels/{channel}/messages")))
}

/// Reads a [`history_request`] answer.
pub fn parse_history(status: u16, body: &str) -> Result<History, Error> {
    let data = http::data(status, body)?;
    let mut messages: Vec<(usize, ChatMessage)> =
        array(&data, "messages").iter().filter_map(events::chat_message).enumerate().collect();
    // Oldest first; ties keep Kick's order.
    messages.sort_by(|(ia, a), (ib, b)| a.created_at.cmp(&b.created_at).then(ia.cmp(ib)));
    Ok(History {
        messages: messages.into_iter().map(|(_, m)| m).collect(),
        pinned: get(&data, "pinned_message").and_then(events::pin_from_history),
    })
}

/// A user as a channel sees them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct ChannelUser {
    /// Their user id.
    pub id: Option<UserId>,
    /// Their username.
    pub username: Option<String>,
    /// Their slug.
    pub slug: Option<String>,
    /// Their picture.
    pub profile_pic: Option<String>,
    /// When they joined Kick.
    pub created_at: Option<String>,
    /// Following this channel since.
    pub following_since: Option<String>,
    /// Months subscribed to this channel.
    pub subscribed_for: Option<i64>,
    /// A moderator here.
    pub is_moderator: bool,
    /// Kick staff.
    pub is_staff: bool,
    /// This channel's owner.
    pub is_channel_owner: bool,
    /// Banned here: Kick's ban record, as sent.
    pub banned: Option<Value>,
    /// Their badges here.
    pub badges: Vec<events::Badge>,
}

/// A user as `channel` sees them. A 404 means the channel does not know the
/// name: it answers whether an `@word` is a real user.
pub fn channel_user_request(endpoints: &Endpoints, channel_slug: &str, username: &str) -> Result<Request, Error> {
    let path = format!("/channels/{}/users/{}", segment("slug", channel_slug)?, segment("username", username)?);
    Ok(Request::new(Method::Get, v2(endpoints, &path)))
}

/// Reads a [`channel_user_request`] answer.
pub fn parse_channel_user(status: u16, body: &str) -> Result<ChannelUser, Error> {
    let v = http::json(status, body)?;
    Ok(ChannelUser {
        id: uint(&v, "id").map(UserId),
        username: string(&v, "username"),
        slug: string(&v, "slug"),
        profile_pic: string(&v, "profile_pic"),
        created_at: string(&v, "created_at"),
        following_since: string(&v, "following_since"),
        subscribed_for: int(&v, "subscribed_for"),
        is_moderator: boolean(&v, "is_moderator").unwrap_or(false),
        is_staff: boolean(&v, "is_staff").unwrap_or(false),
        is_channel_owner: boolean(&v, "is_channel_owner").unwrap_or(false),
        banned: get(&v, "banned").cloned(),
        badges: array(&v, "badges")
            .iter()
            .filter_map(|b| {
                Some(events::Badge { kind: string(b, "type")?, text: string(b, "text"), count: int(b, "count") })
            })
            .collect(),
    })
}

/// What the signed-in viewer may do on a channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct Me {
    /// A moderator here.
    pub is_moderator: bool,
    /// The channel's owner.
    pub is_broadcaster: bool,
    /// Kick staff.
    pub is_super_admin: bool,
}

impl Me {
    /// May moderate this channel.
    pub fn can_moderate(&self) -> bool {
        self.is_moderator || self.is_broadcaster || self.is_super_admin
    }
}

/// The signed-in viewer's standing on a channel. 401/403: not signed in.
pub fn me_request(endpoints: &Endpoints, session: &str, channel_slug: &str) -> Result<Request, Error> {
    let url = v2(endpoints, &format!("/channels/{}/me", segment("slug", channel_slug)?));
    acting(Request::new(Method::Get, url), session)
}

/// Reads a [`me_request`] answer.
pub fn parse_me(status: u16, body: &str) -> Result<Me, Error> {
    let v = http::json(status, body)?;
    Ok(Me {
        is_moderator: boolean(&v, "is_moderator").unwrap_or(false),
        is_broadcaster: boolean(&v, "is_broadcaster").unwrap_or(false),
        is_super_admin: boolean(&v, "is_super_admin").unwrap_or(false),
    })
}

/// Bans `username` from a channel for good.
pub fn ban_request(endpoints: &Endpoints, session: &str, channel_slug: &str, username: &str) -> Result<Request, Error> {
    let url = v2(endpoints, &format!("/channels/{}/bans", segment("slug", channel_slug)?));
    Ok(acting(Request::new(Method::Post, url), session)?
        .json(&json!({ "permanent": true, "banned_username": username, "reason": null })))
}

/// Times `username` out for `minutes`.
pub fn timeout_request(
    endpoints: &Endpoints,
    session: &str,
    channel_slug: &str,
    username: &str,
    minutes: u32,
) -> Result<Request, Error> {
    if !(1..=10_080).contains(&minutes) {
        return Err(Error::Invalid(format!("{minutes} minutes; 1 to 10080 (a week)")));
    }
    let url = v2(endpoints, &format!("/channels/{}/bans", segment("slug", channel_slug)?));
    Ok(acting(Request::new(Method::Post, url), session)?
        .json(&json!({ "permanent": false, "banned_username": username, "reason": null, "duration": minutes })))
}

/// Lifts a ban or timeout.
pub fn unban_request(
    endpoints: &Endpoints,
    session: &str,
    channel_slug: &str,
    username: &str,
) -> Result<Request, Error> {
    let path = format!("/channels/{}/bans/{}", segment("slug", channel_slug)?, segment("username", username)?);
    acting(Request::new(Method::Delete, v2(endpoints, &path)), session)
}

/// Deletes a message. Needs the chatroom id, not the channel's.
pub fn delete_message_request(
    endpoints: &Endpoints,
    session: &str,
    chatroom: ChatroomId,
    message_id: &str,
) -> Result<Request, Error> {
    let url = v2(endpoints, &format!("/chatrooms/{chatroom}/messages/{}", segment("message id", message_id)?));
    acting(Request::new(Method::Delete, url), session)
}

/// Pins a message for `minutes`. Kick takes the whole message back - sender,
/// badges and all - and shows it to every viewer as the banner, so `message`
/// should be the message as the feed delivered it (the event's `data`).
pub fn pin_request(
    endpoints: &Endpoints,
    session: &str,
    channel_slug: &str,
    message: &Value,
    minutes: u32,
) -> Result<Request, Error> {
    if !(1..=10_080).contains(&minutes) {
        return Err(Error::Invalid(format!("{minutes} minutes; 1 to 10080 (a week)")));
    }
    let url = v2(endpoints, &format!("/channels/{}/pinned-message", segment("slug", channel_slug)?));
    Ok(acting(Request::new(Method::Post, url), session)?.json(&json!({ "message": message, "duration": minutes })))
}

/// Removes the channel's pin (there is only ever one).
pub fn unpin_request(endpoints: &Endpoints, session: &str, channel_slug: &str) -> Result<Request, Error> {
    let url = v2(endpoints, &format!("/channels/{}/pinned-message", segment("slug", channel_slug)?));
    acting(Request::new(Method::Delete, url), session)
}

/// Follows a channel as the viewer. Unverified: from a community list, never
/// recorded (KICK.md §5.4). Read the answer with [`parse_action`].
pub fn follow_request(endpoints: &Endpoints, session: &str, channel_slug: &str) -> Result<Request, Error> {
    let url = v2(endpoints, &format!("/channels/{}/follow", segment("slug", channel_slug)?));
    acting(Request::new(Method::Post, url), session)
}

/// Unfollows a channel as the viewer. Unverified: from a community list, never
/// recorded (KICK.md §5.4). Read the answer with [`parse_action`].
pub fn unfollow_request(endpoints: &Endpoints, session: &str, channel_slug: &str) -> Result<Request, Error> {
    let url = v2(endpoints, &format!("/channels/{}/follow", segment("slug", channel_slug)?));
    acting(Request::new(Method::Delete, url), session)
}

/// What a reply answers, for [`send_request`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplyTarget<'a> {
    /// The parent message's id.
    pub message_id: &'a str,
    /// Its text.
    pub content: &'a str,
    /// Its sender's id.
    pub sender_id: UserId,
    /// Its sender's username.
    pub sender_username: &'a str,
}

/// Sends a message, or a reply, to a chatroom as the viewer. `message_ref` is
/// any string (Kick's page sends the clock); the feed echoes it back so the
/// sender can recognise its own message.
///
/// With no `reply_to`, a plain message: the reply's call with
/// `type: "message"` and no `metadata`. Recorded against a live chatroom
/// (KICK.md §8): 200 with the message under `data`.
pub fn send_request(
    endpoints: &Endpoints,
    session: &str,
    chatroom: ChatroomId,
    content: &str,
    message_ref: &str,
    reply_to: Option<&ReplyTarget<'_>>,
) -> Result<Request, Error> {
    if content.trim().is_empty() || content.chars().count() > 500 {
        return Err(Error::Invalid("a message is 1 to 500 characters".into()));
    }
    let body = match reply_to {
        None => json!({ "content": content, "type": "message", "message_ref": message_ref }),
        Some(r) => json!({
            "content": content,
            "type": "reply",
            "message_ref": message_ref,
            "metadata": {
                "original_message": { "id": r.message_id, "content": r.content },
                "original_sender": { "id": r.sender_id.0, "username": r.sender_username }
            },
            "thread_parent_id": r.message_id
        }),
    };
    let url = v2(endpoints, &format!("/messages/send/{chatroom}"));
    Ok(acting(Request::new(Method::Post, url), session)?.json(&body))
}

/// Whether an acting call worked: Kick's answer to these carries nothing else
/// worth reading, and the feed reports the effect.
///
/// A refusal's `excerpt` is Kick's own reason when the body has one: the
/// top-level `message` (401/403/422, with the first complaint under `errors`)
/// or `status.message`; otherwise the start of the body.
pub fn parse_action(status: u16, body: &str) -> Result<(), Error> {
    if (200..300).contains(&status) {
        return Ok(());
    }
    Err(Error::Status { status, excerpt: refusal_reason(body).unwrap_or_else(|| body.chars().take(200).collect()) })
}

fn refusal_reason(body: &str) -> Option<String> {
    let v: Value = serde_json::from_str(body).ok()?;
    let text = |p: &str| v.pointer(p).and_then(Value::as_str).filter(|s| !s.is_empty()).map(str::to_owned);
    let detail = v
        .get("errors")
        .and_then(Value::as_object)
        .and_then(|e| e.values().next())
        .and_then(|f| f.as_array().and_then(|a| a.first()).or(Some(f)))
        .and_then(Value::as_str);
    let reason = text("/status/message").or_else(|| text("/message"))?;
    Some(match detail {
        Some(d) => format!("{reason} {d}").chars().take(200).collect(),
        None => reason.chars().take(200).collect(),
    })
}

/// One channel the signed-in viewer follows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct FollowedChannel {
    /// The channel id (what [`history_request`] takes).
    pub channel_id: Option<ChannelId>,
    /// The channel's slug.
    pub slug: String,
    /// The streamer's username.
    pub username: Option<String>,
    /// Whether the channel is live now.
    pub live: bool,
    /// Viewer count when live.
    pub viewers: Option<u64>,
    /// Stream title.
    pub title: Option<String>,
    /// Category name.
    pub category: Option<String>,
    /// Profile picture URL.
    pub profile_picture: Option<String>,
    /// The category's slug.
    pub category_slug: Option<String>,
    /// Whether the streamer shows the viewer count (`show_view_count`); `viewers` is the raw count either way.
    pub show_view_count: Option<bool>,
    /// Kick's `is_reserved` flag on the channel.
    pub is_reserved: Option<bool>,
}

/// One page of followed channels.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct Followed {
    /// Followed channels on this page.
    pub channels: Vec<FollowedChannel>,
    /// Pass back as `cursor` for the next page; `None` on the last page.
    pub next_cursor: Option<u64>,
}

/// Requests the signed-in viewer's followed channels (`GET /api/v2/channels/followed`).
pub fn followed_request(endpoints: &Endpoints, session: &str, cursor: Option<u64>) -> Result<Request, Error> {
    let url = match cursor {
        Some(c) => v2(endpoints, &format!("/channels/followed?cursor={c}")),
        None => v2(endpoints, "/channels/followed"),
    };
    acting(Request::new(Method::Get, url), session)
}

/// The signed-in viewer's own account, as [`user_request`] returns it.
///
/// Only what a client needs to greet and identify the account. kick.com's
/// answer also carries the email, birthdate, linked-account ids and more;
/// none of that is passed on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct SessionUser {
    /// The user id.
    pub id: Option<UserId>,
    /// The account's username (its display name; the channel slug is lower-case and may differ).
    pub username: String,
    /// The account's own channel slug; `None` for an account with no channel.
    pub channel_slug: Option<String>,
    /// The account's own channel id.
    pub channel_id: Option<ChannelId>,
    /// Profile picture URL, when the account has set one.
    pub profile_picture: Option<String>,
}

/// The signed-in viewer's own account (`GET /api/v1/user`). 401/403: not signed in.
pub fn user_request(endpoints: &Endpoints, session: &str) -> Result<Request, Error> {
    acting(Request::new(Method::Get, format!("{}/api/v1/user", endpoints.website)), session)
}

/// Reads a [`user_request`] answer.
pub fn parse_user(status: u16, body: &str) -> Result<SessionUser, Error> {
    let v = http::json(status, body)?;
    let channel = get(&v, "streamer_channel");
    Ok(SessionUser {
        id: uint(&v, "id").map(UserId),
        username: string(&v, "username").ok_or_else(|| Error::shape("no `username`"))?,
        channel_slug: channel.and_then(|c| string(c, "slug")),
        channel_id: channel.and_then(|c| uint(c, "id")).map(ChannelId),
        profile_picture: string(&v, "profilepic"),
    })
}

/// `https://web.kick.com/api/v1`: `endpoints.realtime`'s parent.
fn web_api(endpoints: &Endpoints) -> &str {
    endpoints.realtime.strip_suffix("/realtime").unwrap_or(&endpoints.realtime)
}

/// The preview image of a channel's live stream: a plain GET, no session, a
/// JPEG that Kick refreshes while the channel is live (`height` 160, 360, 480,
/// 720 or 1080 are what kick.com asks for). Offline channels answer an error.
///
/// Use this, not [`WebsiteChannel::thumbnail_url`]: that one (a
/// `stream.kick.com/thumbnails/...` address) is what the channel answer
/// carries, but answered 403 to a plain client on 2026-11-29. Lives on
/// `web.kick.com`, derived from `endpoints.realtime`'s parent.
pub fn thumbnail_url(endpoints: &Endpoints, channel_id: ChannelId, height: u32) -> Result<String, Error> {
    if !(1..=2160).contains(&height) {
        return Err(Error::Invalid(format!("{height} pixels; 1 to 2160")));
    }
    let root = web_api(endpoints);
    Ok(format!("{root}/channels/{channel_id}/thumbnail.jpeg?height={height}"))
}

/// One channel in a recommendation answer ([`sidebar_request`], [`similar_request`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct RecommendedChannel {
    /// The channel id.
    pub channel_id: ChannelId,
    /// The channel's slug.
    pub slug: String,
    /// The streamer's username.
    pub username: Option<String>,
    /// Profile picture URL.
    pub profile_picture: Option<String>,
    /// Whether the channel is live now (always true in a sidebar answer).
    pub live: bool,
    /// Viewer count when live; `None` when the streamer hides it (`show_view_count: false`).
    pub viewers: Option<u64>,
    /// Stream title, when live.
    pub title: Option<String>,
    /// Category name, when live.
    pub category: Option<String>,
    /// Preview image URL, when live.
    pub thumbnail: Option<String>,
    /// The category's slug, when live.
    pub category_slug: Option<String>,
    /// The stream's mature flag, when live.
    pub is_mature: Option<bool>,
    /// The stream's language by name, when the answer has it (a sidebar or featured card).
    pub language: Option<String>,
    /// Caption languages on offer (a sidebar or featured card).
    pub caption_language_codes: Vec<String>,
    /// When the stream began (`start_time`, RFC 3339), when the answer has it.
    pub started_at: Option<String>,
    /// The stream's own tags, when the answer has them.
    pub tags: Vec<String>,
    /// Kick's id for the stream (a UUID), when the answer has it.
    pub stream_id: Option<String>,
}

fn web_v1(endpoints: &Endpoints, path: &str) -> String {
    let root = web_api(endpoints);
    format!("{root}/{path}")
}

fn recommendations(endpoints: &Endpoints, path: &str) -> String {
    web_v1(endpoints, &format!("recommendations/{path}"))
}

fn lang(code: &str) -> Result<&str, Error> {
    if code.is_empty() || !code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        return Err(Error::Invalid(format!("language code {code:?}")));
    }
    Ok(code)
}

/// The live channels kick.com's left sidebar recommends
/// (`GET web.kick.com/api/v1/recommendations/livestreams/sidebar?lang_code=…`).
/// Needs a session: no session answers 403. `lang_code` is e.g. `en`.
pub fn sidebar_request(endpoints: &Endpoints, session: &str, lang_code: &str) -> Result<Request, Error> {
    let url = recommendations(endpoints, &format!("livestreams/sidebar?lang_code={}", lang(lang_code)?));
    acting(Request::new(Method::Get, url), session)
}

/// The featured live channels kick.com shows a signed-out visitor in its
/// sidebar (`GET web.kick.com/api/v1/livestreams/featured?language=…`).
/// Needs no session. `language` is e.g. `en`.
pub fn featured_request(endpoints: &Endpoints, language: &str) -> Result<Request, Error> {
    Ok(Request::new(Method::Get, web_v1(endpoints, &format!("livestreams/featured?language={}", lang(language)?))))
}

/// Reads a [`featured_request`] answer: the same cards as [`parse_sidebar`].
pub fn parse_featured(status: u16, body: &str) -> Result<Vec<RecommendedChannel>, Error> {
    parse_sidebar(status, body)
}

/// Reads a [`sidebar_request`] answer.
pub fn parse_sidebar(status: u16, body: &str) -> Result<Vec<RecommendedChannel>, Error> {
    let v = http::json(status, body)?;
    let list = get(&v, "data")
        .and_then(|d| get(d, "livestreams"))
        .and_then(Value::as_array)
        .ok_or_else(|| Error::shape("no `data.livestreams` array"))?;
    Ok(list
        .iter()
        .filter_map(|s| {
            let c = get(s, "channel")?;
            Some(RecommendedChannel {
                channel_id: uint(c, "id").map(ChannelId)?,
                slug: string(c, "slug")?,
                username: string(c, "username"),
                profile_picture: string(c, "profile_pic"),
                live: true,
                viewers: shown_viewers(s),
                title: string(s, "title"),
                category: get(s, "category").and_then(|c| string(c, "name")),
                thumbnail: get(s, "thumbnail").and_then(|t| string(t, "src")),
                category_slug: get(s, "category").and_then(|c| string(c, "slug")),
                is_mature: boolean(s, "is_mature"),
                language: string(s, "language").filter(|l| !l.is_empty()),
                caption_language_codes: strings(s, "caption_language_codes"),
                started_at: string(s, "start_time").filter(|l| !l.is_empty()),
                tags: strings(s, "tags"),
                stream_id: string(s, "id").filter(|l| !l.is_empty()),
            })
        })
        .collect())
}

/// Channels like the given ones
/// (`GET web.kick.com/api/v1/recommendations/channels/similar?channel_ids=…&limit=…`).
/// Needs a session. `limit` is Kick's page size (kick.com asks 5).
pub fn similar_request(
    endpoints: &Endpoints,
    session: &str,
    lang_code: &str,
    channel_ids: &[ChannelId],
    limit: u32,
) -> Result<Request, Error> {
    if channel_ids.is_empty() {
        return Err(Error::Invalid("no channel ids".into()));
    }
    let ids = channel_ids.iter().map(|c| c.to_string()).collect::<Vec<_>>().join(",");
    let url = recommendations(
        endpoints,
        &format!("channels/similar?lang_code={}&channel_ids={ids}&limit={limit}", lang(lang_code)?),
    );
    acting(Request::new(Method::Get, url), session)
}

/// Reads a [`similar_request`] answer. A channel that is not live has no
/// `livestream` card: `live` is false and the stream fields are `None`.
pub fn parse_similar(status: u16, body: &str) -> Result<Vec<RecommendedChannel>, Error> {
    let v = http::json(status, body)?;
    let list = get(&v, "data")
        .and_then(|d| get(d, "channels"))
        .and_then(Value::as_array)
        .ok_or_else(|| Error::shape("no `data.channels` array"))?;
    Ok(list
        .iter()
        .filter_map(|c| {
            let s = get(c, "livestream").filter(|s| s.is_object());
            Some(RecommendedChannel {
                channel_id: uint(c, "id").map(ChannelId)?,
                slug: string(c, "slug")?,
                username: string(c, "username"),
                profile_picture: string(c, "profile_pic"),
                live: s.is_some(),
                viewers: s.and_then(shown_viewers),
                title: s.and_then(|s| string(s, "title")),
                category: s.and_then(|s| get(s, "category")).and_then(|c| string(c, "name")),
                thumbnail: s.and_then(|s| get(s, "thumbnail")).and_then(|t| string(t, "src")),
                category_slug: s.and_then(|s| get(s, "category")).and_then(|c| string(c, "slug")),
                is_mature: s.and_then(|s| boolean(s, "is_mature")),
                language: s.and_then(|s| string(s, "language")).filter(|l| !l.is_empty()),
                caption_language_codes: s.map(|s| strings(s, "caption_language_codes")).unwrap_or_default(),
                started_at: s.and_then(|s| string(s, "start_time")).filter(|l| !l.is_empty()),
                tags: s.map(|s| strings(s, "tags")).unwrap_or_default(),
                stream_id: s.and_then(|s| string(s, "id")).filter(|l| !l.is_empty()),
            })
        })
        .collect())
}

fn strings(v: &Value, key: &str) -> Vec<String> {
    array(v, key).iter().filter_map(|t| t.as_str().map(str::to_owned)).collect()
}

// Kick sends a count even for a stream whose owner hides it; honour the flag.
fn shown_viewers(stream: &Value) -> Option<u64> {
    if boolean(stream, "show_view_count") == Some(false) {
        return None;
    }
    uint(stream, "viewer_count")
}

/// The viewer's global level (`GET web.kick.com/api/v1/gamification/user/level`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct UserLevel {
    /// The viewer's level.
    pub level: u64,
    /// Progress XP within the current level.
    pub progress_xp: u64,
    /// XP remaining to reach the next level.
    pub xp_to_next_level: u64,
    /// The level badge: `badge.animated_image_url`, else `badge.image_url`.
    pub badge_image: Option<String>,
}

/// Requests the viewer's global level (`GET web.kick.com/api/v1/gamification/user/level`).
/// Needs a session: no session answers 403.
pub fn level_request(endpoints: &Endpoints, session: &str) -> Result<Request, Error> {
    acting(Request::new(Method::Get, web_v1(endpoints, "gamification/user/level")), session)
}

/// Reads a [`level_request`] answer.
pub fn parse_level(status: u16, body: &str) -> Result<UserLevel, Error> {
    let v = http::json(status, body)?;
    let data = get(&v, "data").filter(|d| d.is_object()).ok_or_else(|| Error::shape("no `data` object"))?;
    let level = uint(data, "level").ok_or_else(|| Error::shape("no `data.level`"))?;
    let progress_xp = uint(data, "progress_xp").unwrap_or(0);
    let xp_to_next_level = uint(data, "xp_to_next_level").unwrap_or(0);
    let badge = get(data, "badge");
    let badge_image = badge.and_then(|b| string(b, "animated_image_url").or_else(|| string(b, "image_url")));
    Ok(UserLevel { level, progress_xp, xp_to_next_level, badge_image })
}

/// One day of a streak window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct StreakCell {
    /// The streak day number.
    pub streak_number: u64,
    /// `claimed`, `recharged`, `pending`, `future`, or whatever Kick sends.
    pub status: String,
}

/// The viewer's daily-reward streak (`GET web.kick.com/api/v1/gamification/streak?window_size=N`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct Streak {
    /// The viewer's current streak count.
    pub current_streak: u64,
    /// `data.window.cells` as Kick sent them (cells missing `streak_number` or `status` are skipped), no padding.
    pub cells: Vec<StreakCell>,
    /// `recharge.balance`, 0 when absent.
    pub recharges: u64,
    /// `recharge.unavailable_reason` is null (present and null) and `recharges > 0`.
    pub can_recharge: bool,
}

/// Requests the viewer's daily-reward streak (`GET web.kick.com/api/v1/gamification/streak?window_size=N`).
/// Needs a session: no session answers 403. `window_size` is 1 to 31.
pub fn streak_request(endpoints: &Endpoints, session: &str, window_size: u32) -> Result<Request, Error> {
    if !(1..=31).contains(&window_size) {
        return Err(Error::Invalid(format!("window size {window_size}; 1 to 31")));
    }
    let url = web_v1(endpoints, &format!("gamification/streak?window_size={window_size}"));
    acting(Request::new(Method::Get, url), session)
}

/// Reads a [`streak_request`] answer.
pub fn parse_streak(status: u16, body: &str) -> Result<Streak, Error> {
    let v = http::json(status, body)?;
    let data = get(&v, "data").filter(|d| d.is_object()).ok_or_else(|| Error::shape("no `data` object"))?;
    let current_streak = uint(data, "current_streak").unwrap_or(0);
    let cells = get(data, "window")
        .map(|w| array(w, "cells"))
        .unwrap_or(&[])
        .iter()
        .filter_map(|c| Some(StreakCell { streak_number: uint(c, "streak_number")?, status: string(c, "status")? }))
        .collect();
    let recharge = get(data, "recharge");
    let recharges = recharge.and_then(|r| uint(r, "balance")).unwrap_or(0);
    let unavailable_reason_is_null =
        recharge.and_then(|r| r.get("unavailable_reason")).map(|v| v.is_null()).unwrap_or(false);
    let can_recharge = unavailable_reason_is_null && recharges > 0;
    Ok(Streak { current_streak, cells, recharges, can_recharge })
}

/// One emote, as [`parse_emotes`] returns it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct Emote {
    /// The emote id (Kick's image is `https://files.kick.com/emotes/<id>/fullsize`).
    pub id: u64,
    /// The text that draws it in a message (`[emote:<id>:<name>]`).
    pub name: String,
    /// The channel it belongs to; `None` for global and emoji emotes.
    pub channel_id: Option<ChannelId>,
    /// Whether only subscribers may use it.
    pub subscribers_only: bool,
}

/// A group of emotes: a channel's own, or Kick's `Global` / `Emojis`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct EmoteSet {
    /// `Global` and `Emoji` for Kick's own; a channel's id (as text) for a channel's.
    pub id: String,
    /// The set's name: `Global`, `Emojis`, or the channel owner's username.
    pub name: Option<String>,
    /// The emotes in it.
    pub emotes: Vec<Emote>,
}

/// A channel's emote sets (`GET /emotes/<slug>`, no session): its own first,
/// then Kick's global and emoji sets. Not under `/api`.
pub fn emotes_request(endpoints: &Endpoints, slug: &str) -> Result<Request, Error> {
    Ok(Request::new(Method::Get, format!("{}/emotes/{}", endpoints.website, segment("slug", slug)?)))
}

/// Reads an [`emotes_request`] answer.
pub fn parse_emotes(status: u16, body: &str) -> Result<Vec<EmoteSet>, Error> {
    let v = http::json(status, body)?;
    let sets = v.as_array().ok_or_else(|| Error::shape("not an array of emote sets"))?;
    Ok(sets
        .iter()
        .filter_map(|s| {
            let id = string(s, "id").or_else(|| uint(s, "id").map(|n| n.to_string()))?;
            let name = string(s, "name").or_else(|| get(s, "user").and_then(|u| string(u, "username")));
            let emotes = array(s, "emotes")
                .iter()
                .filter_map(|e| {
                    Some(Emote {
                        id: uint(e, "id")?,
                        name: string(e, "name")?,
                        channel_id: uint(e, "channel_id").map(ChannelId),
                        subscribers_only: boolean(e, "subscribers_only").unwrap_or(false),
                    })
                })
                .collect();
            Some(EmoteSet { id, name, emotes })
        })
        .collect())
}

/// One card under a channel's About (`Donate`, `Instagram`, `Rules`), as [`parse_channel_links`] returns it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct ChannelLink {
    /// Kick's id for the card.
    pub id: u64,
    /// Its title; often empty (`None`).
    pub title: Option<String>,
    /// Its text, possibly long and multi-line.
    pub description: Option<String>,
    /// Where it points; `None` when empty.
    pub link: Option<String>,
    /// Its image (`image.url`); `None` when missing or null.
    pub image_url: Option<String>,
    /// Its position: ascending.
    pub order: i64,
    /// When it was made (`created_at`), RFC 3339.
    pub created_at: Option<String>,
    /// When it last changed (`updated_at`), as Kick writes it.
    pub updated_at: Option<String>,
}

/// A channel's link cards (`GET /api/v2/channels/<slug>/links`, no session).
/// **404** when the channel is unknown.
pub fn channel_links_request(endpoints: &Endpoints, slug: &str) -> Result<Request, Error> {
    Ok(Request::new(Method::Get, v2(endpoints, &format!("/channels/{}/links", segment("slug", slug)?))))
}

/// Reads a [`channel_links_request`] answer, by `order` ascending (ties keep Kick's order).
pub fn parse_channel_links(status: u16, body: &str) -> Result<Vec<ChannelLink>, Error> {
    let v = http::json(status, body)?;
    let items = v.as_array().ok_or_else(|| Error::shape("not an array of links"))?;
    let text = |l: &Value, key: &str| string(l, key).filter(|s| !s.is_empty());
    let mut links: Vec<ChannelLink> = items
        .iter()
        .filter_map(|l| {
            Some(ChannelLink {
                id: uint(l, "id")?,
                title: text(l, "title"),
                description: text(l, "description"),
                link: text(l, "link"),
                image_url: get(l, "image").and_then(|i| text(i, "url")),
                order: int(l, "order").unwrap_or(0),
                created_at: text(l, "created_at"),
                updated_at: text(l, "updated_at"),
            })
        })
        .collect();
    links.sort_by_key(|l| l.order);
    Ok(links)
}

/// A category a stream was in, as [`ChannelVideo::categories`], [`WebsiteChannel::categories`] and
/// [`WebsiteChannel::recent_categories`] carry it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct StreamCategory {
    /// Kick's id for this entry of the stream (`id`).
    pub id: Option<u64>,
    /// The category itself (`category_id`).
    pub category_id: Option<u64>,
    /// Its name.
    pub name: Option<String>,
    /// Its slug.
    pub slug: Option<String>,
    /// Its tags (`["IRL", "Casual"]`).
    pub tags: Vec<String>,
    /// Marked mature.
    pub is_mature: Option<bool>,
    /// Whether Kick filed the stream under its fallback category.
    pub is_fallback: Option<bool>,
    /// The banner image (`banner.url`), where the answer has one.
    pub banner_url: Option<String>,
    /// The icon (`category.icon`), where the answer has one.
    pub icon: Option<String>,
    /// Viewers in the category at the time.
    pub viewers: Option<u64>,
}

fn stream_categories(ls: &Value, key: &str) -> Vec<StreamCategory> {
    array(ls, key)
        .iter()
        .map(|c| StreamCategory {
            id: uint(c, "id"),
            category_id: uint(c, "category_id"),
            name: string(c, "name").filter(|s| !s.is_empty()),
            slug: string(c, "slug").filter(|s| !s.is_empty()),
            tags: array(c, "tags").iter().filter_map(|t| t.as_str().map(str::to_owned)).collect(),
            is_mature: boolean(c, "is_mature"),
            is_fallback: boolean(c, "is_fallback"),
            banner_url: get(c, "banner").and_then(|b| string(b, "url")).filter(|s| !s.is_empty()),
            icon: get(c, "category").and_then(|k| string(k, "icon")).filter(|s| !s.is_empty()),
            viewers: uint(c, "viewers"),
        })
        .collect()
}

/// One past broadcast (a VOD), as [`parse_channel_videos`] and [`parse_video`] return it.
///
/// Accepts both `web.kick.com/api/v1/channels/<id>/videos` and Kick's legacy
/// `v2`/`v1` payloads; a field the response omits is `None` (or empty).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct ChannelVideo {
    /// The video's id (`id` on `web.kick.com`, `video.uuid`/`uuid` on legacy): what [`video_request`] takes.
    pub uuid: String,
    /// The video's own numeric id (`video.id` / `id` on legacy).
    pub video_id: Option<u64>,
    /// The live stream it recorded (legacy).
    pub livestream_id: Option<u64>,
    /// The stream's title (`title` / `session_title`); `None` when empty.
    pub title: Option<String>,
    /// The recording's HLS master playlist (`recording_url` / `source`). Unsigned; `None` when missing or empty.
    pub source: Option<String>,
    /// Kick's `start_time` as written.
    pub started_at: Option<String>,
    /// When the video record was made (`video.created_at`, legacy), RFC 3339.
    pub created_at: Option<String>,
    /// When it last changed (`video.updated_at`, legacy), RFC 3339.
    pub updated_at: Option<String>,
    /// Length in milliseconds (`duration * 1000` on `web.kick.com`, `duration` on legacy).
    pub duration_ms: Option<u64>,
    /// Views (`viewer_count` on `web.kick.com`, `views` on legacy).
    pub views: Option<u64>,
    /// Viewers / views as reported (`viewer_count`).
    pub viewer_count: Option<u64>,
    /// The first category's name.
    pub category: Option<String>,
    /// Every category the stream was in.
    pub categories: Vec<StreamCategory>,
    /// The stream's language (`en` / `English`).
    pub language: Option<String>,
    /// The stream's own tags (legacy).
    pub tags: Vec<String>,
    /// Whether the stream is marked mature.
    pub is_mature: Option<bool>,
    /// Who may watch (`status`): `public`, `sub_only` (subscribers only; `recording_url` is empty) on `web.kick.com`, or
    /// `subscriber_only` on the legacy `video_request`. Seen 2026-12-04; a fully private video's value is unrecorded.
    pub status: Option<String>,
    /// Whether the video is restricted (legacy): `true` for subscriber-only videos too, so read [`ChannelVideo::status`] first.
    pub is_private: Option<bool>,
    /// Whether Kick pruned the recording (legacy).
    pub is_pruned: Option<bool>,
    /// Whether the stream is still live (a list's newest item can be).
    pub is_live: Option<bool>,
    /// **This video's own preview image** (`thumbnail.src` on `web.kick.com`,
    /// or `livestream.thumbnail` on legacy `video_request`).
    pub thumbnail_url: Option<String>,
    /// The channel's id.
    pub channel_id: Option<u64>,
    /// The channel's slug.
    pub channel_slug: Option<String>,
    /// The owner's user id (legacy).
    pub channel_user_id: Option<u64>,
    /// The owner's display name.
    pub channel_name: Option<String>,
    /// The owner's picture (legacy).
    pub profile_picture: Option<String>,
    /// The owner's bio (legacy).
    pub channel_bio: Option<String>,
    /// The channel's follower total (legacy).
    pub channel_followers: Option<u64>,
    /// Whether the channel is verified (legacy).
    pub channel_verified: Option<bool>,
}

/// A channel's past broadcasts (`GET web.kick.com/api/v1/channels/<channel_id>/videos`, no session).
pub fn channel_videos_request(endpoints: &Endpoints, channel_id: ChannelId) -> Result<Request, Error> {
    Ok(Request::new(Method::Get, web_v1(endpoints, &format!("channels/{}/videos", channel_id.0))))
}

/// Reads a [`channel_videos_request`] answer (or legacy `v2` array).
pub fn parse_channel_videos(status: u16, body: &str) -> Result<Vec<ChannelVideo>, Error> {
    let v = http::json(status, body)?;
    if let Some(items) = get(&v, "data").and_then(Value::as_array) {
        return Ok(items.iter().filter_map(parse_web_video_value).collect());
    }
    let items = v.as_array().ok_or_else(|| Error::shape("not an array of videos"))?;
    Ok(items.iter().filter_map(parse_v2_video_value).collect())
}

fn parse_v2_video_value(l: &Value) -> Option<ChannelVideo> {
    let video = get(l, "video");
    let uuid = video.and_then(|v| string(v, "uuid")).filter(|s| !s.is_empty())?;
    let categories = stream_categories(l, "categories");
    Some(ChannelVideo {
        uuid,
        video_id: video.and_then(|v| uint(v, "id")),
        livestream_id: uint(l, "id"),
        title: string(l, "session_title").filter(|s| !s.is_empty()),
        source: string(l, "source").filter(|s| !s.is_empty()),
        started_at: string(l, "start_time").filter(|s| !s.is_empty()),
        created_at: video.and_then(|v| string(v, "created_at")).filter(|s| !s.is_empty()),
        updated_at: video.and_then(|v| string(v, "updated_at")).filter(|s| !s.is_empty()),
        duration_ms: uint(l, "duration"),
        views: uint(l, "views").or_else(|| video.and_then(|v| uint(v, "views"))),
        viewer_count: uint(l, "viewer_count"),
        category: categories.first().and_then(|c| c.name.clone()),
        categories,
        language: string(l, "language").filter(|s| !s.is_empty()),
        tags: array(l, "tags").iter().filter_map(|t| t.as_str().map(str::to_owned)).collect(),
        is_mature: boolean(l, "is_mature"),
        status: video.and_then(|v| string(v, "status")).filter(|s| !s.is_empty()),
        is_private: video.and_then(|v| boolean(v, "is_private")),
        is_pruned: video.and_then(|v| boolean(v, "is_pruned")),
        is_live: boolean(l, "is_live"),
        thumbnail_url: None,
        channel_id: uint(l, "channel_id"),
        channel_slug: None,
        channel_user_id: None,
        channel_name: None,
        profile_picture: None,
        channel_bio: None,
        channel_followers: None,
        channel_verified: None,
    })
}

fn parse_web_video_value(item: &Value) -> Option<ChannelVideo> {
    let nonempty = |s: Option<String>| s.filter(|s| !s.is_empty());
    let uuid = nonempty(string(item, "id"))?;
    let channel = get(item, "channel");
    let cat = get(item, "category");
    let categories = cat
        .map(|c| {
            vec![StreamCategory {
                id: uint(c, "id"),
                category_id: None,
                name: nonempty(string(c, "name")),
                slug: nonempty(string(c, "slug")),
                tags: Vec::new(),
                is_mature: None,
                is_fallback: None,
                banner_url: None,
                icon: None,
                viewers: None,
            }]
        })
        .unwrap_or_default();
    let views = uint(item, "viewer_count");
    Some(ChannelVideo {
        uuid,
        video_id: None,
        livestream_id: None,
        title: nonempty(string(item, "title")),
        source: nonempty(string(item, "recording_url")),
        started_at: nonempty(string(item, "start_time")),
        created_at: None,
        updated_at: None,
        duration_ms: uint(item, "duration").map(|s| s.saturating_mul(1000)),
        views,
        viewer_count: views,
        category: categories.first().and_then(|c| c.name.clone()),
        categories,
        language: nonempty(string(item, "language")),
        tags: Vec::new(),
        is_mature: boolean(item, "is_mature"),
        status: nonempty(string(item, "status")),
        is_private: None,
        is_pruned: None,
        is_live: boolean(item, "is_live"),
        thumbnail_url: get(item, "thumbnail").and_then(|t| nonempty(string(t, "src"))),
        channel_id: channel.and_then(|c| uint(c, "id")),
        channel_slug: nonempty(channel.and_then(|c| string(c, "slug"))),
        channel_user_id: None,
        channel_name: nonempty(channel.and_then(|c| string(c, "username"))),
        profile_picture: None,
        channel_bio: None,
        channel_followers: None,
        channel_verified: None,
    })
}

/// One past broadcast by channel id and uuid
/// (`GET web.kick.com/api/v1/channels/<channel_id>/videos/<uuid>`, no session).
/// **404** when the video is unknown.
pub fn video_request(endpoints: &Endpoints, channel_id: ChannelId, uuid: &str) -> Result<Request, Error> {
    Ok(Request::new(
        Method::Get,
        web_v1(endpoints, &format!("channels/{}/videos/{}", channel_id.0, segment("uuid", uuid)?)),
    ))
}

/// Reads a [`video_request`] answer (or legacy `v1` payload).
pub fn parse_video(status: u16, body: &str) -> Result<ChannelVideo, Error> {
    let v = http::json(status, body)?;
    if let Some(data) = get(&v, "data") {
        return parse_web_video_value(data).ok_or_else(|| Error::shape("no `data.id`"));
    }
    parse_v1_video_value(&v)
}

fn parse_v1_video_value(v: &Value) -> Result<ChannelVideo, Error> {
    let uuid = string(v, "uuid").filter(|s| !s.is_empty()).ok_or_else(|| Error::shape("no `uuid`"))?;
    let ls = get(v, "livestream");
    let channel = ls.and_then(|l| get(l, "channel"));
    let user = channel.and_then(|c| get(c, "user"));
    let categories = ls.map(|l| stream_categories(l, "categories")).unwrap_or_default();
    let nonempty = |s: Option<String>| s.filter(|s| !s.is_empty());
    Ok(ChannelVideo {
        uuid,
        video_id: uint(v, "id"),
        livestream_id: uint(v, "live_stream_id"),
        title: nonempty(ls.and_then(|l| string(l, "session_title"))),
        source: string(v, "source").filter(|s| !s.is_empty()),
        started_at: nonempty(ls.and_then(|l| string(l, "start_time"))),
        created_at: nonempty(string(v, "created_at")),
        updated_at: nonempty(string(v, "updated_at")),
        duration_ms: ls.and_then(|l| uint(l, "duration")),
        views: uint(v, "views"),
        viewer_count: ls.and_then(|l| uint(l, "viewer_count")),
        category: categories.first().and_then(|c| c.name.clone()),
        categories,
        language: nonempty(ls.and_then(|l| string(l, "language"))),
        tags: ls
            .map(|l| array(l, "tags"))
            .unwrap_or_default()
            .iter()
            .filter_map(|t| t.as_str().map(str::to_owned))
            .collect(),
        is_mature: ls.and_then(|l| boolean(l, "is_mature")),
        status: nonempty(string(v, "status")),
        is_private: boolean(v, "is_private"),
        is_pruned: boolean(v, "is_pruned"),
        is_live: ls.and_then(|l| boolean(l, "is_live")),
        thumbnail_url: nonempty(ls.and_then(|l| string(l, "thumbnail"))),
        channel_id: ls.and_then(|l| uint(l, "channel_id")),
        channel_slug: nonempty(channel.and_then(|c| string(c, "slug"))),
        channel_user_id: channel.and_then(|c| uint(c, "user_id")),
        channel_name: nonempty(user.and_then(|u| string(u, "username"))),
        profile_picture: nonempty(user.and_then(|u| string(u, "profilepic").or_else(|| string(u, "profile_pic")))),
        channel_bio: nonempty(user.and_then(|u| string(u, "bio"))),
        channel_followers: channel.and_then(|c| uint(c, "followersCount").or_else(|| uint(c, "followers_count"))),
        channel_verified: channel
            .and_then(|c| boolean(c, "verified").or_else(|| get(c, "verified").map(Value::is_object))),
    })
}

/// One channel-points reward, as [`parse_rewards`] returns it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct Reward {
    /// Kick's id (a ULID).
    pub id: String,
    /// Its name.
    pub title: String,
    /// `None` when empty.
    pub description: Option<String>,
    /// In channel points.
    pub cost: u64,
    /// `#RRGGBB`; `None` when missing or empty.
    pub background_color: Option<String>,
    /// Off rewards are not offered to viewers.
    pub is_enabled: bool,
    /// Offered but not redeemable now.
    pub is_paused: bool,
    /// The viewer must type a message (1 to 500 characters) to redeem.
    pub is_user_input_required: bool,
    /// What to ask for; `None` when empty.
    pub prompt: Option<String>,
    /// Whether a redemption skips the streamer's approval queue.
    pub should_redemptions_skip_request_queue: bool,
}

/// A channel's channel-points rewards (`GET /api/v2/channels/<slug>/rewards`, no session), enabled or not. Recorded 2026-11-30.
pub fn rewards_request(endpoints: &Endpoints, slug: &str) -> Result<Request, Error> {
    Ok(Request::new(Method::Get, v2(endpoints, &format!("/channels/{}/rewards", segment("slug", slug)?))))
}

/// Reads a [`rewards_request`] answer.
pub fn parse_rewards(status: u16, body: &str) -> Result<Vec<Reward>, Error> {
    let v = http::json(status, body)?;
    let items = get(&v, "data").and_then(Value::as_array).ok_or_else(|| Error::shape("no data array of rewards"))?;
    let text = |l: &Value, key: &str| string(l, key).filter(|s| !s.is_empty());
    Ok(items
        .iter()
        .filter_map(|r| {
            Some(Reward {
                id: string(r, "id")?,
                title: string(r, "title")?,
                description: text(r, "description"),
                cost: uint(r, "cost")?,
                background_color: text(r, "background_color"),
                is_enabled: boolean(r, "is_enabled").unwrap_or(false),
                is_paused: boolean(r, "is_paused").unwrap_or(false),
                is_user_input_required: boolean(r, "is_user_input_required").unwrap_or(false),
                prompt: text(r, "prompt"),
                should_redemptions_skip_request_queue: boolean(r, "should_redemptions_skip_request_queue")
                    .unwrap_or(false),
            })
        })
        .collect())
}

/// The viewer's channel-points balance on a channel (`GET /api/v2/channels/<slug>/points`, needs a session).
/// Shape from Kick's web bundle, not recorded.
pub fn points_request(endpoints: &Endpoints, session: &str, slug: &str) -> Result<Request, Error> {
    let url = v2(endpoints, &format!("/channels/{}/points", segment("slug", slug)?));
    acting(Request::new(Method::Get, url), session)
}

/// Reads a [`points_request`] answer.
pub fn parse_points(status: u16, body: &str) -> Result<u64, Error> {
    let v = http::json(status, body)?;
    get(&v, "data").and_then(|d| uint(d, "points")).ok_or_else(|| Error::shape("no data.points"))
}

/// Redeems a channel-points reward as the viewer (`POST /api/v2/channels/<slug>/rewards/<reward_id>/redeem`).
///
/// `transaction_id` is an id the caller makes once per redeem attempt and reuses when retrying
/// the same attempt (Kick's page makes a ULID), so a retry after a lost answer does not spend
/// twice (inferred from the page, unverified).
///
/// Read the answer with [`parse_action`]. A 400 is Kick refusing (not enough points, paused).
/// Shape from Kick's web bundle, not recorded.
pub fn redeem_request(
    endpoints: &Endpoints,
    session: &str,
    slug: &str,
    reward_id: &str,
    transaction_id: &str,
    message: Option<&str>,
) -> Result<Request, Error> {
    if transaction_id.trim().is_empty() || transaction_id.len() > 64 {
        return Err(Error::Invalid("a transaction id is 1 to 64 characters".into()));
    }
    if message.is_some_and(|m| m.trim().is_empty() || m.chars().count() > 500) {
        return Err(Error::Invalid("a reward message is 1 to 500 characters".into()));
    }
    let url = v2(
        endpoints,
        &format!("/channels/{}/rewards/{}/redeem", segment("slug", slug)?, segment("reward_id", reward_id)?),
    );
    let mut body = serde_json::Map::new();
    body.insert("transaction_id".into(), Value::String(transaction_id.into()));
    if let Some(m) = message {
        body.insert("message".into(), Value::String(m.into()));
    }
    let req = acting(Request::new(Method::Post, url), session)?;
    Ok(req.json(&Value::Object(body)))
}

/// Reads a [`followed_request`] answer.
pub fn parse_followed(status: u16, body: &str) -> Result<Followed, Error> {
    let v = http::json(status, body)?;
    let channels_val =
        get(&v, "channels").and_then(Value::as_array).ok_or_else(|| Error::shape("no `channels` array"))?;
    let channels = channels_val
        .iter()
        .filter_map(|c| {
            Some(FollowedChannel {
                channel_id: uint(c, "channel_id").map(ChannelId),
                slug: string(c, "channel_slug")?,
                username: string(c, "user_username"),
                live: boolean(c, "is_live").unwrap_or(false),
                viewers: uint(c, "viewer_count"),
                title: string(c, "session_title"),
                category: string(c, "category_name"),
                profile_picture: string(c, "profile_picture"),
                category_slug: string(c, "category_slug").filter(|s| !s.is_empty()),
                show_view_count: boolean(c, "show_view_count"),
                is_reserved: boolean(c, "is_reserved"),
            })
        })
        .collect();
    Ok(Followed { channels, next_cursor: uint(&v, "nextCursor") })
}

/// One channel in a [`search_request`] answer.
///
/// The answer's signed `playback_url` is dropped; [`channel_request`] has it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct SearchChannel {
    /// The channel id.
    pub channel_id: ChannelId,
    /// The streamer's user id.
    pub user_id: Option<UserId>,
    /// The channel's slug.
    pub slug: String,
    /// The streamer's username.
    pub username: Option<String>,
    /// Whether the channel is live now.
    pub live: bool,
    /// Follower total.
    pub followers_count: Option<u64>,
    /// Whether Kick verified the channel.
    pub verified: bool,
    /// Profile picture URL.
    pub profile_pic: Option<String>,
    /// The owner's bio.
    pub bio: Option<String>,
    /// Whether Kick banned the channel.
    pub is_banned: Option<bool>,
    /// Whether the channel records past broadcasts.
    pub vod_enabled: Option<bool>,
    /// Whether the channel takes subscriptions.
    pub subscription_enabled: Option<bool>,
    /// Whether the channel is an affiliate.
    pub is_affiliate: Option<bool>,
    /// Whether the channel can host others.
    pub can_host: Option<bool>,
    /// Whether the viewer follows it (`false` without a session).
    pub following: Option<bool>,
    /// Whether the viewer subscribes to it (`false` without a session).
    pub subscribed: Option<bool>,
}

/// Searches channels by name (`GET /api/search?searched_word=…`). Needs no session.
///
/// Kick answers 400 to a query under 3 characters and returns at most 20 channels.
pub fn search_request(endpoints: &Endpoints, query: &str) -> Result<Request, Error> {
    let q = query.trim();
    if q.is_empty() {
        return Err(Error::Invalid("empty search query".into()));
    }
    Ok(Request::new(Method::Get, format!("{}/api/search?searched_word={}", endpoints.website, http::encode(q))))
}

/// Reads a [`search_request`] answer.
pub fn parse_search(status: u16, body: &str) -> Result<Vec<SearchChannel>, Error> {
    let v = http::json(status, body)?;
    let channels = get(&v, "channels").and_then(Value::as_array).ok_or_else(|| Error::shape("no `channels` array"))?;
    Ok(channels
        .iter()
        .filter_map(|c| {
            Some(SearchChannel {
                channel_id: ChannelId(uint(c, "id")?),
                user_id: uint(c, "user_id").map(UserId),
                slug: string(c, "slug")?,
                username: get(c, "user").and_then(|u| string(u, "username")),
                live: boolean(c, "isLive").unwrap_or(false),
                followers_count: uint(c, "followers_count"),
                verified: get(c, "verified").is_some_and(Value::is_object),
                profile_pic: get(c, "user").and_then(|u| string(u, "profilePic")),
                bio: get(c, "user").and_then(|u| string(u, "bio")).filter(|s| !s.is_empty()),
                is_banned: boolean(c, "is_banned"),
                vod_enabled: boolean(c, "vod_enabled"),
                subscription_enabled: boolean(c, "subscription_enabled"),
                is_affiliate: boolean(c, "is_affiliate"),
                can_host: boolean(c, "can_host"),
                following: boolean(c, "following"),
                subscribed: boolean(c, "subscription"),
            })
        })
        .collect())
}

/// A channel's chat rules, as the website API gives them.
///
/// Units are inferred from the values seen. The pinned message is not read
/// here; [`history_request`] has it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct ChatroomSettings {
    /// The chatroom id.
    pub chatroom_id: ChatroomId,
    /// Seconds between one viewer's messages, when slow mode is on.
    pub slow_mode: Option<u64>,
    /// Whether only subscribers can chat.
    pub subscribers_only: bool,
    /// Minutes a viewer must have followed, when followers-only is on.
    pub followers_only: Option<u64>,
    /// Whether only emotes are allowed.
    pub emotes_only: bool,
    /// Minutes since sign-up a viewer needs, when on (43830 seen: a month).
    pub account_age: Option<u64>,
    /// Whether quick emotes show (`show_quick_emotes`).
    pub show_quick_emotes: bool,
    /// Whether banners show.
    pub show_banners: bool,
    /// Whether gifted subs are on.
    pub gifts_enabled: bool,
    /// Whether the weekly gifts leaderboard is on.
    pub gifts_week_enabled: bool,
    /// Whether the monthly gifts leaderboard is on.
    pub gifts_month_enabled: bool,
}

/// A channel's chat rules (`GET /api/v2/channels/<slug>/chatroom`). Needs no session.
pub fn chatroom_settings_request(endpoints: &Endpoints, slug: &str) -> Result<Request, Error> {
    Ok(Request::new(Method::Get, v2(endpoints, &format!("/channels/{}/chatroom", segment("slug", slug)?))))
}

/// Reads a [`chatroom_settings_request`] answer.
pub fn parse_chatroom_settings(status: u16, body: &str) -> Result<ChatroomSettings, Error> {
    let v = http::json(status, body)?;
    let mode = |key: &str| get(&v, key).filter(|m| boolean(m, "enabled").unwrap_or(false));
    // An enabled mode without its number reads as 0.
    let amount = |key: &str, field: &str| mode(key).map(|m| uint(m, field).unwrap_or(0));
    Ok(ChatroomSettings {
        chatroom_id: ChatroomId(uint(&v, "id").ok_or_else(|| Error::shape("no chatroom `id`"))?),
        slow_mode: amount("slow_mode", "message_interval"),
        subscribers_only: mode("subscribers_mode").is_some(),
        followers_only: amount("followers_mode", "min_duration"),
        emotes_only: mode("emotes_mode").is_some(),
        account_age: amount("account_age", "min_duration"),
        show_quick_emotes: mode("show_quick_emotes").is_some(),
        show_banners: mode("show_banners").is_some(),
        gifts_enabled: mode("gifts_enabled").is_some(),
        gifts_week_enabled: mode("gifts_week_enabled").is_some(),
        gifts_month_enabled: mode("gifts_month_enabled").is_some(),
    })
}

/// One stream's viewers in a [`current_viewers_request`] answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct StreamViewers {
    /// The livestream id.
    pub livestream_id: u64,
    /// Viewers now.
    pub viewers: u64,
    /// Whether the channel shows its count.
    pub show_view_count: bool,
}

/// Viewers of up to 10 live streams by **livestream id** (`GET /current-viewers?ids[]=…`). Needs no session.
///
/// Unknown or ended streams are left out of the answer.
pub fn current_viewers_request(endpoints: &Endpoints, livestream_ids: &[u64]) -> Result<Request, Error> {
    if livestream_ids.is_empty() || livestream_ids.len() > 10 {
        return Err(Error::Invalid("1 to 10 livestream ids".into()));
    }
    let q: Vec<String> = livestream_ids.iter().map(|id| format!("ids%5B%5D={id}")).collect();
    Ok(Request::new(Method::Get, format!("{}/current-viewers?{}", endpoints.website, q.join("&"))))
}

/// Reads a [`current_viewers_request`] answer. An entry without an id or a
/// count is left out: a gap, never a zero.
pub fn parse_current_viewers(status: u16, body: &str) -> Result<Vec<StreamViewers>, Error> {
    let v = http::json(status, body)?;
    let streams = v.as_array().ok_or_else(|| Error::shape("not an array"))?;
    Ok(streams
        .iter()
        .filter_map(|s| {
            Some(StreamViewers {
                livestream_id: uint(s, "livestream_id")?,
                viewers: uint(s, "viewers")?,
                show_view_count: boolean(s, "show_view_count").unwrap_or(true),
            })
        })
        .collect())
}

/// Generic escape hatch for calling any kick.com website endpoint with a viewer session.
///
/// `path` must start with `"/api/"` and cannot contain `".."` (directory traversal),
/// `"//"`, `"\\"`, `"#"`, `"@"`, whitespace, or control characters. Query strings
/// (`"?a=b"`) are allowed.
pub fn session_request(
    endpoints: &Endpoints,
    session: &str,
    method: Method,
    path: &str,
    body: Option<&Value>,
) -> Result<Request, Error> {
    if !path.starts_with("/api/") {
        return Err(Error::Invalid(format!("path must start with /api/, got {path:?}")));
    }
    if path.contains("..")
        || path.contains("//")
        || path.contains('\\')
        || path.contains('#')
        || path.contains('@')
        || path.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return Err(Error::Invalid(format!("path {path:?} contains forbidden characters")));
    }
    let url = format!("{}{path}", endpoints.website);
    let mut req = Request::new(method, url);
    if let Some(b) = body {
        req = req.json(b);
    }
    acting(req, session)
}

/// Reads a [`session_request`] answer as JSON.
pub fn parse_json(status: u16, body: &str) -> Result<Value, Error> {
    http::json(status, body)
}

/// A reward card won from a challenge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct RewardCard {
    /// Card id.
    pub id: Option<String>,
    /// Card rarity.
    pub rarity: Option<String>,
    /// Image URL of the card.
    pub card_url: Option<String>,
}

/// A Daily Reward or event challenge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct Challenge {
    /// Challenge id.
    pub id: String,
    /// Display name.
    pub name: Option<String>,
    /// Recurrence (`daily`, ...).
    pub recurrence: Option<String>,
    /// Status (`in_progress`, `claimable`, `claimed`, ...).
    pub status: String,
    /// Condition type (`watch_time_minutes`, ...).
    pub condition_type: Option<String>,
    /// Current progress toward the threshold.
    pub progress: Option<u64>,
    /// Progress threshold needed to complete the challenge.
    pub threshold: Option<u64>,
    /// Window start timestamp (RFC 3339).
    pub starts_at: Option<String>,
    /// Window end timestamp (RFC 3339).
    pub ends_at: Option<String>,
    /// Whether this is a featured/event challenge.
    pub featured: bool,
    /// Won card details, when claimed.
    pub winner: Option<RewardCard>,
}

/// Consolation progress awarded when a card won was already owned.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct Consolation {
    /// Watch time minutes credited.
    pub watch_time_minutes: Option<u64>,
    /// Next level badge indicator.
    pub next_level_badge: Option<String>,
}

/// The result of claiming a challenge.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[non_exhaustive]
pub struct ChallengeClaim {
    /// Reveal animation type.
    pub reveal_type: Option<String>,
    /// Won card details.
    pub winner: Option<RewardCard>,
    /// Consolation progress when the card was already owned.
    pub consolation: Option<Consolation>,
}

fn parse_reward_card(v: &Value) -> Option<RewardCard> {
    if !v.is_object() {
        return None;
    }
    Some(RewardCard { id: id_string(v, "id"), rarity: string(v, "rarity"), card_url: string(v, "card_url") })
}

fn parse_consolation(v: &Value) -> Option<Consolation> {
    if !v.is_object() {
        return None;
    }
    Some(Consolation {
        watch_time_minutes: uint(v, "watch_time_minutes"),
        next_level_badge: id_string(v, "next_level_badge"),
    })
}

/// The viewer's Daily Reward and event challenges (`GET /gamification/challenges`).
///
/// kick.com's private website API, reverse-engineered, not recorded yet.
pub fn challenges_request(endpoints: &Endpoints, session: &str) -> Result<Request, Error> {
    let url = format!("{}/gamification/challenges", web_api(endpoints));
    acting(Request::new(Method::Get, url), session)
}

/// Reads a [`challenges_request`] answer.
pub fn parse_challenges(status: u16, body: &str) -> Result<Vec<Challenge>, Error> {
    let v = http::json(status, body)?;
    let target = get(&v, "data").unwrap_or(&v);
    let list = target.as_array().ok_or_else(|| Error::shape("`data` is not an array"))?;
    Ok(list
        .iter()
        .filter_map(|c| {
            let id = id_string(c, "id")?;
            let status = string(c, "status")?;
            let condition = get(c, "condition");
            let window = get(c, "window");
            Some(Challenge {
                id,
                name: string(c, "name"),
                recurrence: string(c, "recurrence"),
                status,
                condition_type: condition.and_then(|cond| string(cond, "type")),
                progress: condition.and_then(|cond| uint(cond, "progress")),
                threshold: condition.and_then(|cond| uint(cond, "threshold")),
                starts_at: window.and_then(|w| string(w, "starts_at")),
                ends_at: window.and_then(|w| string(w, "ends_at")),
                featured: boolean(c, "featured") == Some(true),
                winner: get(c, "winner").and_then(parse_reward_card),
            })
        })
        .collect())
}

/// Claims one Daily Reward or event challenge (`POST /gamification/challenges/{id}/claim`).
///
/// kick.com's private website API, reverse-engineered, not recorded yet.
pub fn claim_challenge_request(endpoints: &Endpoints, session: &str, challenge_id: &str) -> Result<Request, Error> {
    if challenge_id.trim().is_empty() {
        return Err(Error::Invalid("blank challenge id".into()));
    }
    let id = segment("challenge_id", challenge_id)?;
    let url = format!("{}/gamification/challenges/{id}/claim", web_api(endpoints));
    acting(Request::new(Method::Post, url), session)
}

/// Reads a [`claim_challenge_request`] answer.
pub fn parse_challenge_claim(status: u16, body: &str) -> Result<ChallengeClaim, Error> {
    let v = http::json(status, body)?;
    let root = get(&v, "data").unwrap_or(&v);
    Ok(ChallengeClaim {
        reveal_type: string(root, "reveal_type"),
        winner: get(root, "winner").and_then(parse_reward_card),
        consolation: get(root, "consolation").and_then(parse_consolation),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_viewers_take_1_to_10_ids() {
        let e = Endpoints::default();
        let r = current_viewers_request(&e, &[1, 2]).unwrap();
        assert_eq!(r.url, "https://kick.com/current-viewers?ids%5B%5D=1&ids%5B%5D=2");
        assert!(current_viewers_request(&e, &[]).is_err());
        assert!(current_viewers_request(&e, &[7; 11]).is_err());
        let body = r#"[{"livestream_id":1,"viewers":5,"show_view_count":false},{"viewers":3},{"livestream_id":2},"x"]"#;
        assert_eq!(
            parse_current_viewers(200, body).unwrap(),
            vec![StreamViewers { livestream_id: 1, viewers: 5, show_view_count: false }]
        );
        assert!(parse_current_viewers(200, "{}").is_err());
    }

    #[test]
    fn followers_come_as_numbers_or_strings() {
        for n in ["123", "\"123\""] {
            let body = format!(
                r#"{{"id":5,"user_id":6,"slug":"a","followers_count":{n},"chatroom":{{"id":7}},"livestream":null}}"#
            );
            let c = parse_channel(200, &body).unwrap();
            assert_eq!(c.followers_count, Some(123));
            assert_eq!(c.chatroom_id, ChatroomId(7));
            assert!(!c.live);
        }
        assert!(parse_channel(200, r#"{"id":5}"#).is_err());
        let body = r#"{"id":5,"chatroom":{"id":7},"playback_url":"https://x/master.m3u8?token=sekrit"}"#;
        let c = parse_channel(200, body).unwrap();
        assert_eq!(c.playback_url.as_deref(), Some("https://x/master.m3u8?token=sekrit"));
        let shown = format!("{c:?}");
        assert!(!shown.contains("sekrit") && shown.contains("playback_url: Some(\"[redacted]\")"), "{shown}");
        assert_eq!(parse_channel(404, "{}").unwrap_err().status(), Some(404));
    }

    #[test]
    fn acting_carries_the_session() {
        let e = Endpoints::default();
        let r = timeout_request(&e, "sess", "somechannel", "bob", 5).unwrap();
        assert_eq!(r.url, "https://kick.com/api/v2/channels/somechannel/bans");
        assert!(r.headers.contains(&("authorization".into(), "Bearer sess".into())));
        assert!(timeout_request(&e, "s", "x", "b", 0).is_err());
        let reply = ReplyTarget { message_id: "m1", content: "hi", sender_id: UserId(9), sender_username: "Ann" };
        let r = send_request(&e, "s", ChatroomId(3), "yo", "123", Some(&reply)).unwrap();
        let body: Value = serde_json::from_str(r.body.as_deref().unwrap()).unwrap();
        assert_eq!(body["thread_parent_id"], "m1");
        assert_eq!(body["metadata"]["original_sender"]["id"], 9);
        let r = send_request(&e, "s", ChatroomId(3), "yo", "123", None).unwrap();
        assert_eq!(r.url, "https://kick.com/api/v2/messages/send/3");
        let body: Value = serde_json::from_str(r.body.as_deref().unwrap()).unwrap();
        assert_eq!(body, json!({ "content": "yo", "type": "message", "message_ref": "123" }));
        assert!(send_request(&e, "s", ChatroomId(3), "  ", "1", None).is_err());
        assert!(send_request(&e, "s\r\nx: y", ChatroomId(3), "yo", "1", None).is_err());
        for (r, m) in [
            (follow_request(&e, "sess", "somechannel"), Method::Post),
            (unfollow_request(&e, "sess", "somechannel"), Method::Delete),
        ] {
            let r = r.unwrap();
            assert_eq!(r.method, m);
            assert_eq!(r.url, "https://kick.com/api/v2/channels/somechannel/follow");
            assert!(r.headers.contains(&("authorization".into(), "Bearer sess".into())));
            assert!(r.headers.contains(&("x-app-platform".into(), "web".into())));
            assert!(r.body.is_none());
        }
    }

    #[test]
    fn path_segments_cannot_move_the_path() {
        let e = Endpoints::default();
        for bad in ["", ".", ".."] {
            assert!(matches!(channel_request(&e, bad), Err(Error::Invalid(_))), "{bad:?}");
            assert!(channel_user_request(&e, bad, "bob").is_err());
            assert!(channel_user_request(&e, "somechannel", bad).is_err());
            assert!(me_request(&e, "s", bad).is_err());
            assert!(ban_request(&e, "s", bad, "bob").is_err());
            assert!(timeout_request(&e, "s", bad, "bob", 5).is_err());
            assert!(unban_request(&e, "s", bad, "bob").is_err());
            assert!(unban_request(&e, "s", "somechannel", bad).is_err());
            assert!(delete_message_request(&e, "s", ChatroomId(1), bad).is_err());
            assert!(pin_request(&e, "s", bad, &json!({}), 5).is_err());
            assert!(unpin_request(&e, "s", bad).is_err());
            assert!(follow_request(&e, "s", bad).is_err());
            assert!(unfollow_request(&e, "s", bad).is_err());
        }
        // A dot inside a name is fine, and other characters are encoded.
        let r = channel_user_request(&e, "some.channel", "a/b").unwrap();
        assert_eq!(r.url, "https://kick.com/api/v2/channels/some.channel/users/a%2Fb");
        let r = delete_message_request(&e, "s", ChatroomId(1), "m-1").unwrap();
        assert_eq!(r.url, "https://kick.com/api/v2/chatrooms/1/messages/m-1");
    }

    #[test]
    fn followed_channels_and_session_requests() {
        let e = Endpoints::default();
        let r = followed_request(&e, "sess", None).unwrap();
        assert_eq!(r.url, "https://kick.com/api/v2/channels/followed");
        assert!(r.headers.contains(&("authorization".into(), "Bearer sess".into())));
        assert!(r.headers.contains(&("x-app-platform".into(), "web".into())));
        let r = followed_request(&e, "sess", Some(42)).unwrap();
        assert_eq!(r.url, "https://kick.com/api/v2/channels/followed?cursor=42");

        let body = r#"{"channels":[{"channel_slug":"a","user_username":"A","is_live":true,"viewer_count":"12","session_title":"t","category_name":"Just Chatting","profile_picture":null},{"is_live":false}],"nextCursor":24}"#;
        let f = parse_followed(200, body).unwrap();
        assert_eq!(f.channels.len(), 1);
        assert_eq!(
            f.channels[0],
            FollowedChannel {
                channel_id: None,
                slug: "a".into(),
                username: Some("A".into()),
                live: true,
                viewers: Some(12),
                title: Some("t".into()),
                category: Some("Just Chatting".into()),
                profile_picture: None,
                category_slug: None,
                show_view_count: None,
                is_reserved: None,
            }
        );
        assert_eq!(f.next_cursor, Some(24));

        let body_null = r#"{"channels":[{"channel_slug":"a"}],"nextCursor":null}"#;
        let f = parse_followed(200, body_null).unwrap();
        assert_eq!(f.next_cursor, None);

        assert!(parse_followed(200, r#"{"nextCursor":1}"#).is_err());
        assert_eq!(parse_followed(401, "{}").unwrap_err().status(), Some(401));

        let r = session_request(&e, "sess", Method::Get, "/api/v1/user", None).unwrap();
        assert_eq!(r.url, "https://kick.com/api/v1/user");
        assert_eq!(r.method, Method::Get);
        assert!(r.headers.contains(&("authorization".into(), "Bearer sess".into())));
        assert!(r.headers.contains(&("x-app-platform".into(), "web".into())));

        let r = session_request(&e, "sess", Method::Get, "/api/v2/channels/x/followers?page=2", None).unwrap();
        assert_eq!(r.url, "https://kick.com/api/v2/channels/x/followers?page=2");

        for bad in [
            "",
            "api/v1/user",
            "/api/../x",
            "//evil.com/api",
            "/api/v1/a b",
            "/api/v1/x#y",
            "/api/v1/x@y",
            "/api\\x",
            "/api/v1/x\r\ny",
        ] {
            assert!(session_request(&e, "sess", Method::Get, bad, None).is_err(), "{bad:?}");
        }

        let body_val = json!({"hello": "world"});
        let r = session_request(&e, "sess", Method::Post, "/api/v1/test", Some(&body_val)).unwrap();
        assert_eq!(r.method, Method::Post);
        assert_eq!(r.body.as_deref(), Some(r#"{"hello":"world"}"#));

        assert!(session_request(&e, "sess\r\nx: y", Method::Get, "/api/v1/user", None).is_err());

        let j = parse_json(200, r#"{"ok":true}"#).unwrap();
        assert_eq!(j["ok"], true);
        assert_eq!(parse_json(404, "{}").unwrap_err().status(), Some(404));
    }

    #[test]
    fn thumbnail_lives_on_the_web_host() {
        let e = Endpoints::default();
        assert_eq!(
            thumbnail_url(&e, ChannelId(205), 360).unwrap(),
            "https://web.kick.com/api/v1/channels/205/thumbnail.jpeg?height=360"
        );
        assert!(thumbnail_url(&e, ChannelId(205), 0).is_err());
        let local = Endpoints::default().with_realtime("http://localhost:1/realtime");
        assert!(thumbnail_url(&local, ChannelId(1), 160).unwrap().starts_with("http://localhost:1/channels/1/"));
    }

    #[test]
    fn chatroom_settings_read_modes() {
        let r = chatroom_settings_request(&Endpoints::default(), "abc").unwrap();
        assert_eq!(r.url, "https://kick.com/api/v2/channels/abc/chatroom");
        assert!(chatroom_settings_request(&Endpoints::default(), "..").is_err());
        let body = r#"{"id":668,"slow_mode":{"enabled":false,"message_interval":5},"subscribers_mode":{"enabled":true},
            "followers_mode":{"enabled":true,"min_duration":60},"emotes_mode":{"enabled":false},"account_age":{"enabled":true}}"#;
        let s = parse_chatroom_settings(200, body).unwrap();
        assert_eq!(s.chatroom_id, ChatroomId(668));
        assert_eq!((s.slow_mode, s.followers_only, s.account_age), (None, Some(60), Some(0)));
        assert!(s.subscribers_only && !s.emotes_only);
        assert!(parse_chatroom_settings(200, r#"{"slow_mode":{"enabled":true}}"#).is_err());
        assert_eq!(parse_chatroom_settings(404, "{}").unwrap_err().status(), Some(404));
    }

    #[test]
    fn channel_points_rewards_points_and_redeem() {
        let e = Endpoints::default();
        let r = rewards_request(&e, "abc").unwrap();
        assert_eq!(r.url, "https://kick.com/api/v2/channels/abc/rewards");
        assert!(rewards_request(&e, "..").is_err());

        let body = r##"{"data":[
            {"id":"01A","title":"Rew 1","cost":100,"description":"","is_enabled":true,"is_paused":false,"is_user_input_required":false,"prompt":"","background_color":"#fff"},
            {"id":"01B","title":"Rew 2","cost":200,"description":"desc","is_enabled":false,"is_paused":true,"is_user_input_required":true,"prompt":"type","background_color":""}
        ]}"##;
        let rew = parse_rewards(200, body).unwrap();
        assert_eq!(rew.len(), 2);
        assert_eq!(rew[0].id, "01A");
        assert_eq!(rew[0].description, None);
        assert_eq!(rew[0].prompt, None);
        assert_eq!(rew[0].background_color.as_deref(), Some("#fff"));
        assert!(rew[0].is_enabled && !rew[0].is_paused && !rew[0].is_user_input_required);
        assert_eq!(rew[1].id, "01B");
        assert_eq!(rew[1].description.as_deref(), Some("desc"));
        assert_eq!(rew[1].prompt.as_deref(), Some("type"));
        assert_eq!(rew[1].background_color, None);
        assert!(!rew[1].is_enabled && rew[1].is_paused && rew[1].is_user_input_required);

        assert!(parse_rewards(200, r#"{"data":"not an array"}"#).is_err());

        let p = points_request(&e, "sess", "abc").unwrap();
        assert_eq!(p.url, "https://kick.com/api/v2/channels/abc/points");
        assert!(p.headers.contains(&("authorization".into(), "Bearer sess".into())));
        assert!(p.headers.contains(&("x-app-platform".into(), "web".into())));

        assert_eq!(parse_points(200, r#"{"data":{"points":1234}}"#).unwrap(), 1234);
        assert!(parse_points(200, r#"{"data":{}}"#).is_err());
        assert_eq!(parse_points(401, r#"{"message":"Unauthenticated."}"#).unwrap_err().status(), Some(401));

        let red1 = redeem_request(&e, "sess", "abc", "01A", "tx-1", None).unwrap();
        assert_eq!(red1.url, "https://kick.com/api/v2/channels/abc/rewards/01A/redeem");
        let body1: Value = serde_json::from_str(red1.body.as_deref().unwrap()).unwrap();
        assert_eq!(body1["transaction_id"], "tx-1");
        assert!(body1.get("message").is_none());

        let red2 = redeem_request(&e, "sess", "abc", "01A", "tx-1", Some("hello")).unwrap();
        let body2: Value = serde_json::from_str(red2.body.as_deref().unwrap()).unwrap();
        assert_eq!(body2["message"], "hello");

        assert!(redeem_request(&e, "sess", "abc", "01A", "", None).is_err());
        assert!(redeem_request(&e, "sess", "abc", "01A", "   ", None).is_err());
        assert!(redeem_request(&e, "sess", "abc", "01A", &"a".repeat(65), None).is_err());
        assert!(redeem_request(&e, "sess", "abc", "01A", "tx-1", Some("")).is_err());
        assert!(redeem_request(&e, "sess", "abc", "01A", "tx-1", Some("   ")).is_err());
        assert!(redeem_request(&e, "sess", "abc", "01A", "tx-1", Some(&"a".repeat(501))).is_err());
        assert!(redeem_request(&e, "sess", "abc", "..", "tx-1", None).is_err());
    }

    #[test]
    fn daily_rewards_requests_and_parsers() {
        let e = Endpoints::default();
        let r = challenges_request(&e, "s").unwrap();
        assert_eq!(r.url, "https://web.kick.com/api/v1/gamification/challenges");
        assert_eq!(r.method, Method::Get);
        assert!(r.headers.contains(&("authorization".into(), "Bearer s".into())));
        assert!(r.headers.contains(&("x-app-platform".into(), "web".into())));

        let r = claim_challenge_request(&e, "s", "01J/x").unwrap();
        assert_eq!(
            r.url,
            format!(
                "https://web.kick.com/api/v1/gamification/challenges/{}/claim",
                segment("challenge_id", "01J/x").unwrap()
            )
        );
        assert_eq!(r.url, "https://web.kick.com/api/v1/gamification/challenges/01J%2Fx/claim");
        assert_eq!(r.method, Method::Post);
        assert!(r.body.is_none());
        assert!(claim_challenge_request(&e, "s", "").is_err());
        assert!(claim_challenge_request(&e, "s", "   ").is_err());

        let r = level_request(&e, "s").unwrap();
        assert_eq!(r.url, "https://web.kick.com/api/v1/gamification/user/level");
        assert_eq!(r.method, Method::Get);
        assert!(r.headers.contains(&("authorization".into(), "Bearer s".into())));
        assert!(r.headers.contains(&("x-app-platform".into(), "web".into())));

        let body = r#"{
            "data": [
                {
                    "id": "c1",
                    "name": "Daily Watch",
                    "recurrence": "daily",
                    "status": "in_progress",
                    "condition": {
                        "type": "watch_time_minutes",
                        "progress": 37,
                        "threshold": 60
                    },
                    "window": {
                        "ends_at": "2026-11-30T23:59:59Z"
                    },
                    "featured": false
                },
                {
                    "id": 42,
                    "name": "Event Challenge",
                    "status": "claimed",
                    "featured": true,
                    "winner": {
                        "id": "card_1",
                        "rarity": "legendary",
                        "card_url": "https://example.com/card.png"
                    }
                },
                {
                    "id": "c3"
                }
            ]
        }"#;
        let list = parse_challenges(200, body).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(
            list[0],
            Challenge {
                id: "c1".into(),
                name: Some("Daily Watch".into()),
                recurrence: Some("daily".into()),
                status: "in_progress".into(),
                condition_type: Some("watch_time_minutes".into()),
                progress: Some(37),
                threshold: Some(60),
                starts_at: None,
                ends_at: Some("2026-11-30T23:59:59Z".into()),
                featured: false,
                winner: None,
            }
        );
        assert_eq!(
            list[1],
            Challenge {
                id: "42".into(),
                name: Some("Event Challenge".into()),
                recurrence: None,
                status: "claimed".into(),
                condition_type: None,
                progress: None,
                threshold: None,
                starts_at: None,
                ends_at: None,
                featured: true,
                winner: Some(RewardCard {
                    id: Some("card_1".into()),
                    rarity: Some("legendary".into()),
                    card_url: Some("https://example.com/card.png".into()),
                }),
            }
        );

        assert!(parse_challenges(401, "{}").is_err());
        assert!(parse_challenges(200, r#"{"data": {}}"#).is_err());

        let body1 = r#"{
            "data": {
                "reveal_type": "instant",
                "winner": {
                    "id": "c1",
                    "rarity": "rare",
                    "card_url": "https://example.com/c1.png"
                }
            }
        }"#;
        let claim1 = parse_challenge_claim(200, body1).unwrap();
        assert_eq!(claim1.reveal_type, Some("instant".into()));
        assert_eq!(
            claim1.winner,
            Some(RewardCard {
                id: Some("c1".into()),
                rarity: Some("rare".into()),
                card_url: Some("https://example.com/c1.png".into()),
            })
        );
        assert_eq!(claim1.consolation, None);

        let body2 = r#"{
            "data": {
                "consolation": {
                    "watch_time_minutes": 12,
                    "next_level_badge": 43
                }
            }
        }"#;
        let claim2 = parse_challenge_claim(200, body2).unwrap();
        assert_eq!(
            claim2.consolation,
            Some(Consolation { watch_time_minutes: Some(12), next_level_badge: Some("43".into()) })
        );

        let body_level = r#"{"data":{"level":42,"progress_xp":120,"xp_to_next_level":80}}"#;
        let ul = parse_level(200, body_level).unwrap();
        assert_eq!(ul, UserLevel { level: 42, progress_xp: 120, xp_to_next_level: 80, badge_image: None });
        let body_noxp = r#"{"data":{"level":10}}"#;
        let ul2 = parse_level(200, body_noxp).unwrap();
        assert_eq!(ul2, UserLevel { level: 10, progress_xp: 0, xp_to_next_level: 0, badge_image: None });
        assert!(parse_level(200, r#"{"data":{}}"#).is_err());
    }

    #[test]
    fn gamification_level_and_streak() {
        let e = Endpoints::default();
        let r = level_request(&e, "s").unwrap();
        assert_eq!(r.url, "https://web.kick.com/api/v1/gamification/user/level");
        assert!(r.headers.contains(&("authorization".into(), "Bearer s".into())));
        assert!(r.headers.contains(&("x-app-platform".into(), "web".into())));

        let example_level = r#"{"data": {"level": 49, "progress_xp": 830, "xp_to_next_level": 170, "badge": {"image_url": "https://example.com/img.png", "animated_image_url": "https://example.com/anim.gif"}}}"#;
        let l = parse_level(200, example_level).unwrap();
        assert_eq!(
            l,
            UserLevel {
                level: 49,
                progress_xp: 830,
                xp_to_next_level: 170,
                badge_image: Some("https://example.com/anim.gif".into()),
            }
        );

        let string_xp = r#"{"data": {"level": 49, "progress_xp": "830", "xp_to_next_level": "170"}}"#;
        let l_str = parse_level(200, string_xp).unwrap();
        assert_eq!(l_str.progress_xp, 830);
        assert_eq!(l_str.xp_to_next_level, 170);
        assert_eq!(l_str.badge_image, None);

        let fallback_badge = r#"{"data": {"level": 1, "badge": {"image_url": "https://example.com/img.png"}}}"#;
        let l_fallback = parse_level(200, fallback_badge).unwrap();
        assert_eq!(l_fallback.badge_image, Some("https://example.com/img.png".into()));

        assert!(parse_level(403, r#"{"data":{"type":"Forbidden"}}"#).is_err());
        assert!(parse_level(200, r#"{"data":{}}"#).is_err());
        assert!(parse_level(200, r#"{"data":null}"#).is_err());

        let sr = streak_request(&e, "s", 7).unwrap();
        assert_eq!(sr.url, "https://web.kick.com/api/v1/gamification/streak?window_size=7");
        assert!(sr.headers.contains(&("authorization".into(), "Bearer s".into())));
        assert!(sr.headers.contains(&("x-app-platform".into(), "web".into())));

        assert!(streak_request(&e, "s", 0).is_err());
        assert!(streak_request(&e, "s", 32).is_err());

        let example_streak = r#"{"data": {"current_streak": 3, "window": {"cells": [{"streak_number": 1, "status": "claimed"}, {"streak_number": 2, "status": "claimed"}, {"streak_number": 3, "status": "claimed"}, {"streak_number": 4, "status": "pending"}, {"streak_number": 5, "status": "future"}]}, "recharge": {"balance": 1, "unavailable_reason": null, "gap": {"start": 4, "end": 5}, "top_percentage_after_recharge": 12}}}"#;
        let s = parse_streak(200, example_streak).unwrap();
        assert_eq!(s.current_streak, 3);
        assert_eq!(s.recharges, 1);
        assert!(s.can_recharge);
        assert_eq!(s.cells.len(), 5);
        assert_eq!(s.cells[0], StreakCell { streak_number: 1, status: "claimed".into() });
        assert_eq!(s.cells[3], StreakCell { streak_number: 4, status: "pending".into() });

        let no_gap = r#"{"data": {"current_streak": 3, "recharge": {"balance": 1, "unavailable_reason": "no_gap"}}}"#;
        let s_no_gap = parse_streak(200, no_gap).unwrap();
        assert_eq!(s_no_gap.recharges, 1);
        assert!(!s_no_gap.can_recharge);

        let balance_zero = r#"{"data": {"current_streak": 3, "recharge": {"balance": 0, "unavailable_reason": null}}}"#;
        let s_bal_zero = parse_streak(200, balance_zero).unwrap();
        assert_eq!(s_bal_zero.recharges, 0);
        assert!(!s_bal_zero.can_recharge);

        let missing_recharge = r#"{"data": {"current_streak": 3}}"#;
        let s_no_rec = parse_streak(200, missing_recharge).unwrap();
        assert_eq!(s_no_rec.recharges, 0);
        assert!(!s_no_rec.can_recharge);
        assert!(s_no_rec.cells.is_empty());
    }
}
