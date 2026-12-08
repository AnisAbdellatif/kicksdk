# kicksdk feature map

Inventory of everything kicksdk does and how it is structured, written as the
template for a Twitch SDK. Source of truth is the code (`crates/kicksdk/src`);
facts about Kick itself are in [KICK.md](KICK.md), design rationale in
[architecture.md](architecture.md). Section 1 is the structure to copy,
section 2 the feature inventory, section 3 the Kick→Twitch mapping.

## 1. Structure to keep (platform independent)

| # | Convention | Where | Keep for Twitch? |
|---|---|---|---|
| 1 | **Sans-I/O core.** No sockets, no clock, no sleep. Time is a `now: u64` ms argument. | whole core | Yes, the whole point |
| 2 | **Builder + parser pairs.** `x_request(endpoints, token, args) -> Request`, `parse_x(status, body) -> Result<T, Error>`. Builders that can refuse return `Result`. | `public_api`, `website`, `oauth` | Yes |
| 3 | **`Request`** = method, url, headers, body. `Debug` redacts `authorization`, `client_secret`. | `http.rs` | Yes |
| 4 | **`Endpoints`** = overridable base URLs (`api`, `id`, `website`, `realtime`, `viewer`), `with_*` builders. Every builder takes one. | `http.rs` | Yes (`helix`, `id`, `eventsub`, `irc`) |
| 5 | **`Error`** keeps the HTTP status; `status()`, `is_rate_limited()`. Distinguishes "platform said 429" from "shape changed". | `http.rs` | Yes |
| 6 | **Input validation in builders**: empty/`.`/`..` path segments, control chars in tokens, batch-size caps, length caps (constants exported: `BATCH`, `MAX_CHARACTERS`, ...). | `public_api*` | Yes, new limits per Twitch docs |
| 7 | **Lenient parse, strict types.** `lenient.rs` reads a field or `None`; numbers as strings tolerated; `Option` fields; public enums/structs `#[non_exhaustive]`; unknown events → `Unknown { name }`, never an error. | `lenient.rs`, `events.rs` | Yes |
| 8 | **Typed IDs** (`UserId`, `ChannelId`, `ChatroomId`). | `ids.rs` | Yes; Twitch ids are strings, so a string newtype |
| 9 | **`Page<T>` + cursor** for pagination; driver loops (`fetchAllFollowed`). | `public_api.rs` | Yes (Helix `pagination.cursor`) |
| 10 | **Realtime `Session` state machine.** Timed inputs `open/receive/tick/refresh(now_ms)`, plus `closed()`; output `Vec<Action>`; `deadline()` is milliseconds; `is_connected/is_subscribed`. | `realtime/session.rs` | Yes, one per transport |
| 11 | **`Action` enum**: `Send`, `Close{code,reason,terminal,retry_after_ms}`, `RefreshToken`, `Connected`, `Subscribed`, `Unsubscribed`, `SubscribeFailed{temporary}`, `Event{channel,name,data,event}`. | same | Yes, reuse the shape |
| 12 | **`Backoff`**: host-owned reconnect delay, random supplied by host, escalates on terminal closes. `retry_after_ms(code)` classifies close codes. | `realtime/backoff.rs` | Yes; new code table |
| 13 | **Typed event enum** (`KickEvent`) parsed from `(name, data)`. | `events.rs` | Yes (`TwitchEvent`) |
| 14 | **Webhook verify** with explicit `Freshness` (`Freshness::at(now_secs)` / `Skip`; custom `Within { now, tolerance_secs }` uses Unix seconds), `Headers::from_pairs`, `PublicKey`, then `parse(type, body)`. Body verified as raw bytes. | `webhooks.rs` | Pattern yes; algorithm differs (HMAC-SHA256, see 3) |
| 15 | **Secret hygiene**: `Debug` hides tokens; `Serialize` keeps them. | all token types | Yes |
| 16 | **`dispatch` module**: every function by name, JSON in/out; sessions by method name. C ABI, Python, Dart sit on it for free. | `dispatch.rs` | Yes, biggest leverage |
| 17 | **Hand-written typed bindings** where needed: Wasm, Elixir NIF (`DirtyCpu` twin above 4 KiB, string-key terms). | `kicksdk-wasm`, `kicksdk-nif` | Yes |
| 18 | **Thin driver per language** that owns I/O around a `Session`: `connectChat` (JS), `kicksdk.aio.connect_chat` (Py), `connectChat` (Dart), Elixir `Realtime`. | `bindings/*` | Yes |
| 19 | **Fixtures are the contract.** Anonymized real recordings in `fixtures/`, read by every language's suite. `tools/record-api.mjs`, anonymizer. | `fixtures/`, `tools/` | Yes |
| 20 | **Precompiled binaries with checksum + source fallback** per ecosystem; tag-driven release plan. | `scripts/`, `docs/releasing.md` | Yes, reuse scripts |
| 21 | **Docs generated from the code** (`scripts/docs/`): per-function table across languages. | `scripts/docs` | Yes |
| 22 | **Evidence doc** (`KICK.md`): every platform fact with where/when seen; unofficial parts flagged. | `docs/KICK.md` | Yes (`TWITCH.md`) |

