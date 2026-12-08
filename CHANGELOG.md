# Changelog
## 0.4.0-beta.9
### Viewer presence
- New `viewer` module: how kick.com's player makes a viewer count (`wss://websockets.kick.com/viewer/v1/connect`, KICK.md §6.5, recorded 2026-12-08). `watch_request`/`parse_watch` (`/api/v2/channels/<slug>/info`: the livestream's ids and UUID), `token_request`/`parse_token`, `connect_url`, and a `Session` state machine (the watch event, a handshake every 15 s, a ping every 30 s, a close when a ping goes unanswered for 20 s).
- The client token (`X-CLIENT-TOKEN`) is not embedded: `page_request`, `bundle_urls` and `find_client_token` read it out of Kick's own scripts at run time, so a change on Kick's side needs no release. `bundle_urls` returns only `https` URLs on `kick.com` and its subdomains.
- `connectViewer` and `discoverViewerClientToken` in Dart (`io.dart`) and JS; the pure functions in every binding (Python `kicksdk.viewer`, Elixir `Kicksdk.Viewer`, JS/wasm, Dart `Viewer`). No Python or Elixir driver yet.
- `Endpoints` gains `viewer` (`https://websockets.kick.com/viewer/v1`). Left out of a serialized `Endpoints`, it takes the default.
- For one socket per stream a person is watching, open while it plays; there is no loop or fan-out.
## 0.4.0-beta.8
### Website API
- Switched past broadcasts (`channel_videos_request`, `fetchChannelVideos` across all bindings) to `web.kick.com/api/v1/channels/<id>/videos`, taking numeric `channel_id` (`int` in Dart).
- Documented `ChannelVideo::status` values: `public`, `sub_only` (web.kick.com) and `subscriber_only` (legacy, with `is_private: true`); a subscriber-only recording has an empty `source`. Pinned by a test; no new field.
### Dart & WebAssembly
- Added the Dart WebAssembly backend (`web.dart` with `init()`) backed by `kicksdk-wasm` dispatch sessions, and shared `KickException` across native and web.
## 0.4.0-beta.7
### Website API
- `ChannelVideo` gains `thumbnail_url` (the video's own preview, from `video_request` only: a signed S3 address valid 300 seconds; a list's `thumbnail` is the channel's live preview and is still not read), `video_id`, `created_at`, `updated_at`, `viewer_count`, `categories` (`StreamCategory`), `tags`, `is_mature`, `status`, `is_private`, `is_pruned`, `is_live`, `channel_id`, and from `video_request` `channel_user_id`, `channel_bio`, `channel_followers`, `channel_verified`.
- New `StreamCategory` {`id`, `category_id`, `name`, `slug`, `tags`, `is_mature`, `is_fallback`, `banner_url`, `icon`, `viewers`}.
- `WebsiteChannel` gains `is_banned`, `vod_enabled`, `subscription_enabled`, `is_affiliate`, `can_host`, `muted`, `is_mature`, `categories`, `recent_categories`, `chat_mode`, `following_min_duration`.
- `FollowedChannel` gains `category_slug`, `show_view_count`, `is_reserved`. `SearchChannel` gains `bio`, `is_banned`, `vod_enabled`, `subscription_enabled`, `is_affiliate`, `can_host`, `following`, `subscribed`. `ChatroomSettings` gains `show_quick_emotes`, `show_banners`, `gifts_enabled`, `gifts_week_enabled`, `gifts_month_enabled`. `Reward` (website) gains `should_redemptions_skip_request_queue`. `ChannelLink` gains `created_at`, `updated_at`. `RecommendedChannel` gains `category_slug`, `is_mature`, `language`, `caption_language_codes`, `started_at`, `tags`, `stream_id` (the ones a sidebar/featured card carries; `None`/empty from a similar-channels answer).
- Deliberately still not passed on: `SessionUser`'s email, birthdate, phone and linked-account ids (private), the channel's signed `playback_url` outside `WebsiteChannel`, and fields whose shape no recording shows (`role`, `follower_badges`, `offline_banner_image`, `club`).
## 0.4.0-beta.6
### Website API
- `website::channel_videos_request` / `website::parse_channel_videos` (`GET /api/v2/channels/<slug>/videos`, no session) and `website::video_request` / `website::parse_video` (`GET /api/v1/video/<uuid>`, no session): `ChannelVideo` {`uuid`, `livestream_id`, `title`, `source`, `started_at`, `duration_ms`, `views`, `category`, `language`, `channel_slug`, `channel_name`, `profile_picture`}; `thumbnail` is not read (the channel's preview in a list, a 300-second signed URL alone). `fetchChannelVideos` and `fetchVideo` helpers in Dart (io). Recorded 2026-11-30.
- Website: Daily Rewards — `challenges_request`/`claim_challenge_request` and their parsers; Dart `fetchChallenges`, `claimChallenge`. Unrecorded endpoints.
- Website: the viewer's global level and daily-reward streak (`level_request`/`parse_level`, `streak_request`/`parse_streak`; Dart `fetchLevel`/`fetchStreak`).
- `website::rewards_request` and `website::parse_rewards` (`GET /api/v2/channels/<slug>/rewards`, no session: `Reward` {`id`, `title`, `description`, `cost`, `background_color`, `is_enabled`, `is_paused`, `is_user_input_required`, `prompt`}), `website::points_request` and `website::parse_points` (`GET /api/v2/channels/<slug>/points`, session required: viewer balance) and `website::redeem_request` (`POST /api/v2/channels/<slug>/rewards/<id>/redeem`, session required, with `transaction_id` and optional `message`, answer read with `parse_action`). `fetchRewards`, `fetchPoints`, `redeemReward` in Dart (io). Bound in every language. Rewards recorded 2026-11-30; points and redeem read from Kick's web bundle.
### Realtime
- `KickEvent::PointsUpdated` and `realtime::points_channel` (`private-channelpoints-<user id>` feed): realtime channel points balance update event.

## 0.4.0-beta.5
### Dart
- The macOS (Apple) prebuilt `libkicksdk_ffi.dylib` is now linked with `-headerpad_max_install_names`. Dart's native-assets bundling rewrites a library's install name to its final path, and without that header room `install_name_tool` failed ("larger updated load commands do not fit"), so `dart run` and `dart test` aborted at the build hook on macOS for any package depending on kicksdk. The release build now checks that a 200-character install name fits. Takes effect with this release's binaries (their checksums ship in `hook/checksums.json`).
## 0.4.0-beta.4
### Website API
- `WebsiteChannel` gains `language` (`Arabic`), `language_code` (`ar`) and `category_tags` (the live stream's first category's tags), all only while live. `verified` was already there. The stream's own `tags` are not read: they were empty in every recording, so their shape is unknown. Recorded 2026-09-24, re-checked 2026-11-29.
- `WebsiteChannel` gains `instagram`, `twitter`, `youtube`, `discord`, `tiktok` and `facebook` (the owner's socials as typed; Kick's `""` for an unset one reads as none). Recorded 2026-11-29.
- `website::channel_links_request` and `website::parse_channel_links` (`GET /api/v2/channels/<slug>/links`, no session): `ChannelLink` {`id`, `title`, `description`, `link`, `image_url`, `order`}, empty strings as none, sorted by `order`. `fetchChannelLinks` helper in Dart (io). Recorded 2026-11-29.
- `website::sidebar_request` / `parse_sidebar` and `similar_request` / `parse_similar` (`web.kick.com/api/v1/recommendations/livestreams/sidebar` and `.../channels/similar`, session required): `RecommendedChannel` {`channel_id`, `slug`, `username`, `profile_picture`, `live`, `viewers` (none when the streamer hides it), `title`, `category`, `thumbnail`}. Bound in every language. Recorded 2026-11-29.
- `website::featured_request` / `parse_featured` (`web.kick.com/api/v1/livestreams/featured`, no session): the same `RecommendedChannel` cards, what kick.com shows a signed-out visitor.
- `fetchRecommended` helper in Dart (io): the sidebar with a session, the featured list without.
## 0.4.0-beta.3
### Website API
- `website::user_request` and `website::parse_user` (`GET /api/v1/user`, with the viewer's session): `SessionUser` {`id`, `username`, `channel_slug`, `channel_id`, `profile_picture`}. Kick's answer also carries the email, birthdate and linked-account ids; none are passed on. Recorded 2026-11-29.
- `fetchSessionUser` helper in Dart (io).
- `website::emotes_request` and `website::parse_emotes` (`GET /emotes/<slug>`, no session): `EmoteSet` {`id`, `name`, `emotes`: [`Emote` {`id`, `name`, `channel_id`, `subscribers_only`}]}; the channel's own set first, then Kick's `Global` and `Emojis`. `fetchEmotes` helper in Dart (io). Recorded 2026-11-29.
- `WebsiteChannel` gains `bio`, `thumbnail_url`, `category` (the live stream's first) and `started_at` (Kick's `start_time`, UTC), the last three only while live.
- `website::parse_action` (and so a failed send) now carries Kick's own reason as the error excerpt: top-level `message` (401/403/422, plus the first field complaint under `errors`) or `status.message`, instead of the first 200 characters of the body. Recorded refusals: 422 empty content, 403 signed out.
- `website::thumbnail_url(channel_id, height)` (Dart `Website.thumbnailUrl`, Python `thumbnail_url`, Elixir, JS `thumbnailUrl`): the live preview JPEG at `web.kick.com/api/v1/channels/<id>/thumbnail.jpeg?height=N`, a plain GET. The `thumbnail_url` the channel answer carries (`stream.kick.com/thumbnails/...`) answers 403 to a plain client; use this instead.
- `hls::parse_master` and `hls::rewrite_prefetch` (pure text, no I/O): the ladder of a live channel's `playback_url` master playlist (`HlsVariant` {`url`, `id`, `bandwidth`, `height`, `fps`, `codec`}, highest bandwidth first), and a variant playlist with AWS IVS's `#EXT-X-PREFETCH` segments turned into ordinary ones so a player starts at the live edge. In Dart `Website.parseHlsMaster` / `rewriteHlsPrefetch` and the `fetchLiveVariants`, `fetchChannel` and `sendChatMessage` helpers (io); the same two functions in Python, Elixir and JS (`parseHlsMaster`, `rewriteHlsPrefetch`). Recorded 2026-11-29 (`fixtures/hls/`).
- A plain chat message (`website::send_request` without `reply_to`) is **verified**: 200, the message under `data`, echoing `message_ref` under `data.metadata`.


## 0.4.0-beta.2

### Website API
- `website::followed_request` and `website::parse_followed` (`GET /api/v2/channels/followed`).
- `website::search_request` and `website::parse_search` (`GET /api/search?searched_word=…`, no session); the signed `playback_url` is dropped.
- `website::chatroom_settings_request` and `website::parse_chatroom_settings` (`GET /api/v2/channels/<slug>/chatroom`, no session): slow mode, subscribers-, followers- and emotes-only, minimum account age.
- `website::current_viewers_request` and `website::parse_current_viewers` (`GET kick.com/current-viewers?ids[]=…`, no session): viewers of up to 10 live streams by livestream id in one call.
- `website::follow_request` and `website::unfollow_request` (`POST`/`DELETE /api/v2/channels/<slug>/follow`, with the viewer's session; answer read with `parse_action`). **Unverified**: from a community list, never recorded.
- `website::session_request` (generic validated builder for kick.com website endpoints) and `website::parse_json`.
- `website::send_request` without a reply target is documented and tested as a plain message (`type: "message"`, no `metadata`); still unverified against Kick.
- `fetchAllFollowed` / `fetch_all_followed` helper in JS, Python (aio), and Dart (io) for paginating all followed channels.

### Content
- `content::parse_rich` (`parseContentRich`, `parse_rich`, `parseRich`, `parse_content_rich`): `parse` plus `mention` and `link` parts; `parse` is unchanged.

## 0.3.0

Kick's public API, brought up to date with its docs and spec (2026-11-15).
Live recordings now cover app reads, OAuth code exchange/refresh/revocation,
user reads, chat send/reply/delete, moderation and reward CRUD (2026-11-15).
Successful responses parsed with the SDK. Bot send returned 404; channel
editing was safely skipped. Ad breaks, enrollment, drops, redemption
accept/reject and new webhook events remain documentation-based
(`fixtures/docs/`).

### Recording
- `tools/record-api.mjs` records app reads, PKCE login, user reads, reversible
  actions and revocation. Raw exchanges stay in a private directory outside
  the repo; fixtures are anonymized. Actions require `--yes` and run cleanup.
- Recorded that granted OAuth scopes can be a subset of requested scopes,
  and introspection after revocation returns 401.

### Public API
- **Breaking:** `Endpoints.api` is `https://api.kick.com`, with no
  version; each path carries its own (`/public/v1/…`, `/public/v2/…`).
  Drop `/public/v1` from an `api` override.
- **Breaking:** Kick deprecated `GET /public/v1/livestreams`.
  `livestreams_request(s)` now use `GET /public/v1/users/livestreams`,
  100 ids per request (`LIVESTREAMS_BATCH`). `top_livestreams_request` and
  `Sort` are removed; `livestreams_page_request` and
  `parse_livestreams_page` (`GET /public/v2/livestreams`: categories and
  language codes as lists, cursor pages, no sort) replace them in every
  binding.
- `Livestream` reads both the v1 and v2 shapes and gains `id` (the
  livestream's own id, new in v2), `username` and `tags`; `channel_id`
  comes from v1 answers only. `Category` gains `tags`. New `Page<T>`.
- New reads: users (`/users`), categories v2, livestream stats, the Kicks
  leaderboard; `parse_done` for answers that carry nothing.
- New user-token actions, the official versions of what `website` does
  with a browser session: `public_api::chat` (send as user or bot, reply,
  delete), `moderation` (ban, timeout, unban), `channels` (edit title,
  category, tags), `rewards` (channel point rewards and redemptions:
  list, create, update, delete, accept, reject), `ads` (ad breaks,
  status, enroll), and `drops` (claims, with the organization's app
  token). `http::Method::Patch`.

### Bindings
- Every binding exposes all of the above (`api_table.py`: 90 functions,
  none missing): JavaScript prefixes the new modules' functions with the
  module (`oauthAuthorizeUrl`, `chatSendRequest`, `rewardsParseRedemptions`;
  the new reads stay plain: `usersRequest`); Python has `kicksdk.oauth`,
  `chat`, `moderation`, `channels`, `rewards`, `ads`, `drops`; Dart the
  classes `OAuth`, `Chat`, `Moderation`, `Channels`, `Rewards`, `Ads`,
  `Drops`; Elixir `Kicksdk.OAuth`, `Kicksdk.Chat` and so on. Each has
  `newPkce`/`newState` (`new_pkce`/`new_state`) drawing from the platform's
  CSPRNG (`crypto.getRandomValues`, `secrets`, `Random.secure`,
  `:crypto.strong_rand_bytes`).
- A status error now carries the start of Kick's answer, which often says
  why (`CHANNEL_IS_NOT_LIVE`): in the message through `dispatch` (C, Dart,
  Python), and in JavaScript as `excerpt` and in the message. The Elixir
  NIF already passed it on.
- `Request`'s `Debug` hides a `token` in the URL's query, as
  `oauth::revoke_request` sends it. Python's `Request` `repr` now hides
  what the core's `Debug` hides (it showed every token and secret), and
  Dart's `KickRequest.toString()` the query's `token`. The fields keep the
  real values, for sending.
- Dart: a source build rebuilds when a file under `crates/` changes, not
  only when files are added or removed.

### OAuth
- User tokens, in the new `oauth` module (default feature `oauth`): PKCE
  S256 from caller-supplied random bytes or a verifier, the
  `id.kick.com/oauth/authorize` URL, `Scope` (Kick's 13 scopes, and
  `Other`), code exchange and refresh (`UserToken`), revoke, and
  introspection on `/oauth/token/introspect` (the `/public/v1` one is
  deprecated). The core draws no random numbers: each binding adds a
  helper that takes them from the platform's CSPRNG.
- The app token (`public_api::token_request`) is unchanged.

### Webhooks
- `chat.message.sent`, `moderation.banned` and
  `channel.reward.redemption.updated` are typed
  (`WebhookEvent::ChatMessage`, `Banned`, `RewardRedemption`) rather
  than `Other` (**breaking** for JSON users: `type` is now
  `chat_message`, `banned` or `reward_redemption`, with typed fields). A
  body sent as one of them without its own field (`message_id`,
  `banned_user`, `reward`) is refused as a shape error.

### Realtime
- A subscribe Kick refuses for now (109, an error marked `temporary` such
  as 111 "too many requests", a transport error: the classification a
  refused connect already had) now closes the connection (not terminal),
  so the host reconnects after its backoff and subscribes again; before,
  the connection stayed up, pinged, without that feed for good. Other
  refusals (103) keep the feed out and the rest up, as before.
  `Action::SubscribeFailed` (`subscribe_failed`) gains `temporary: bool`
  (**breaking** for Rust code that builds or matches it exhaustively).
- Kick asking to subscribe again (unsub 2500-2999) is honoured once per
  feed: asked again with no event on that feed in between, the session
  closes the connection (not terminal) instead of subscribing again, so
  a server that keeps asking cannot hold it in a tight loop.

### Dispatch, and the C ABI and Python sessions
- A session call that panicked leaves the `SessionHandle` refusing every
  call but `closed` (kind `panic`) until `closed` resets it, as the
  Elixir NIF's session already did: the C ABI (Dart) and Python no longer
  go on with a half-changed session.
- `SessionHandle::call` refuses arguments that are not an object (or
  null), as `call` does.
- `webhooks.verify` with a `now` that is not a non-negative integer (a
  float from Python's `time.time()`, a negative or a string) says so,
  rather than calling `now` missing.

### JavaScript (kicksdk-js)
- `connectChat`: after `close()`, an error a callback throws goes to
  `console.error`, never to `onError`.
- `connectChat` survives a panic in the WebAssembly: the session left
  unusable is replaced, the connection ends and the reconnect starts on
  the new one; `close()` no longer throws freeing it.
- `endpoints` with an unknown key is refused whatever its value
  (`undefined` and `null` included), as in the other bindings.
- `verifyWebhook` skips headers that are not Kick's and whose value is
  not a string (Node's array-valued `set-cookie`) instead of throwing.
- README: a result holding an integer above `Number.MAX_SAFE_INTEGER`
  throws rather than come back rounded, as an argument does.

### Python (kicksdk-py)
- A panic in the core is a `KickError` of kind `panic`, no longer PyO3's
  `PanicException` (a `BaseException`); `ChatFeed` also stops with any
  `BaseException` in `ChatFeed.error` (not `KeyboardInterrupt`,
  `SystemExit` or cancellation) rather than ending as if cleanly.
- `connect_chat(..., channels=[])` subscribes to no feed (it was the
  default feeds), and `channel_id=0` is a channel id, as in the other
  bindings.

### Dart (kicksdk)
- `connectChat`: a session call that fails (a panic) ends that connection
  and the reconnect starts on a new session.

### Docs
- Webhooks: the reason the signed `<id>.<timestamp>.<body>` text splits
  one way only is restated (the timestamp may hold a `.`, in fractional
  seconds); `WebhookError::MalformedSignature` is bad base64 only, a
  wrong-length signature is `Mismatch`.

### Build
- The `kicksdk` and `kicksdk-ffi` crates ship the MIT and Apache-2.0
  licence texts.
- A release publishes nothing unless every build and upload of the run
  succeeded, and its tag must be on main.
- A file already on the GitHub release that differs from the run's build
  fails the release; the hex and pub checksums are held to the run's own
  builds (`scripts/check-built.sh`).
- The PyPI sdist is installed from source and tested before release.
- CI checks RustSec advisories (weekly too), runs with `--all-features`,
  and builds `kicksdk-ffi` at the MSRV. Dependabot opens weekly grouped
  updates.
- `tools/record-realtime.mjs` anonymizes everything it is not told to
  keep: HTTP bodies, subscribe and connect history, join and leave info,
  publication info and tags, lines that are not JSON, close reasons,
  camelCase and plural ids, URLs of any scheme.

## 0.2.0

Fixes from two security and robustness audits of the core, the bindings and
the release. **Breaking** (0.x): Rust signatures, some `dispatch` arguments
and `Action` shapes, and several binding APIs change; see each section, and
"For binding authors". The chat drivers never stop on their own any more:
after a terminal close they reconnect as a new client after a long wait.
0.1.1's x86_64 Linux NIF and x86_64/aarch64 Linux C libraries needed glibc
2.34; this release's need 2.17 (2.18 for the aarch64 C library).

### Webhooks

- **Breaking**: `webhooks::verify` checks freshness and takes a parsed key
  and raw bytes:
  `verify(key: &PublicKey, headers: &Headers, body: impl AsRef<[u8]>, freshness: Freshness) -> Result<(), WebhookError>`.
  - `PublicKey::from_pem(pem: &str) -> Result<PublicKey, WebhookError>`
    (also `FromStr`): read Kick's key once, not per delivery.
  - `Freshness::at(now_unix_secs: u64)` (tolerance `DEFAULT_TOLERANCE_SECS`
    = 300), `Freshness::Within { now, tolerance_secs }`, or
    `Freshness::Skip` to re-check stored deliveries on purpose.
  - New `verify_pem(pem: &str, headers, body, freshness)`: the old
    PEM-per-call form, with freshness.
  - New errors: `WebhookError::Stale { offset_secs: i64 }` (timestamp minus
    now), `WebhookError::MalformedHeader(&'static str)`.
- **Breaking**: `Headers::from_pairs` (and `verify`, for hand-built headers)
  require the message id to be a ULID and the timestamp RFC 3339, so no
  header can move the `id.timestamp.body` boundary of the signed text.
- **Breaking**: `webhooks::parse(event_type: &str, body: impl AsRef<[u8]>) -> Result<WebhookEvent, kicksdk::Error>`
  (was `serde_json::Error`). It refuses (`Error::Shape`) a body that lacks
  the claimed type's own field (`is_live`, `metadata` with a
  title/language/category, `follower`, `subscriber`, `giftees`, `gift`):
  the type header is unsigned, so a signed follow can no longer be passed
  off as, say, a Kicks gift. No known type's body has another's own field,
  so every re-typing between known types is refused (tested pairwise and
  against the recordings). Other fields, including ones Kick adds later,
  are ignored. Unknown types still come out as `Other`, unchecked; `.new`
  and `.renewal` subscriptions share one shape.
- Docs (`webhooks` module, KICK.md §4.3): a valid signature means "Kick
  sent this to some app"; deduplicate on the message id and check freshness.
  A Kick retry (none seen yet) would likely carry the original timestamp
  and come back `Stale`; a receiver that prefers late retries to losing
  them can widen the tolerance and must remember message ids as long.
- `rsa` stays (verify only); RUSTSEC-2023-0071 does not apply and is
  recorded in `deny.toml` and `.cargo/audit.toml`.

### Requests

- **Breaking**: builders that put user input in a URL path refuse an empty
  segment, `.` and `..` (`Error::Invalid`), and builders that send a token
  refuse one with a control character (CR/LF header injection). Now
  returning `Result<Request, Error>`: `website::channel_request`,
  `channel_user_request`, `me_request`, `ban_request`, `unban_request`,
  `delete_message_request`, `unpin_request`;
  `public_api::subscriptions_request`. Now `Result<Vec<Request>, Error>`:
  `public_api::livestreams_requests` (no longer drops a failing batch
  silently) and `public_api::unsubscribe_requests`.
- **Breaking**: `content::emote_url(id) -> Result<String, Error>`: digits
  only.
- **Breaking**: `#[non_exhaustive]` on `Endpoints` (build with
  `Endpoints::default().with_api(..)`, `.with_id`, `.with_website`,
  `.with_realtime`, or assign fields), `Request` (`Request::new(method,
  url)` is now public), `Method`, `public_api::Sort`, `content::Part`,
  `realtime::SessionOptions` (use `SessionOptions::new`, then set fields).
- `Request`'s `Debug` hides the `authorization` header and a form's
  `client_secret`; `WebsiteChannel`'s `Debug` hides `playback_url`;
  `public_api::AppToken`'s `Debug` hides `access_token`. `Serialize`
  output is unchanged.
- **Breaking** (Rust only; JSON unchanged, the ids are transparent): typed
  ids where outputs had a bare `u64`: `ChatMessage::chatroom_id`
  (`ChatroomId`), `Sender::id`, `ReplyTo::sender_id`, `UserRef::id`,
  `website::ChannelUser::id`, `webhooks::Person::user_id` (`UserId`),
  `Hosted::channel_id`, `public_api::Livestream::channel_id` (`ChannelId`),
  and `website::ReplyTarget::sender_id` (`UserId`) on the way in.
- Ids above `i64::MAX` are read exactly instead of being clamped to
  `i64::MAX`; fractional or inexact float ids are `None`, never truncated.
- `content::parse` is linear on any input (it was quadratic on
  `[emote:1:` repeated without `]`). An emote name ends at the first `[`
  or `]`.

### Realtime

- **Breaking**: `Action::Close { code: i64, reason: String, terminal: bool, retry_after_ms: u64 }`
  (was `{ reason }`; the variant is `#[non_exhaustive]`). Serialized, in
  this key order:
  `{"action":"close","code":3501,"reason":"Kick disconnected: 3501 banned","terminal":true,"retry_after_ms":300000}`.
  `code` is Kick's disconnect code, Kick's error code for a refused
  connect/refresh, or 0 when the session gave up (silence). `terminal` is
  true for a disconnect code in 3500-3999 or 4500-4999, a disconnect
  outside 3000-4999 whose push says `"reconnect": false`, and a refused
  connect or refresh other than 109, `temporary` or a transport error
  (< 100); `retry_after_ms` is then `realtime::TERMINAL_RETRY_MS`
  (300 000), else 0.
- **Product decision: a terminal close is never the end.** A refused guest
  token, a connection limit or a ban on an IP usually passes for a chat
  reader, so drivers no longer stop on one: they wait at least
  `retry_after_ms` (5 minutes, escalating, see `Backoff`) and reconnect
  with a **new client id** (so a new guest token). They stop only when the
  host closes them. KICK.md §6.1 has the table every driver follows.
- New `realtime::retry_after_ms(code: u16) -> u64` and
  `realtime::TERMINAL_RETRY_MS: u64 = 300_000`: for the close code a
  host's socket reports, 300 000 for 3500-3999 and 4500-4999 (terminal),
  0 otherwise. (An earlier unreleased `should_reconnect(code) -> bool` is
  gone.)
- New `Backoff::next_delay_for(&mut self, retry_after_ms: u64, random: f64) -> u64`:
  with 0, exactly `next_delay_jittered(random)`; with more, a terminal
  stage: `wait = min(retry_after_ms * 2^min(n, 3), retry_after_ms * 6)`
  where `n` is the number of terminal closes since the last `reset()`,
  returned as `wait + floor(floor(wait / 4) * r)` (`r` = `random` clamped
  to [0, 1], NaN as 0; saturating). With 300 000 and `r` = 0: 300 000,
  600 000, 1 200 000, 1 800 000, 1 800 000 … The ordinary stage is left as
  it was. `reset()` now also clears the terminal count; call it when the
  chat feed subscribes. `Backoff`'s serde form gains `terminal_closes`
  (`#[serde(default)]`, so older state still reads).
- Unsubscribe pushes with codes 2500-2999 are resubscribed by the session:
  it emits `Unsubscribed` then a `Send` with the subscribe; `Subscribed` or
  `SubscribeFailed` follows.
- A connect reply without `ping` means the server does not ping: no silence
  timeout then (`deadline()` can be `None` while connected). Kick's ping is
  bounded to 1-600 s and ttl to 1 s - 1 day; time sums saturate.
- `closed()` also reports feeds whose subscribe had no answer yet, and
  `open()` on a session that was not `closed()` returns those
  `Unsubscribed` actions before the connect `Send`.
- A feed listed twice in `SessionOptions::channels` is subscribed once.
- `Action::Event`'s `data` never contains a `playback_url` (removed at any
  depth, e.g. from `ChatMoveToSupportedChannelEvent`). Only data that had
  one is re-encoded; any other `data` string (a chat message that merely
  mentions `playback_url`, say) is handed on byte for byte as Kick sent it.
  `Action`'s `Debug` hides the token in connect/refresh frames.
- `Backoff::new` clamps a first wait of 0 to 1 ms and a max below the first
  up to it. New `Backoff::next_delay_jittered(random: f64) -> u64`: the
  delay spread over [half, all] by a host-drawn number in [0, 1):
  `half + floor((delay - half) * r)`, at least 1, where `half = floor(delay / 2)`.

### Build

- `kicksdk` builds for `wasm32-unknown-unknown` with default features
  (getrandom's `js` backend, for rsa's dependencies, on that target only).
- Every feature combination builds and tests; `dispatch::FUNCTIONS` lists
  `webhooks.*` only with the `webhooks` feature.
- serde_json's `preserve_order` is no longer forced on every user through
  the workspace: the `dispatch` feature and the WebAssembly crate enable
  it, so binding output keeps its key order.

### JavaScript (kicksdk-js)

- New: `retryAfterMs(code)` (replaces the unreleased `shouldReconnect`),
  `Backoff.nextDelayJittered(random)`, `Backoff.nextDelayFor(retryAfterMs,
  random)`,
  `new WebhookPublicKey(pem).verify(...)`. **Breaking**: `verifyWebhook(pem,
  headers, body, {now, toleranceSecs} | {skipFreshness: true})` checks
  freshness (default: this machine's clock, 5 minutes; `now` in seconds);
  bodies may be a string, `Uint8Array` or `ArrayBuffer`; `parseWebhook`
  takes bytes too.
- **Breaking**: every numeric argument (ids, `now`, Backoff bounds,
  `minutes`, `limit`, event versions, parser statuses 0-65535, `random`,
  `retryAfterMs`) must be a JS number, whole and non-negative where it is a
  count (`TypeError` for a string, boolean or BigInt, `RangeError` out of
  range); `parseContent`'s `combine` must be a boolean; an unknown
  endpoint key or `sort`, or a malformed `replyTo`, throws instead of being
  replaced or dropped.
- `connectChat`:
  - reconnects as soon as the session gives up on a quiet socket, without
    waiting for the old socket to close (in Node it never did);
  - never stops on its own: after a terminal close (a session `close`
    action with `terminal`, or a socket close code `retryAfterMs` gives a
    wait for) it reconnects as a new guest client after
    `Backoff.nextDelayFor`'s long wait (KICK.md §6.1). **Breaking**:
    `onDrop(reason, {code, terminal, waitMs})`, `waitMs` being the wait
    actually scheduled;
  - new options: `onError(error)` (default `console.error`) for exceptions
    thrown by your callbacks, which no longer break the driver;
    `timeoutMs` (default 10 s, at most 2^31-1 ms) for each request and the
    handshake; `WebSocket` for runtimes without a global one (Node 20, or
    the `ws` package); without any, `connectChat` throws a `TypeError`;
  - function options are checked up front (`TypeError`); a `now` reading
    that is not a usable number is reported to `onError` once and
    `performance.now()` carries on from the last good one;
  - a feed listed twice is subscribed and reported once; with
    `channels: []` the backoff resets when Kick accepts the connection;
  - every optional option may be given as `undefined`;
  - `onDrop` also fires when the socket closes or the handshake is refused,
    and nothing fires after `close()`, which may be called twice or from
    inside a callback;
  - reconnect waits are jittered; the session clock is `performance.now()`.
- `init()` retries after a failed load instead of returning the same
  rejection forever; it resolves to `undefined`.
- Types: `endpoints` optional everywhere, user ids `readonly number[]`,
  `ChatState`, `ChatDrop`, `ChatSocket` exported; checked by a strict
  TypeScript consumer in the tests.
- The npm package includes `LICENSE-MIT` and `LICENSE-APACHE`.

### Python (kicksdk-py)

- New: `kicksdk.realtime.retry_after_ms(code)` (replaces the unreleased
  `should_reconnect`) and `realtime.TERMINAL_RETRY_MS`; `Backoff` wraps the
  core's, with `next_delay()`, `next_delay_jittered(random)` and
  `next_delay_for(retry_after_ms, random)` (ms); `initial` and `maximum`
  stay settable. `Backoff(0)` now waits 1 ms. `NativeError.__module__` is
  `kicksdk._native`, and the extension's stub matches it (stubtest).
- **Breaking**: `webhooks.verify(pem, headers, body, *, now=None,
  tolerance_secs=None, skip_freshness=False)` checks freshness by default
  (`now` defaults to `time.time()`; it must be an int or float, finite and
  not negative, and is floored); `bytes` bodies are verified as bytes.
  `webhooks.parse` takes bytes too.
- **Breaking**: `kicksdk.aio`:
  - `import kicksdk.aio` without the `[aio]` extra raises an `ImportError`
    that says to install it (it used to hang the iterator);
  - the feed never stops on its own: after a terminal close it reconnects
    as a new client after `Backoff.next_delay_for`'s long wait (KICK.md
    §6.1), whether the close code arrives on a receive or on a send; from
    `max_refusals` refusals in a row (default 5, e.g. a 403 handshake; any
    other outcome resets the count) each refusal waits as long as a
    terminal close. `chat.last_drop` (a `ChatDrop`: reason, code,
    terminal, retry_after_ms, wait, status, error) and `chat.retrying`
    show what it is doing; `backoff=` takes your own `Backoff`;
  - the iterator raises only unexpected errors (bugs, bad arguments), and
    ends when the `async with` block exits; `chat.error`, `chat.done`.
    Leaving the block no longer hangs on Python 3.9-3.11 with frames
    queued (it could forever, since 0.1.1);
  - a failed token refresh keeps the connection, and the refresh no longer
    blocks ping replies, and its errors are always handled; a normal exit
    closes with 1000, not 1011;
  - `max_queue` and `overflow` (`"drop_oldest"`, counted in `chat.dropped`,
    or `"backpressure"`) replace the silent drop at 10,000 events;
  - `http=` takes your own `httpx.AsyncClient`; reconnect waits are
    jittered.
- Wheels and the sdist include `LICENSE-MIT` and `LICENSE-APACHE`.

### Dart (kicksdk) and the C ABI (kicksdk-ffi)

- C: `#define KICKSDK_ABI_VERSION 1u` in `kicksdk.h`; the header documents
  that `kicksdk_session_new` may return NULL and one call at a time per
  session. A panic inside a call no longer prints to stderr, and its
  envelope carries the panic message.
- New: `Realtime.retryAfterMs(code)` (replaces the unreleased
  `shouldReconnect`), `Backoff.nextDelayJittered`, `Backoff.nextDelayFor`
  (a `Duration`; the core's formula, ported).
  **Breaking**: `Webhooks.verify(pem, headers, Object body, {DateTime? now,
  Duration? tolerance, bool skipFreshness = false})` checks freshness
  (default: the machine clock); a `List<int>` body is verified as bytes.
- `connectChat`: new `timeout` (default 10 s, each request and the
  handshake), `onError`, `backoff`, `onDropInfo` (a `ChatDrop`: reason,
  code, terminal, retryIn) and `ChatConnection.done`, which completes only
  after `close()`: the connection never stops on its own, and after a
  terminal close it reconnects as a new client after
  `Backoff.nextDelayFor`'s long wait (KICK.md §6.1). `onDrop(String)` is
  unchanged. A socket the session gives up on is let go at once (no 5 s
  wait on a half-open one), and every lost socket is closed. Nothing,
  `onError` included, is called back after `close()`; exceptions in your
  callbacks no longer lose the rest of a batch; a failed token refresh is
  retried on the same socket; reconnect waits are jittered.
- Build hook: the download has a connect and an overall timeout; any
  network or TLS failure, or a `binary_base_url` that is not http(s), falls
  back to a source build, while a checksum mismatch still fails the build.
  Targets without a precompiled library (Linux arm, riscv64 and musl,
  Windows ia32, Android ia32/riscv64) build from source instead of failing.
  New user defines `cargo_path`, `cargo_home`, `rustup_home` for toolchains
  outside the default location; Android source builds link for the app's
  minimum NDK API. A musl host is recognised by the mapped C library's
  file name, not by "musl" anywhere in its path.

### Elixir (kicksdk)

- **Breaking**: builders that can refuse their arguments return
  `{:ok, request} | {:error, reason}`: `Website.channel_request`,
  `channel_user_request` and the acting builders, `PublicApi`'s
  `livestreams_requests`, `subscriptions_request`, `unsubscribe_requests`,
  `top_livestreams_request`, and `Content.emote_url`. `Kicksdk.call`
  returns request headers as `{k, v}` tuples, like the wrappers.
- **Breaking**: `Webhooks.verify/4` takes `:now` (default
  `System.os_time(:second)`), `:tolerance_secs` and `:skip_freshness`, and
  verifies the raw bytes. A delivery that cannot be trusted (header, key,
  signature, timestamp) is `{:error, {:webhook, message}}`; a signed one
  whose body is not the claimed type's shape is `{:error, {:shape, what}}`
  (`{:json, _}` if not JSON), from `verify/4` and `Kicksdk.call/2` alike.
  New `Webhooks.public_key/1` reads Kick's key once.
- Non-UTF-8 input returns `{:error, _}` instead of raising (webhook bodies
  verify byte for byte).
- `Session` takes any integer `now`, `System.monotonic_time(:millisecond)`
  included; `deadline/1` answers on the caller's clock. A poisoned session
  raises a clear `RuntimeError`; `closed/1` recovers it. A call on a session
  that another process is calling at the same moment raises `RuntimeError`
  ("busy") instead of blocking a scheduler until the other call ends.
- New: `Realtime.retry_after_ms/1` (replaces the unreleased
  `should_reconnect?/1`), `Kicksdk.Realtime.Backoff` (with
  `next_delay_jittered/2` and `next_delay_for/3`, whose struct carries the
  terminal-close count in `terminal_closes`; `reset/1` clears it).
- **Breaking**: the session's `"close"` action has `"code"`, `"reason"`,
  `"terminal"` and `"retry_after_ms"` instead of `"reconnect"`; a terminal
  close means "wait longer and come back as a new client", never "stop".
- **Breaking**: endpoints with an unknown key (even with a `nil` value), a
  non-string value, or a struct (`%URI{}`) instead of a map raise
  `ArgumentError`; HTTP statuses outside 0..65535 are `{:error, {:invalid, _}}`.
  The `Kicksdk.endpoints` type says what is accepted: atom or string keys,
  `nil` values for Kick's own.
- NIFs whose work grows with the input run on a dirty scheduler above 4 KiB.
- `config :rustler_precompiled, :force_build, kicksdk: true` works; changing
  `KICKSDK_BUILD`, `KICKSDK_BASE_URL` or `TARGET_*` recompiles the module,
  also after a cross build (whose NIF does not load on the build machine;
  the check now lives in `Kicksdk.Native.Build`, which always loads). As a
  dependency, Mix does not look: `mix deps.compile kicksdk --force`. An
  unrecognised Unix system architecture or a `TARGET_*` target without a
  precompiled NIF falls back to a source build instead of failing; Windows
  (architecture `win32`) gets the precompiled NIF as before.
- `KICKSDK_BASE_URL` without a path (`http://localhost:8080`) works: a `/`
  is added (rustler_precompiled asked for `http://localhost:8080kicksdk_nif-…`).
- `examples/elixir/chat.exs` follows KICK.md §6.1: ticks, refreshes its
  token, reconnects after `Backoff.next_delay_for/3` of the close's
  `retry_after_ms` (or of the socket's close code), comes back as a new
  client (new client id, connection request and token) after a terminal
  close, resets the backoff when the chat feed subscribes, and stops only
  when told to (`Chat.stop/1`). Frames queued for a socket that dropped are not sent on the
  next one.
- Integers beyond 64 bits in Kick's JSON still arrive as floats (the core
  reads JSON without arbitrary precision); documented.

### Dispatch

- **Breaking**: `endpoints` must be an object whose keys are the
  `Endpoints` fields; an unknown key is a `call` error instead of being
  ignored (a misspelt key would have sent that request to kick.com). A
  `null` value keeps Kick's URL.
- **Breaking**: optional string and boolean arguments are checked like
  numbers: a non-string `sort`, `language`, `reply_to.content`, `body` or
  `body_base64`, or a non-boolean `combine` or `skip_freshness` (`"true"`,
  `1`), is a `call` error instead of being taken for "left out" (which
  silently sorted by viewers, dropped the language filter, or checked
  freshness the host meant to skip). Left out or `null` still means the
  default.

### Release

- The Linux libraries are built with `cross` and checked against a glibc
  floor (2.17, 2.18 for the arm64 C library, 2.27 for riscv64); 0.1.1's
  x86_64 NIF and x86_64/arm64 C libraries needed glibc 2.34.
- Release assets are never replaced once uploaded; NIF tarballs are
  reproducible; hex and pub checksum the release's own files, and pub
  requires all 12 libraries.
- Libraries are stripped, macOS ones get `@rpath` install names, and the
  Windows MSVC builds link the C runtime statically.
- The pub package carries the Rust crates' sources (`native/vendor/`, with
  their checksum lists), so a source build works offline; CI builds the
  pub and hex packages from their own archives, as users get them. The hex
  package ships LICENSE and CHANGELOG.
- Re-runs run from the tag; a dry run builds and checks everything on pull
  requests that touch the release, and weekly. See `docs/releasing.md`.

### For binding authors

- **Terminal closes reconnect** (Realtime above; KICK.md §6.1). What each
  driver does, exactly:
  - On a session `close` action
    `{"action":"close","code":i64,"reason":str,"terminal":bool,"retry_after_ms":u64}`:
    close the socket, call `session.closed()`, report it (`terminal` is
    worth a warning), then, unless the host closed the driver, wait
    `backoff.next_delay_for(retry_after_ms, random())` ms and reconnect. If
    `terminal`, generate a **new client id** before the connection request
    and the token request. Never stop because of `terminal`.
  - On the socket closing by itself with a close code (no `close` action
    first): `session.closed()`, then
    `wait = backoff.next_delay_for(retry_after_ms(code), random())`;
    `retry_after_ms(code) > 0` means terminal: new client id. The
    language-level function is `realtime.retry_after_ms {code}` (dispatch)
    -> integer ms; a code outside 0-65535 is a `call` error.
  - On a failure without a close code (handshake refused, network error,
    a token or connection request failing): `backoff.next_delay_for(0, random())`,
    i.e. `next_delay_jittered`.
  - On `{"action":"subscribed","channel":C}` where `C` is the chat feed
    (`chat_channels(...)[0]`): `backoff.reset()` (both stages).
  - Drivers' public surface: replace `reconnect` in drop/close callbacks
    with `terminal` and `retry_after_ms` (or the actual wait); remove
    "stopped" / `ChatClosed`-style terminal outcomes, or keep them only for
    a host-requested close. Tests that expect a stop on 3501/4501 must
    expect a reconnect after the long wait (inject the backoff or the
    clock: the wait is 300 000 ms or more).
  - `Backoff` in each binding gains `next_delay_for(retry_after_ms, random)`
    (JS `nextDelayFor`, Dart `nextDelayFor` returning a `Duration`, Elixir
    `next_delay_for/3` -> `{delay, backoff}`) and `reset` clearing the
    terminal count. Where `Backoff` wraps the core (wasm `Backoff`,
    Python's `NativeBackoff` in `bindings/python/src/lib.rs`), add the
    method there; Dart's `Backoff` is pure Dart and must implement the
    formula above exactly (test vectors: `next_delay_for(300000, 0.0)` x5
    -> 300000, 600000, 1200000, 1800000, 1800000; after `reset`, 300000;
    `next_delay_for(300000, 0.5)` first -> 337500;
    `next_delay_for(0, 0.0)` on a fresh default -> 500). The Elixir NIF
    keeps a `Backoff` as `{initial_ms, max_ms, next_ms}`: add the fourth
    integer, `terminal_closes` (the serde field name), to the tuple and to
    `Kicksdk.Realtime.Backoff`, or the count is lost between calls.
  - Every binding's driver and example follows this: JS `connectChat`,
    Python `kicksdk.aio`, Dart `connectChat`, `examples/rust` and
    `examples/elixir/chat.exs` (Elixir has no driver of its own).
- `dispatch`:
  - New function `realtime.retry_after_ms {code}` -> integer ms (0 or
    300000). The unreleased `realtime.should_reconnect` is removed; calling
    it is a `call` error ("no function").
  - `webhooks.verify {public_key_pem, headers, body | body_base64, now,
    tolerance_secs?}` or `{…, skip_freshness: true}` instead of `now`.
    `now` is Unix **seconds**. `body_base64` carries a body that is not
    UTF-8. Missing `now` is a `call` error.
  - `webhooks.parse {event_type, body | body_base64}`; a body that is not
    the type's shape fails with kind `shape` (was always `json`).
  - `webhooks.verify`: a delivery whose signature verifies but whose body
    is not the claimed type's shape now fails with kind `shape` (`json` if
    the body is not JSON), no longer `webhook`. `webhook` is kept for what
    makes a delivery untrustworthy (missing/malformed header, bad key,
    signature mismatch, stale timestamp). Bindings that map kinds (Elixir's
    `{:error, {:webhook, msg}}`, Python's and Dart's exceptions) should
    surface `shape` distinctly.
  - Numbers must be exact integers in their range (`1.0` is accepted;
    `1.5`, `-1`, `1e30`, 2^32+ for `limit`/`version`/`minutes` are `call`
    errors instead of being rounded or truncated).
  - Optional strings and booleans must be of their type or null/absent
    (see Dispatch): pass `None`/`null` for "default", never `""`-for-bool
    or a number-for-string.
  - Builders listed above under Requests can now fail with kind `invalid`;
    `content.emote_url` too.
  - Session actions: `close` is
    `{"action","code","reason","terminal","retry_after_ms"}`, in that key
    order; see Realtime.
- Every binding now exposes all of the above; see its section.


## 0.1.1

The first published release. 0.1.0 reached PyPI only (as `kicksdk-py`); its
other packages never shipped:

- npm: published as `kicksdk-js` (npm refuses `kicksdk` as too close to `kick-sdk`).
- Elixir NIFs and the Android libraries now build in the release workflow.

## 0.1.0

First version, from what KickTracker, BetterChat, KickPlus and Viewmux had
each learnt about Kick (docs/KICK.md).

- Core (`kicksdk` crate): official API, website API, realtime (Centrifugo)
  endpoints and session, chat-feed events, message content, webhooks.
- JavaScript (`kicksdk-js` on npm): the core in WebAssembly, and `connectChat`.
- Elixir (`kicksdk` on hex): the core as a NIF, precompiled (rustler_precompiled).
- Python (`kicksdk-py` on PyPI, imported as `kicksdk`): PyO3, abi3 wheels, and `kicksdk.aio.connect_chat`.
- Dart / Flutter (`kicksdk` on pub.dev): `dart:ffi` over a C ABI
  (`kicksdk-ffi`), precompiled through a build hook, and `connectChat`.
- `kicksdk::dispatch`: every function by name, JSON in and out.
- Every native package builds from vendored sources when no precompiled
  binary fits, and refuses one whose checksum does not match.
