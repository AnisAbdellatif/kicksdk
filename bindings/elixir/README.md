# Kicksdk (Elixir)

Kick (kick.com) without the I/O: requests, response parsers, the realtime chat
protocol and webhook verification, as a NIF over the
[kicksdk](https://github.com/AnisAbdellatif/kicksdk) Rust core.

```elixir
def deps, do: [{:kicksdk, "~> 0.2"}]
```

Kicksdk never sends a request or opens a socket: it builds requests for your
HTTP client (Req, Finch, Mint…), parses what comes back, and runs Kick's
realtime protocol as a state machine (`Kicksdk.Realtime.Session`) that your
socket process drives. Send `Origin: https://kick.com` on the WebSocket
handshake: Kick's realtime server refuses anything else.

Values come back the way JSON decodes: maps with string keys. Parsers, and
builders that can refuse their arguments, return `{:ok, value}` or
`{:error, reason}`; see the `Kicksdk` module docs. `examples/elixir/chat.exs`
in the repository is a complete chat client: ticks, token refresh,
reconnecting with backoff.

The NIF comes precompiled for Linux (glibc and musl; x86_64, aarch64, arm,
riscv64), macOS and Windows, downloaded from the GitHub release and checked
against the checksums published with the package. On any other target, or
with `KICKSDK_BUILD=1`, it is built from the Rust sources shipped in the
package, which needs a Rust toolchain and adding `{:rustler, "~> 0.38",
optional: true}` to your deps. rustler_precompiled's own switch works too:
`config :rustler_precompiled, :force_build, kicksdk: true`.
`KICKSDK_BASE_URL` points the download at a mirror of the release assets
(a directory URL, such as `http://localhost:8080` or
`https://mirror.example/kicksdk/v0.2.0/`; the checksums still apply).
Nerves' `TARGET_ARCH`, `TARGET_VENDOR`, `TARGET_OS` and `TARGET_ABI` choose
the target.

These variables are read when the package compiles. Mix does not recompile a
dependency when they change: run `mix deps.compile kicksdk --force`. (In the
package's own checkout a change recompiles it, after a cross build too.)

On Alpine and other musl systems the precompiled NIF links against
`libgcc_s` for unwinding, which a slim image may lack: `apk add libgcc` (in
the image that runs the release, not only the build one).

## Search channels

`Kicksdk.Website.search_request/2` finds channels by name on kick.com (no
login; Kick wants at least 3 characters and returns up to 20). Unofficial, so
it can change.

```elixir
{:ok, req} = Kicksdk.Website.search_request("xqc")
# Send req["method"] / req["url"] / req["headers"] with any HTTP client, then:
{:ok, channels} = Kicksdk.Website.parse_search(status, body)
```

## Chat rules

`Kicksdk.Website.chatroom_settings_request/2` reads a channel's chat rules (no
login): slow mode in seconds, followers-only and minimum account age in
minutes (`nil` when off), subscribers- and emotes-only. Unofficial, so it can
change.

```elixir
{:ok, req} = Kicksdk.Website.chatroom_settings_request("xqc")
# Send it, then:
{:ok, %{"slow_mode" => slow, "followers_only" => followers}} =
  Kicksdk.Website.parse_chatroom_settings(status, body)
```

## Current viewers

`Kicksdk.Website.current_viewers_request/2` finds the viewers of up to 10 live streams by livestream id
(`WebsiteChannel.livestream_id`) in one call, no login. Unknown or ended streams
are left out. Unofficial, so it can change.

```elixir
{:ok, req} = Kicksdk.Website.current_viewers_request([140936442, 140966175])
# Send it, then:
{:ok, streams} = Kicksdk.Website.parse_current_viewers(status, body)
```

## Follow a channel

`Kicksdk.Website.follow_request/3` follows a channel as the signed-in viewer and `unfollow_request/3` unfollows it
(`session_token` needed; read the answer with `parse_action/2`). Unverified: taken from a
community list and never recorded against Kick.

```elixir
{:ok, req} = Kicksdk.Website.follow_request(session_token, "xqc")
```

MIT OR Apache-2.0. Not affiliated with Kick.

## Live API coverage

The shared core was checked against Kick on 2026-11-15: OAuth code exchange
with PKCE, refresh/revocation/introspection, app and user reads, chat
send/reply/delete, timeout/ban/unban and reward create/update/delete.
Bot send returned 404; channel editing was skipped because no original title
was available to restore. Ad breaks, enrollment, drops and redemption
accept/reject remain documentation-based. See the repository `docs/KICK.md`
and `fixtures/{public_api,id}/README.md` for evidence and limits.

Check granted OAuth scopes before protected calls: Kick can grant fewer than
requested. Never log tokens, client secrets, authorization codes, PKCE
verifiers or requests carrying them.