Layout of the workspace: `crates/kicksdk` (core), `-wasm`, `-nif`, `-ffi`
(C ABI + header), `bindings/{js,python,dart,elixir}`, `examples/<lang>`,
`fixtures/`, `tools/`, `scripts/`.

## 2. Feature inventory (Kick)

### 2.1 `http`: plumbing
`Endpoints`, `Method`, `Request`, `Error` (status, rate-limit flag).

### 2.2 `oauth` (id.kick.com, official)
- `Scope` enum (13 + `Other`): `parse_list`, `join`, `as_str`
- `Pkce`: `from_random`, `from_verifier`, `verifier`, `challenge` (S256). JS/Python/Dart add secure random `newPkce`/`newState` helpers
- `authorize_url`, `code_request` (exchange), `refresh_request`, `parse_user_token` → `UserToken`
- `revoke_request`/`parse_revoke` (with `TokenTypeHint`), `introspect_request`/`parse_introspect` → `Introspection`

### 2.3 `public_api` (api.kick.com `/public/v1`, `/v2`, official)
| Area | Functions |
|---|---|
| App token | `token_request`, `parse_token` → `AppToken` (client credentials) |
| Livestreams | `livestreams_request(s)` (by user ids, 100/req, auto-split), `livestreams_page_request`, `parse_livestreams(_page)`, stats: `livestream_stats_request`, `parse_livestream_stats` |
| Channels | `channels_by_ids_request`, `channels_by_slugs_request`, `parse_channels` (50/req) |
| Users | `users_request`, `parse_users` |
| Categories | `categories_request`, `parse_categories` (paged) |
| Kicks | `kicks_leaderboard_request`, `parse_kicks_leaderboard` |
| Signing key | `public_key_request`, `parse_public_key` |
| Webhook subs | `subscribe_request`, `subscriptions_request`, `parse_subscriptions`, `unsubscribe_requests` |
| `chat` | `send_request` (`Sender` user/bot, reply), `parse_send`, `delete_request`; limits 500 chars / 2048 bytes |
| `moderation` | `ban_request`, `timeout_request` (max 10080 min), `unban_request` |
| `channels` | `update_request` (title, category, tags ≤10) |
| `rewards` | list/create/update/delete, `parse_reward(s)`; redemptions: list by status or ids, accept, reject, `parse_redemptions`, `parse_failures` |
| `ads` | `ad_break_request` (7-90 s), `parse_ad_break`, `status_request`, `parse_status`, `enroll_request` |
| `drops` | `claims_request` (`ClaimFilter`), `parse_claims`, `update_claims_request` |
| common | `parse_done` for empty-body success |

### 2.4 `website` (kick.com/api and web.kick.com/api/v1, unofficial, used by Kick's frontend)
- Anonymous: `channel_request`/`parse_channel` (chatroom id, live state, followers, `playback_url`), `history_request` (chat history + pin), `channel_user_request` (user card), `search_request`, `chatroom_settings_request` (rules/modes), `emotes_request`, `channel_links_request`, `channel_videos_request`/`video_request` (past broadcasts, `ChannelVideo`), `rewards_request` (channel-points rewards), `current_viewers_request` (many streams at once), `featured_request`, `similar_request`, `thumbnail_url`
- With viewer `session_token`: `me_request` (`can_moderate`), `user_request`, `followed_request` (+ JS `fetchAllFollowed`), `follow_request`/`unfollow_request`, `send_request` (+ `ReplyTarget`), `ban/timeout/unban/delete_message/pin/unpin_request`, `sidebar_request`, `level_request`, `streak_request`, `points_request`, `redeem_request`, `challenges_request`/`claim_challenge_request`, generic `session_request` + `parse_json` escape hatch
- Not possible: email/password login (blocked by Kasada, KICK.md §5.4.1)

### 2.5 `realtime` (chat feed, Centrifugo, unofficial)
- Discovery: `chat_connection_request`, `connection_request`, `parse_connection` → `Connection` (`centrifugo_url()`), guest `token_request`/`parse_token`
- Channels: `chat_channels(chatroom, channel)`, `points_channel(user)`
- `REQUIRED_ORIGIN = https://kick.com`
- `Session` + `SessionOptions` + `Action` (see §1 #10-12), `Backoff`, `retry_after_ms`
- Behaviours: per-connection command ids, subscribe refusal handling (retry on 2500-2999, close on second), ping interval + grace, token refresh before expiry, bounded server-provided values, saturating time maths

### 2.6 `events` (typed feed events)
`KickEvent`: `ChatMessage`, `MessageDeleted`, `UserBanned`, `UserUnbanned`, `ChatroomCleared`, `PinCreated`, `PinDeleted`, `Subscription`, `GiftedSubscriptions`, `KicksGifted`, `RewardRedeemed`, `PointsUpdated`, `Host`, `HostDuplicate`, `HostingOut`, `StreamLive`, `StreamEnded`, `PollUpdated`, `PollDeleted`, `Unknown{name}`. Helpers: `events::parse(name, data)`, `chat_message`, `names::*` constants. Supporting types: `UserRef`, `Badge`, `Sender`, `ReplyTo`, `ChatMessage`.

### 2.7 `content` (message text)
`parse` / `parse_rich` → `Vec<Part>` (text, emote, and in rich: mention, link), `combine` flag, `emote_url`.

### 2.8 `webhooks` (official)
`Headers::from_pairs`, `PublicKey::from_pem`, `Freshness`, `verify`/`verify_pem` (RSA PKCS#1 SHA-256, 5 min tolerance), `parse(type, body)` → `WebhookEvent`: `LivestreamStatus`, `LivestreamMetadata`, `Followed`, `Subscription` (new/renewal), `SubscriptionGifts`, `KicksGifted`, `ChatMessage`, `Banned`, `RewardRedemption`, `Other`. `WebhookError`: missing/malformed header, bad key, mismatch, stale.

### 2.9 `hls`
`parse_master`, `rewrite_prefetch`, `HlsVariant` (playlist handling for the live stream).

### 2.9a `viewer` (presence, unofficial)
`page_request`, `bundle_urls`, `find_client_token` (the client token, found in Kick's own scripts at run time), `watch_request`/`parse_watch` → `Watch`, `token_request`/`parse_token`, `connect_url`, and the `Session` state machine (`open/receive/tick`, `Action::{Send, Close}`; as plain data in dispatch: `viewer.open/receive/tick` carry the state as JSON). Drivers: `connectViewer` (JS, Dart). KICK.md §6.5.

### 2.10 Per-language surface
| Language | Package | Mechanism | Extra driver / helpers |
|---|---|---|---|
| Rust | `kicksdk` | crate | none (host owns I/O) |
| JS/TS | `kicksdk-js` | Wasm | `init`, `connectChat`, `connectViewer`, `discoverViewerClientToken`, `fetchAllFollowed`, `newPkce`, `newState`, `REQUIRED_ORIGIN`, `.d.ts` |
| Python | `kicksdk-py` (`import kicksdk`) | PyO3 over `dispatch` | modules mirror Rust (`oauth`, `public_api`, `chat`, `moderation`, `rewards`, `ads`, `drops`, `channels`, `website`, `realtime`, `viewer`, `events`, `content`, `webhooks`), `aio.connect_chat` (httpx + websockets; queue/overflow/`max_refusals`) |
| Dart/Flutter | `kicksdk` | `dart:ffi` over C ABI + build hook; `web.dart` Wasm backend | `connectChat`, `connectViewer`, `discoverViewerClientToken`, `KickException` |
| Elixir | `kicksdk` | NIF (rustler_precompiled) | modules mirror Rust, `Realtime` session process |
| C | `kicksdk-ffi` | 6 functions + header | JSON in/out |

Naming rule across languages: Rust `snake_case` modules and functions map to
the same names in Python/Elixir, `camelCase` in JS/Dart; data keys stay
snake_case as the platform writes them.

## 3. What to adapt for Twitch

| Kick | Twitch equivalent | Notes |
|---|---|---|
| `public_api` (api.kick.com) | **Helix** (`api.twitch.tv/helix`) | Needs `Client-Id` matching the token's client ID. [Create EventSub subscriptions](https://dev.twitch.tv/docs/api/reference/eventsub) with a user access token for WebSocket (and required scopes when applicable), or an app access token for webhooks (after prior user authorization when required) |
| `oauth` (PKCE, auth code) | `id.twitch.tv/oauth2`: auth code, **implicit, device code, client credentials**, validate endpoint | Twitch has no PKCE requirement; add device-code flow; `Scope` list is larger and dotted (`channel:read:subscriptions`) |
| `AppToken` | App access token (client credentials) | same shape |
| `webhooks` (RSA, 5 min) | **EventSub webhook** (`notification`, `webhook_callback_verification`, `revocation`) | Core stays sans-I/O. Host verifies HMAC-SHA256 over the message ID header value + timestamp header value + exact raw body and verifies 10-minute freshness before processing or responding; after verification, return the challenge as the plain-text response body. Atomically [deduplicate verified notifications](https://dev.twitch.tv/docs/eventsub/#handling-duplicate-events) by message ID before side effects, with state shared across receivers for the same subscriptions; delivery is not exactly once |
| `realtime` Centrifugo (unofficial) | **EventSub WebSocket** (`session_welcome`, `session_keepalive`, `session_reconnect`, `revocation`) and **IRC chat** (`wss://irc-ws.chat.twitch.tv`, anonymous `justinfan`) | On a fresh socket's `session_welcome`, including after an unplanned disconnect, create subscriptions over HTTP with its session ID and honor `keepalive_timeout_seconds`. For a directed [`session_reconnect`](https://dev.twitch.tv/docs/eventsub/handling-websocket-events/#reconnect-message), immediately open the exact `reconnect_url`, keep the old socket active until the new socket's welcome, then close the old socket; subscriptions transfer, so do not create them again |
| `events::KickEvent` | `TwitchEvent` from EventSub notifications + IRC `PRIVMSG`, `USERNOTICE`, `CLEARCHAT`, `CLEARMSG`, `ROOMSTATE`, `NOTICE` | IRC needs a tag parser (new, small) |
| `content` emote tokens | IRC `emotes` tag ranges / EventSub `fragments` | different input, same `Part` output |
| `website` (unofficial) | mostly **not needed**; Kick video list/detail map to [`GET /helix/videos?user_id=…` and `GET /helix/videos?id=…`](https://dev.twitch.tv/docs/api/reference/videos); GQL (`gql.twitch.tv`) is the unofficial analogue, avoid for v1 | Biggest scope reduction: Helix covers most SDK operations |
| `chat::send_request` (user/bot) | `POST /chat/messages` | reply via `reply_parent_message_id` |
| `moderation` | `/moderation/bans`, `/moderation/chat`, `/moderation/blocked_terms` ... | |
| `rewards`/redemptions | [`/channel_points/custom_rewards` and `/channel_points/custom_rewards/redemptions`](https://dev.twitch.tv/docs/api/reference/channel-points) | Redemption `GET` requires `broadcaster_id`, `reward_id`, and either `id` or `status`; `PATCH` requires query `broadcaster_id`, `reward_id`, `id` plus body `status`. Kick can omit `reward_id` to list across rewards; Twitch has no equivalent single call. |
| `ads` | `/channels/ads`, `/channels/commercial`, `snooze` | |
| `drops` | `/entitlements/drops` | |
| `channels::update_request` | `PATCH /channels` | |
| livestreams | `/streams` | |
| `Page<T>` cursor | `pagination.cursor` | same |
| rate limit | `Ratelimit-*` headers | `Error::is_rate_limited` plus reset header parse |
| `Backoff`/close codes | EventSub WS close codes 4000-4007; IRC `RECONNECT` | new `retry_after_ms` table |
| Typed ids | string ids | `UserId` as string newtype |

Twitch operations without equivalents among this SDK's current Kick operations:
clips; polls/predictions create/end; raid start; shield mode; whispers;
EventSub conduits; chat-settings updates; badge catalog lookup; schedule; teams.
