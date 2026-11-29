# Graph Report - kicksdk  (2026-11-29)

## Corpus Check
- 387 files · ~158,050 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 24 file(s) not represented in the graph (top: (none) 13, .jsonl 4, .toml 3)

## Summary
- 3351 nodes · 7082 edges · 189 communities (152 shown, 37 thin omitted)
- Extraction: 94% EXTRACTED · 6% INFERRED · 0% AMBIGUOUS · INFERRED: 436 edges (avg confidence: 0.86)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Dart API Surface
- Elixir NIF Bridge
- Event Parsing
- C FFI Sessions
- Dart Native Build Hook
- Python Tests & API Table
- Public API Requests
- Dispatch Layer
- Dart IO Internals
- Python Async Chat Tests
- Website API Core
- Dart Chat Connection Tests
- Elixir Public API
- Elixir Native Calls
- HTTP Core Types
- Docs Deploy Workflow
- API Recorder Tool
- Ads Drops Channels
- WASM Endpoints
- Elixir Requests Core
- Elixir Website & Tests
- WASM Result Helpers
- Elixir Chat Example
- Rust Fixture Tests
- Rewards API
- Dart Native Session
- Dart API Tests
- Python OAuth
- JS Test Suite
- Architecture & Kick Docs
- Python Content Parsing
- WASM Actions
- Realtime Session Actions
- Python Public API
- JS Type Exports
- Python Package Core
- Python Fake Socket Server
- WASM Listing Requests
- Python Chat Drops
- JS Package Manifest
- Python User Session
- Release Workflow Steps
- Python Rewards
- Realtime Session Options
- Realtime Session Tests
- CI Build Workflow
- Realtime Recorder Tool
- Python ChatFeed Loop
- WASM Webhook Verify
- OAuth Scopes
- Moderation API
- Webhook Verification
- Rust OAuth
- Dart Hook Tests
- Elixir User API Tests
- Release Plan Outputs
- Python Website Bindings
- Python Fetch Followed
- CI Matrix Settings
- Binding READMEs
- fake-kick cluster
- realtime cluster
- webhooks cluster
- dependabot cluster
- release cluster
- pubspec cluster
- index cluster
- content cluster
- build cluster
- release cluster
- session cluster
- chat cluster
- backoff cluster
- ci cluster
- release cluster
- oauth cluster
- index cluster
- local-kick cluster
- mod cluster
- backoff cluster
- index.d cluster
- webhooks cluster
- README cluster
- build cluster
- ci cluster
- release cluster
- release cluster
- build cluster
- realtime cluster
- webhooks cluster
- record-api.test cluster
- tsconfig cluster
- oauth cluster
- build cluster
- record-api cluster
- ads cluster
- webhooks cluster
- lib cluster
- lib cluster
- build cluster
- ci cluster
- ci cluster
- ci cluster
- release cluster
- tsconfig.docs cluster
- oauth cluster
- oauth cluster
- release-plan cluster
- 185032_a690 cluster
- misc cluster
- chat cluster
- moderation cluster
- webhooks cluster
- webhooks cluster
- release-dry-run cluster
- README cluster
- CHANGELOG cluster
- pubspec cluster
- build cluster
- build cluster
- release-dry-run cluster
- mix cluster
- local-kick cluster
- build cluster
- release cluster
- release cluster
- release cluster
- release cluster
- release cluster
- Cargo cluster
- README cluster
- build cluster
- build cluster
- ci cluster
- ci cluster
- ci cluster
- release cluster
- release-dry-run cluster
- release cluster
- release cluster
- CONTRIBUTING cluster
- test_aio cluster
- mod cluster
- session cluster
- build cluster
- build cluster
- build cluster
- build cluster
- ci cluster
- ci cluster
- ci cluster
- release-dry-run cluster
- release-dry-run cluster
- release-dry-run cluster
- release-dry-run cluster
- release-dry-run cluster
- release-dry-run cluster
- oauth cluster
- release-dry-run cluster
- kicksdk cluster
- publish-dart cluster
- release-check cluster
- upload-release-assets cluster
- without-rust cluster
- test_aio cluster
- build-docs cluster
- build-js cluster
- check-built cluster
- check-dart-archive cluster
- check-glibc cluster
- check-hex-package cluster
- dart-checksums cluster
- ffi-targets cluster
- install-wasm-tools cluster
- package-files cluster
- package-nif cluster
- vendor-native cluster
- version cluster
- index.d cluster
- pyproject cluster

## God Nodes (most connected - your core abstractions)
1. `call()` - 126 edges
2. `Endpoints` - 85 edges
3. `result()` - 77 edges
4. `Kicksdk.Native` - 70 edges
5. `Request` - 70 edges
6. `term()` - 68 edges
7. `_request()` - 65 edges
8. `err()` - 63 edges
9. `_` - 61 edges
10. `to_endpoints()` - 60 edges

## Surprising Connections (you probably didn't know these)
- `Status Error Response Excerpt Propagation` --conceptually_related_to--> `Version 0.3.0 Release`  [INFERRED]
  .memories/2026-11-15/191915_9064.md → CHANGELOG.md
- `Language Examples Overview` --references--> `kicksdk Overview`  [INFERRED]
  examples/README.md → README.md
- `user_token_actions_by_name()` --references--> `tags`  [INFERRED]
  crates/kicksdk/src/dispatch.rs → .github/workflows/release.yml
- `server()` --calls--> `chat_connection_request()`  [EXTRACTED]
  examples/elixir/chat.exs → bindings/elixir/lib/kicksdk/realtime.ex
- `server()` --calls--> `parse_connection()`  [EXTRACTED]
  examples/elixir/chat.exs → bindings/elixir/lib/kicksdk/realtime.ex

## Import Cycles
- 2-file cycle: `bindings/python/python/kicksdk/__init__.py -> bindings/python/python/kicksdk/ads.py -> bindings/python/python/kicksdk/__init__.py`
- 2-file cycle: `bindings/python/python/kicksdk/__init__.py -> bindings/python/python/kicksdk/channels.py -> bindings/python/python/kicksdk/__init__.py`
- 2-file cycle: `bindings/python/python/kicksdk/__init__.py -> bindings/python/python/kicksdk/chat.py -> bindings/python/python/kicksdk/__init__.py`
- 2-file cycle: `bindings/python/python/kicksdk/__init__.py -> bindings/python/python/kicksdk/content.py -> bindings/python/python/kicksdk/__init__.py`
- 2-file cycle: `bindings/python/python/kicksdk/__init__.py -> bindings/python/python/kicksdk/drops.py -> bindings/python/python/kicksdk/__init__.py`
- 2-file cycle: `bindings/python/python/kicksdk/__init__.py -> bindings/python/python/kicksdk/events.py -> bindings/python/python/kicksdk/__init__.py`
- 2-file cycle: `bindings/python/python/kicksdk/__init__.py -> bindings/python/python/kicksdk/moderation.py -> bindings/python/python/kicksdk/__init__.py`
- 2-file cycle: `bindings/python/python/kicksdk/__init__.py -> bindings/python/python/kicksdk/oauth.py -> bindings/python/python/kicksdk/__init__.py`
- 2-file cycle: `bindings/python/python/kicksdk/__init__.py -> bindings/python/python/kicksdk/public_api.py -> bindings/python/python/kicksdk/__init__.py`
- 2-file cycle: `bindings/python/python/kicksdk/__init__.py -> bindings/python/python/kicksdk/realtime.py -> bindings/python/python/kicksdk/__init__.py`
- 2-file cycle: `bindings/python/python/kicksdk/__init__.py -> bindings/python/python/kicksdk/rewards.py -> bindings/python/python/kicksdk/__init__.py`
- 2-file cycle: `bindings/python/python/kicksdk/__init__.py -> bindings/python/python/kicksdk/webhooks.py -> bindings/python/python/kicksdk/__init__.py`
- 2-file cycle: `bindings/python/python/kicksdk/__init__.py -> bindings/python/python/kicksdk/website.py -> bindings/python/python/kicksdk/__init__.py`
- 2-file cycle: `crates/kicksdk/src/events.rs -> crates/kicksdk/src/lib.rs -> crates/kicksdk/src/events.rs`
- 2-file cycle: `crates/kicksdk/src/http.rs -> crates/kicksdk/src/lib.rs -> crates/kicksdk/src/http.rs`
- 2-file cycle: `crates/kicksdk/src/realtime/mod.rs -> crates/kicksdk/src/realtime/session.rs -> crates/kicksdk/src/realtime/mod.rs`
- 3-file cycle: `bindings/python/python/kicksdk/__init__.py -> bindings/python/python/kicksdk/channels.py -> bindings/python/python/kicksdk/public_api.py -> bindings/python/python/kicksdk/__init__.py`
- 3-file cycle: `bindings/python/python/kicksdk/__init__.py -> bindings/python/python/kicksdk/ads.py -> bindings/python/python/kicksdk/public_api.py -> bindings/python/python/kicksdk/__init__.py`
- 3-file cycle: `bindings/python/python/kicksdk/__init__.py -> bindings/python/python/kicksdk/chat.py -> bindings/python/python/kicksdk/public_api.py -> bindings/python/python/kicksdk/__init__.py`
- 3-file cycle: `bindings/python/python/kicksdk/__init__.py -> bindings/python/python/kicksdk/drops.py -> bindings/python/python/kicksdk/public_api.py -> bindings/python/python/kicksdk/__init__.py`

## Hyperedges (group relationships)
- **Kick Core Data Ingestion Channels** — docs_kick_public_api, docs_kick_webhooks, docs_kick_website_api, docs_kick_realtime_feed [EXTRACTED 1.00]
- **Realtime Chat Feed Resilience and Reconnection Flow** — docs_kick_centrifugo_protocol, docs_architecture_realtime_session, docs_architecture_backoff_escalation [INFERRED 0.95]
- **Cross-Language Multi-Package Distribution System** — docs_architecture_multi_language_bindings, docs_architecture_precompiled_source_dual_distribution, docs_releasing_registry_distribution [INFERRED 0.95]
- **Cross-Language Chat Feed Drivers** — examples_readme_example_rust, examples_readme_example_javascript, examples_readme_example_python, examples_readme_example_dart, examples_readme_example_elixir [EXTRACTED 1.00]
- **Sans-I/O Architecture and Binding Parity** — readme_sans_io_architecture, _memories_2026_11_15_185032_a690_sans_io_csprng, _memories_2026_11_15_191915_9064_api_table_parity [INFERRED 0.85]
- **Centrifugo Realtime Feed Reconnection & Backoff Subsystem** — changelog_terminal_close_reconnect, changelog_backoff_jitter, readme_module_realtime [INFERRED 0.85]
- **Multi-Language connectChat Realtime Driver** — bindings_dart_readme_connect_chat, bindings_js_readme_connect_chat, bindings_python_readme_connect_chat [INFERRED 0.95]
- **Multi-Language fetchAllFollowed Helper** — bindings_dart_readme_fetch_all_followed, bindings_js_readme_fetch_all_followed, bindings_python_readme_fetch_all_followed [INFERRED 0.95]
- **Documentation-Derived Fixtures Suite** — fixtures_docs_readme_doc_fixtures, fixtures_docs_oauth_readme_spec_examples, fixtures_docs_public_api_readme_spec_payloads, fixtures_docs_webhook_readme_unsubscribed_payloads [INFERRED 0.85]

## Communities (189 total, 37 thin omitted)

### Community 0 - "Dart API Surface"
Cohesion: 0.01
Nodes (138): acceptRequest, _actions, adBreakRequest, Ads, authorizeUrl, Backoff, banRequest, body (+130 more)

### Community 1 - "Elixir NIF Bridge"
Cohesion: 0.08
Nodes (96): a_backoff_keeps_its_terminal_count_across_calls(), a_busy_session_is_refused_instead_of_waited_for(), a_negative_clock_is_counted_from_its_first_reading(), a_poisoned_session_is_refused_until_reset(), app_token_request(), argument_error(), backoff(), backoff_new() (+88 more)

### Community 2 - "Event Parsing"
Cohesion: 0.04
Nodes (87): Badge, BadgeImage, chat_message(), CHAT_MESSAGE, CHAT_MOVE_TO_SUPPORTED_CHANNEL, ChatMessage, CHATROOM_CLEAR, GIFTED_SUBSCRIPTIONS (+79 more)

### Community 3 - "C FFI Sessions"
Cohesion: 0.06
Nodes (31): args(), call(), caught(), _native(), NativeBackoff, NativeSession, panic_message(), result() (+23 more)

### Community 4 - "Dart Native Build Hook"
Cohesion: 0.03
Nodes (67): actual, androidEnvironment, arch, args, assetName, base, build, buildFromSource (+59 more)

### Community 5 - "Python Tests & API Table"
Cohesion: 0.07
Nodes (33): files(), response(), test_a_recorded_session_replays(), test_errors_carry_kicks_status(), test_next_delay_for_refuses_a_bad_wait(), test_packaged_licenses_are_the_repositorys(), test_parsers_read_the_recordings(), test_reconnect_codes_and_backoff() (+25 more)

### Community 6 - "Public API Requests"
Cohesion: 0.09
Nodes (51): encode(), a_token_cannot_add_headers(), AppToken, batch(), BATCH, batch_of(), batches_are_capped(), bounded() (+43 more)

### Community 7 - "Dispatch Layer"
Cohesion: 0.11
Nodes (27): a_session_by_name(), a_session_that_panicked_is_refused_until_closed(), answer(), Args, call(), DispatchError, endpoints_refuse_unknown_keys(), errors_keep_kicks_status() (+19 more)

### Community 8 - "Dart IO Internals"
Cohesion: 0.04
Nodes (46): _, b, ChatDrop, client, clientId, clock, close, closed (+38 more)

### Community 9 - "Python Async Chat Tests"
Cohesion: 0.11
Nodes (29): backoff_of(), Kick, next_event(), run(), stay(), test_a_dropped_connection_or_a_5xx_is_retried(), test_a_failed_refresh_keeps_the_connection_and_a_slow_one_does_not_block_pings(), test_a_full_buffer_drops_the_oldest_and_says_so() (+21 more)

### Community 10 - "Website API Core"
Cohesion: 0.13
Nodes (34): Endpoints, endpoints_by_parts(), json(), segment(), acting(), acting_carries_the_session(), ban_request(), channel_request() (+26 more)

### Community 11 - "Dart Chat Connection Tests"
Cohesion: 0.04
Nodes (43): ChatConnection, asked, backoff, chat_, clientIds, closeOnConnect, connect, connections (+35 more)

### Community 12 - "Elixir Public API"
Cohesion: 0.07
Nodes (37): Kicksdk.Ads, ad_break_request(), enroll_request(), parse_ad_break(), parse_status(), status_request(), Kicksdk.Chat, delete_request() (+29 more)

### Community 13 - "Elixir Native Calls"
Cohesion: 0.08
Nodes (45): emote_url(), Kicksdk.Native, call(), dirty?(), emote_url(), err(), parse_app_token(), parse_app_token_dirty() (+37 more)

### Community 14 - "HTTP Core Types"
Cohesion: 0.07
Nodes (25): debug_hides_a_token_in_the_query(), debug_hides_credentials(), Error, Invalid, Json, Shape, Status, errors_say_what_went_wrong() (+17 more)

### Community 15 - "Docs Deploy Workflow"
Cohesion: 0.05
Nodes (41): runs-on, steps, timeout-minutes, concurrency, cancel-in-progress, group, environment, needs (+33 more)

### Community 16 - "API Recorder Tool"
Cohesion: 0.13
Nodes (38): CATALOG_KEEP, cmdActions(), cmdApp(), cmdLogin(), cmdRevoke(), cmdStatus(), cmdUserReads(), COLOR_KEYS (+30 more)

### Community 17 - "Ads Drops Channels"
Cohesion: 0.09
Nodes (30): ad_break_request(), AdBreak, AdBreakState, AdLimits, AdStatus, builds_the_three(), enroll_request(), MAX_BREAK_SECONDS (+22 more)

### Community 18 - "WASM Endpoints"
Cohesion: 0.11
Nodes (37): ads_ad_break_request(), ads_enroll_request(), ads_status_request(), app_token_request(), ban_request(), channel_request(), channel_user_request(), channels_by_ids_request() (+29 more)

### Community 19 - "Elixir Requests Core"
Cohesion: 0.08
Nodes (35): Kicksdk, describe(), encode(), encode_endpoints(), endpoint!(), endpoints!(), request(), app_token_request() (+27 more)

### Community 20 - "Elixir Website & Tests"
Cohesion: 0.06
Nodes (15): Kicksdk.Events, Kicksdk.Webhooks, freshness(), Kicksdk.Website, followed_request(), me_request(), parse_action(), parse_followed() (+7 more)

### Community 21 - "WASM Result Helpers"
Cohesion: 0.18
Nodes (36): ads_parse_ad_break(), ads_parse_status(), chat_parse_send(), drops_parse_claims(), followed_request(), http_status(), kicks_leaderboard_request(), oauth_parse_introspect() (+28 more)

### Community 22 - "Elixir Chat Example"
Cohesion: 0.11
Nodes (31): chat_channels(), retry_after_ms(), Kicksdk.Realtime, chat_channels(), parse_connection(), parse_token(), required_origin(), retry_after_ms() (+23 more)

### Community 23 - "Rust Fixture Tests"
Cohesion: 0.13
Nodes (26): a_missing_token_is_an_error_status(), channels_carry_subscriber_counts(), documented(), documented_livestreams_are_read(), documented_reads_are_read(), fixtures(), followed_channels_are_read(), legacy_chat_payloads_parse() (+18 more)

### Community 24 - "Rewards API"
Cohesion: 0.13
Nodes (28): accept_request(), body(), create_request(), decide(), delete_request(), FailedRedemption, list_request(), MAX_DESCRIPTION (+20 more)

### Community 25 - "Dart Native Session"
Cohesion: 0.06
Nodes (26): a, abiVersion, args, call, _call, _checkAbi, _checked, close (+18 more)

### Community 26 - "Dart API Tests"
Cohesion: 0.07
Nodes (20): KickException, files, fixtures, main, r, response, answer, docs (+12 more)

### Community 27 - "Python OAuth"
Cohesion: 0.09
Nodes (14): authorize_url(), _b64url(), code_request(), introspect_request(), new_pkce(), new_state(), parse_introspect(), parse_revoke() (+6 more)

### Community 28 - "JS Test Suite"
Cohesion: 0.13
Nodes (10): FIXTURES, here, WASM, FakeSocket, docs(), fixture(), body, dir (+2 more)

### Community 29 - "Architecture & Kick Docs"
Cohesion: 0.09
Nodes (24): Centrifugo Backoff Escalation, Universal Dispatch Layer, kicksdk Architecture Specification, Multi-Language Bindings Architecture, Realtime State Machine Session, Request Builders and Response Parsers, Webhook Cryptographic Verification, Centrifugo WebSocket Protocol (+16 more)

### Community 30 - "Python Content Parsing"
Cohesion: 0.07
Nodes (19): emote_url(), parse(), _call(), parse_categories(), parse_channels(), parse_done(), parse_kicks_leaderboard(), parse_livestream_stats() (+11 more)

### Community 31 - "WASM Actions"
Cohesion: 0.10
Nodes (22): drops_update_claims_request(), emote_url(), error(), fail(), flag(), json_arg(), MAX_RETRY_AFTER_MS, MAX_SAFE (+14 more)

### Community 32 - "Realtime Session Actions"
Cohesion: 0.15
Nodes (11): Action, Close, Connected, Event, RefreshToken, Send, Subscribed, SubscribeFailed (+3 more)

### Community 33 - "Python Public API"
Cohesion: 0.16
Nodes (15): Request, _requests(), categories_request(), channels_by_ids_request(), channels_by_slugs_request(), kicks_leaderboard_request(), livestream_stats_request(), livestreams_page_request() (+7 more)

### Community 35 - "Python Package Core"
Cohesion: 0.10
Nodes (7): update_request(), claims_request(), parse_claims(), update_claims_request(), parse(), _redact_pairs(), _redact_url()

### Community 36 - "Python Fake Socket Server"
Cohesion: 0.13
Nodes (21): accept(), chat_message(), close_4501(), close_4999_at_once(), connect_then_close_4501(), ping_then_close_3501(), recv_json(), dropped() (+13 more)

### Community 37 - "WASM Listing Requests"
Cohesion: 0.16
Nodes (19): categories_request(), channels_update_request(), chat_channels(), drops_claims_request(), id_list(), livestreams_page_request(), nothing(), oauth_revoke_request() (+11 more)

### Community 38 - "Python Chat Drops"
Cohesion: 0.10
Nodes (5): _by_status(), ChatDrop, _closed_by_socket(), _failure(), main()

### Community 39 - "JS Package Manifest"
Cohesion: 0.08
Nodes (24): description, engines, node, exports, ./kicksdk_bg.wasm, files, keywords, license (+16 more)

### Community 40 - "Python User Session"
Cohesion: 0.13
Nodes (6): apply(), refresh(), _now(), KickError, parse_token(), Session

### Community 41 - "Release Workflow Steps"
Cohesion: 0.14
Nodes (25): steps, steps, steps, steps, steps, steps, steps, id (+17 more)

### Community 42 - "Python Rewards"
Cohesion: 0.11
Nodes (12): accept_request(), create_request(), delete_request(), list_request(), parse_failures(), parse_redemptions(), parse_reward(), parse_rewards() (+4 more)

### Community 43 - "Realtime Session Options"
Cohesion: 0.11
Nodes (17): debug_hides_tokens(), DEFAULT_PING_MS, Pending, Connect, Refresh, Subscribe, PING_SECS, playback_urls_are_removed_at_any_depth() (+9 more)

### Community 44 - "Realtime Session Tests"
Cohesion: 0.14
Nodes (13): a_close_serializes_with_the_wait(), a_disconnect_push_closes_and_closed_reports_every_feed(), a_refused_refresh_closes(), a_repeated_unsub_with_nothing_between_closes_instead_of_looping(), a_short_token_is_refreshed_halfway(), a_subscribe_refused_for_now_closes_a_refused_one_for_good_does_not(), an_unsub_push_is_reported(), close_of() (+5 more)

### Community 45 - "CI Build Workflow"
Cohesion: 0.19
Nodes (23): steps, ABI, CARGO_NET_OFFLINE, GLIBC, MIX_ENV, RUSTFLAGS, TOOL, steps (+15 more)

### Community 46 - "Realtime Recorder Tool"
Cohesion: 0.15
Nodes (21): anon(), anonChannel(), anonData(), anonFrame(), anonHttp(), anonHttpValue(), assets, BADGE_KEEP (+13 more)

### Community 47 - "Python ChatFeed Loop"
Cohesion: 0.14
Nodes (4): ChatFeed, _describe(), _status_of(), test_leaving_the_block_never_hangs_on_a_busy_feed()

### Community 48 - "WASM Webhook Verify"
Cohesion: 0.16
Nodes (12): body_bytes(), chat_send_request(), freshness(), header_pair(), machine_now(), oauth_pkce(), parse_webhook(), type_error() (+4 more)

### Community 49 - "OAuth Scopes"
Cohesion: 0.10
Nodes (16): Introspection, Scope, AdsRead, AdsWrite, .ALL, ChannelRead, ChannelRewardsRead, ChannelRewardsWrite (+8 more)

### Community 50 - "Moderation API"
Cohesion: 0.23
Nodes (16): at_most(), done_is_any_success(), not_blank(), parse_done(), queries_are_encoded(), query(), ban(), ban_request() (+8 more)

### Community 51 - "Webhook Verification"
Cohesion: 0.15
Nodes (19): a_timestamp_with_fractional_seconds_verifies_and_stays_put(), bodies_verify_byte_for_byte_and_fresh(), Freshness, Skip, Within, Headers, headers_in_any_case_and_missing_ones_named(), is_ulid() (+11 more)

### Community 52 - "Rust OAuth"
Cohesion: 0.13
Nodes (12): code_and_refresh_are_forms(), code_request(), introspect_answers(), introspect_is_a_bearer_post(), introspect_request(), parse_revoke(), REDACTED, refresh_request() (+4 more)

### Community 53 - "Dart Hook Tests"
Cohesion: 0.10
Nodes (12): ChecksumMismatch, body, main, Mirror, requests, server, sha, silent (+4 more)

### Community 54 - "Elixir User API Tests"
Cohesion: 0.10
Nodes (9): Kicksdk.Channels, update_request(), Kicksdk.Drops, parse_claims(), Kicksdk.Moderation, parse_done(), Kicksdk.UserApiTest, answer() (+1 more)

### Community 55 - "Release Plan Outputs"
Cohesion: 0.10
Nodes (21): plan, crates, dry_run, ffi, hex, js, nif, npm (+13 more)

### Community 56 - "Python Website Bindings"
Cohesion: 0.25
Nodes (15): _request(), ban_request(), channel_request(), channel_user_request(), delete_message_request(), followed_request(), history_request(), me_request() (+7 more)

### Community 57 - "Python Fetch Followed"
Cohesion: 0.10
Nodes (20): with, args, command, elixir-version, if-no-files-found, manylinux, maturin-version, merge-multiple (+12 more)

### Community 58 - "CI Matrix Settings"
Cohesion: 0.13
Nodes (11): connect_chat(), fetch_all_followed(), _fetch_all_followed(), _send(), parse_followed(), test_bad_options_are_refused(), test_fetch_all_followed_guards_and_errors(), test_fetch_all_followed_pages_and_dedupes() (+3 more)

### Community 59 - "Binding READMEs"
Cohesion: 0.14
Nodes (16): kicksdk Dart and Flutter Binding Documentation, Dart Reconnect Backoff Strategy, Dart connectChat Driver, Dart fetchAllFollowed Helper, kicksdk Elixir Binding Documentation, Elixir Realtime Session State Machine, kicksdk-js JavaScript and TypeScript Binding Documentation, JavaScript connectChat Driver (+8 more)

### Community 60 - "fake-kick cluster"
Cohesion: 0.14
Nodes (12): flush(), harness(), advance(), CHANNEL, CHAT_FEED, chatPush(), CHATROOM, CONNECTED (+4 more)

### Community 62 - "webhooks cluster"
Cohesion: 0.12
Nodes (10): BODIES, DEFAULT_TOLERANCE_SECS, DOCS, Emote, EmotePosition, ID, NAMES, rfc3339_as_unix_seconds() (+2 more)

### Community 63 - "dependabot cluster"
Cohesion: 0.11
Nodes (18): patterns, patterns, actions, cargo, mix, pip, pub, patterns (+10 more)

### Community 64 - "release cluster"
Cohesion: 0.11
Nodes (19): with, if, name, needs, permissions, uses, with, with (+11 more)

### Community 65 - "pubspec cluster"
Cohesion: 0.11
Nodes (17): dependencies, code_assets, crypto, ffi, hooks, description, dev_dependencies, lints (+9 more)

### Community 66 - "index cluster"
Cohesion: 0.30
Nodes (18): connectChat(), apply(), arm(), callback(), connect(), detach(), drop(), end() (+10 more)

### Community 67 - "content cluster"
Cohesion: 0.21
Nodes (17): broken_tokens_stay_text(), combines_runs_of_one_emote(), emote(), emote_token(), emote_url(), emote_urls_take_digits_only(), parse(), Part (+9 more)

### Community 68 - "build cluster"
Cohesion: 0.11
Nodes (17): env, CARGO_TERM_COLOR, CROSS_TARGET_AARCH64_UNKNOWN_LINUX_GNU_IMAGE, CROSS_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_IMAGE, CROSS_TARGET_ARM_UNKNOWN_LINUX_GNUEABIHF_IMAGE, CROSS_TARGET_RISCV64GC_UNKNOWN_LINUX_GNU_IMAGE, CROSS_TARGET_X86_64_UNKNOWN_LINUX_GNU_IMAGE, CROSS_TARGET_X86_64_UNKNOWN_LINUX_MUSL_IMAGE (+9 more)

### Community 69 - "release cluster"
Cohesion: 0.11
Nodes (18): run, defaults, environment, if, name, needs, runs-on, timeout-minutes (+10 more)

### Community 70 - "session cluster"
Cohesion: 0.15
Nodes (16): session_connected(), session_deadline(), session_new(), session_open(), session_tick(), Kicksdk.Realtime.Session, connected?(), deadline() (+8 more)

### Community 71 - "chat cluster"
Cohesion: 0.21
Nodes (13): body(), delete_request(), MAX_BYTES, MAX_CHARACTERS, parse_send(), reads_the_answer(), refuses_what_kick_would(), send_request() (+5 more)

### Community 72 - "backoff cluster"
Cohesion: 0.26
Nodes (9): Backoff, bounds_are_sane(), doubles_to_the_cap_and_resets(), jitter_spreads_within_the_delay(), spread(), TERMINAL_CAP, terminal_closes_wait_long_and_longer_until_reset(), terminal_waits_are_spread_upwards() (+1 more)

### Community 73 - "ci cluster"
Cohesion: 0.16
Nodes (17): steps, steps, steps, steps, name, run, uses, with (+9 more)

### Community 74 - "release cluster"
Cohesion: 0.12
Nodes (17): CARGO_REGISTRY_TOKEN, DRY_RUN, EVENT, GH_REPO, GH_TOKEN, HEX_API_KEY, MIX_ENV, NODE_AUTH_TOKEN (+9 more)

### Community 75 - "oauth cluster"
Cohesion: 0.15
Nodes (11): Kicksdk.OAuth, introspect_request(), new_pkce(), new_state(), parse_introspect(), parse_revoke(), parse_user_token(), pkce() (+3 more)

### Community 76 - "index cluster"
Cohesion: 0.16
Nodes (13): guestId(), init(), monotonicClock(), newPkce(), newState(), randomBytes(), REQUIRED_ORIGIN, sessionClock() (+5 more)

### Community 77 - "local-kick cluster"
Cohesion: 0.14
Nodes (5): CONNECTED, localKick(), kick, harness(), RFC-6455

### Community 78 - "mod cluster"
Cohesion: 0.29
Nodes (9): chat_channels(), chat_connection_request(), client_body(), connection_request(), feeds_for_a_chat(), kick_origin(), requests_carry_kicks_origin(), REQUIRED_ORIGIN (+1 more)

### Community 79 - "backoff cluster"
Cohesion: 0.26
Nodes (13): backoff_new(), backoff_next(), backoff_next_for(), backoff_reset(), Kicksdk.Realtime.Backoff, delay(), fields(), from() (+5 more)

### Community 80 - "index.d cluster"
Cohesion: 0.14
Nodes (7): ChatDrop, ChatEvent, ChatOptions, ChatSocket, ChatSocketConstructor, ChatState, FetchAllFollowedOptions

### Community 81 - "webhooks cluster"
Cohesion: 0.23
Nodes (4): _body(), parse(), _unix_secs(), verify()

### Community 82 - "README cluster"
Cohesion: 0.21
Nodes (13): OAuth Documentation Fixtures Overview, OAuth Spec and Docs Example Payloads, OAuth Revocation 200 OK Response Payload, Public API Documentation Fixtures Overview, Public API Spec Payload Examples, Documentation Fixtures Root Documentation, Documentation-Derived API Fixtures, Webhook Documentation Fixtures Overview (+5 more)

### Community 83 - "build cluster"
Cohesion: 0.14
Nodes (14): EXT, TARGET, env, if, name, runs-on, timeout-minutes, ffi (+6 more)

### Community 84 - "ci cluster"
Cohesion: 0.14
Nodes (13): name, runs-on, timeout-minutes, concurrency, cancel-in-progress, group, env, CARGO_TERM_COLOR (+5 more)

### Community 85 - "release cluster"
Cohesion: 0.14
Nodes (13): concurrency, cancel-in-progress, group, jobs, npm, name, environment, if (+5 more)

### Community 86 - "release cluster"
Cohesion: 0.15
Nodes (14): if, name, needs, permissions, uses, permissions, permissions, build-ffi (+6 more)

### Community 87 - "build cluster"
Cohesion: 0.17
Nodes (4): Kicksdk.Native.Build, inputs(), __mix_recompile__?(), Kicksdk.NativeTest

### Community 88 - "realtime cluster"
Cohesion: 0.15
Nodes (6): chat_channels(), chat_connection_request(), connection_request(), parse_connection(), retry_after_ms(), token_request()

### Community 89 - "webhooks cluster"
Cohesion: 0.15
Nodes (13): Category, Reward, WebhookEvent, Banned, ChatMessage, Followed, KicksGifted, LivestreamMetadata (+5 more)

### Community 90 - "record-api.test cluster"
Cohesion: 0.15
Nodes (5): before, FIXTURES, REAL, REAL_IDS, TOOL

### Community 91 - "tsconfig cluster"
Cohesion: 0.17
Nodes (11): compilerOptions, exactOptionalPropertyTypes, lib, module, moduleResolution, noEmit, skipLibCheck, strict (+3 more)

### Community 92 - "oauth cluster"
Cohesion: 0.23
Nodes (6): authorize_url(), authorize_url_is_the_documented_get(), debug_hides_the_verifier(), Pkce, pkce_matches_the_rfc(), .METHOD

### Community 93 - "build cluster"
Cohesion: 0.23
Nodes (12): strategy, wheels-test, strategy, fail-fast, matrix, strategy, strategy, name (+4 more)

### Community 94 - "record-api cluster"
Cohesion: 0.24
Nodes (9): createAnonymizer(), anonBody(), anonExchange(), anonRequest(), anonSegment(), buildGuard(), guard(), value() (+1 more)

### Community 95 - "ads cluster"
Cohesion: 0.22
Nodes (5): ad_break_request(), enroll_request(), parse_ad_break(), parse_status(), status_request()

### Community 96 - "webhooks cluster"
Cohesion: 0.18
Nodes (10): Shape, Banned, Chat, Followed, Gifts, Kicks, Metadata, Redemption (+2 more)

### Community 97 - "lib cluster"
Cohesion: 0.22
Nodes (5): Backoff, number(), retry_after_ms(), subscribe_request(), uint()

### Community 99 - "build cluster"
Cohesion: 0.18
Nodes (11): crate, cross, ext, glibc, libc, manylinux, ndk, os (+3 more)

### Community 100 - "ci cluster"
Cohesion: 0.18
Nodes (11): defaults, if, name, runs-on, steps, timeout-minutes, run, defaults (+3 more)

### Community 101 - "ci cluster"
Cohesion: 0.18
Nodes (11): DEPS, PYTHON, RUSTDOCFLAGS, rust, steps, if, name, runs-on (+3 more)

### Community 102 - "ci cluster"
Cohesion: 0.18
Nodes (11): deps, python, python, include, if, name, runs-on, strategy (+3 more)

### Community 103 - "release cluster"
Cohesion: 0.18
Nodes (11): default, description, type, dry_run, only, on, workflow_dispatch, default (+3 more)

### Community 104 - "tsconfig.docs cluster"
Cohesion: 0.20
Nodes (9): compilerOptions, lib, module, moduleResolution, noEmit, skipLibCheck, strict, target (+1 more)

### Community 105 - "oauth cluster"
Cohesion: 0.22
Nodes (7): debug_hides_the_user_token(), docs_fixtures(), fixture(), parse_user_token(), token_errors(), user_token_reads_numbers_either_way(), UserToken

### Community 106 - "oauth cluster"
Cohesion: 0.24
Nodes (5): revoke_is_a_query(), revoke_request(), TokenTypeHint, AccessToken, RefreshToken

### Community 107 - "release-plan cluster"
Cohesion: 0.38
Nodes (9): builds_wheels(), dry_packages(), flag(), has(), needs_release(), needs_vendored(), publish(), release-plan.sh script (+1 more)

### Community 108 - "185032_a690 cluster"
Cohesion: 0.28
Nodes (5): Disjoint File Ownership Subagent Pattern, Status Error Response Excerpt Propagation, v0.3.0 Breaking Changes, Unreleased Changes, Version 0.3.0 Release

### Community 110 - "chat cluster"
Cohesion: 0.25
Nodes (3): delete_request(), parse_send(), send_request()

### Community 111 - "moderation cluster"
Cohesion: 0.28
Nodes (3): ban_request(), timeout_request(), unban_request()

### Community 112 - "webhooks cluster"
Cohesion: 0.33
Nodes (7): a_documented_ban_and_a_permanent_one(), a_documented_chat_message(), a_documented_redemption(), Person, person(), ReplyTo, who()

### Community 114 - "release-dry-run cluster"
Cohesion: 0.22
Nodes (9): plan, name, runs-on, steps, timeout-minutes, run, uses, with (+1 more)

### Community 115 - "README cluster"
Cohesion: 0.22
Nodes (8): Precompiled Binary Distribution and Fallback, kicksdk Overview, Content Parsing Module, Events Module, OAuth Module, Public API Module, Webhooks Module, Website API Module

### Community 116 - "CHANGELOG cluster"
Cohesion: 0.25
Nodes (6): Backoff Jitter and Terminal Escalation, Version 0.1.0 Release, Version 0.1.1 Release, Version 0.2.0 Release, Webhook Freshness Verification, Realtime Feed Module

### Community 117 - "pubspec cluster"
Cohesion: 0.25
Nodes (7): dependencies, kicksdk, environment, sdk, path, name, publish_to

### Community 118 - "build cluster"
Cohesion: 0.25
Nodes (8): run, defaults, if, name, runs-on, timeout-minutes, hex-package, working-directory

### Community 119 - "build cluster"
Cohesion: 0.25
Nodes (8): CRATE, PKG, vendored, env, if, name, runs-on, timeout-minutes

### Community 120 - "release-dry-run cluster"
Cohesion: 0.25
Nodes (7): concurrency, cancel-in-progress, group, jobs, name, permissions, contents

### Community 121 - "mix cluster"
Cohesion: 0.38
Nodes (4): Kicksdk.MixProject, deps(), package(), project()

### Community 123 - "build cluster"
Cohesion: 0.29
Nodes (7): part, on, workflow_call, description, required, type, inputs

### Community 124 - "release cluster"
Cohesion: 0.29
Nodes (7): environment, if, name, needs, runs-on, timeout-minutes, crates

### Community 125 - "release cluster"
Cohesion: 0.29
Nodes (7): pypi, environment, if, name, needs, runs-on, timeout-minutes

### Community 126 - "release cluster"
Cohesion: 0.29
Nodes (7): release, if, name, needs, permissions, runs-on, timeout-minutes

### Community 127 - "release cluster"
Cohesion: 0.29
Nodes (7): upload-ffi, if, name, needs, permissions, runs-on, timeout-minutes

### Community 128 - "release cluster"
Cohesion: 0.29
Nodes (7): upload-nif, if, name, needs, runs-on, steps, timeout-minutes

### Community 129 - "Cargo cluster"
Cohesion: 0.33
Nodes (6): kicksdk-py, kicksdk, kicksdk-example, kicksdk-ffi, kicksdk_nif, kicksdk-wasm

### Community 130 - "README cluster"
Cohesion: 0.33
Nodes (6): Dart Chat Example, Elixir Chat Example, JavaScript Chat Example, Python Chat Example, Rust Chat Example, Language Examples Overview

### Community 131 - "build cluster"
Cohesion: 0.33
Nodes (6): sdist, if, name, runs-on, steps, timeout-minutes

### Community 132 - "build cluster"
Cohesion: 0.33
Nodes (6): wheels, if, name, runs-on, steps, timeout-minutes

### Community 133 - "ci cluster"
Cohesion: 0.33
Nodes (6): if, name, runs-on, steps, timeout-minutes, elixir

### Community 134 - "ci cluster"
Cohesion: 0.33
Nodes (6): vendored, if, name, uses, with, part

### Community 135 - "ci cluster"
Cohesion: 0.33
Nodes (6): on, pull_request, push, schedule, branches, cron

### Community 136 - "release cluster"
Cohesion: 0.33
Nodes (6): if, name, needs, permissions, uses, build-nif

### Community 137 - "release-dry-run cluster"
Cohesion: 0.33
Nodes (6): name, needs, uses, with, ffi, part

### Community 138 - "release cluster"
Cohesion: 0.33
Nodes (6): packages, if, name, needs, permissions, uses

### Community 139 - "release cluster"
Cohesion: 0.33
Nodes (6): vendored, if, name, needs, permissions, uses

### Community 140 - "CONTRIBUTING cluster"
Cohesion: 0.40
Nodes (4): API Table Zero-Gap Parity Verification, CI and Local Verification Suite, Fixture Anonymization Pipeline, Release and Checksum Process

### Community 142 - "mod cluster"
Cohesion: 0.40
Nodes (4): Connection, Centrifugo, Other, Pusher

### Community 143 - "session cluster"
Cohesion: 0.40
Nodes (5): Phase, Closing, Connected, Connecting, Idle

### Community 144 - "build cluster"
Cohesion: 0.40
Nodes (5): if, name, runs-on, timeout-minutes, crates-package

### Community 145 - "build cluster"
Cohesion: 0.40
Nodes (5): js, if, name, runs-on, timeout-minutes

### Community 146 - "build cluster"
Cohesion: 0.40
Nodes (5): nif-tarballs, name, needs, runs-on, timeout-minutes

### Community 147 - "build cluster"
Cohesion: 0.40
Nodes (5): pub-package, if, name, runs-on, timeout-minutes

### Community 148 - "ci cluster"
Cohesion: 0.40
Nodes (5): if, name, runs-on, timeout-minutes, consistency

### Community 149 - "ci cluster"
Cohesion: 0.40
Nodes (5): js, if, name, runs-on, timeout-minutes

### Community 150 - "ci cluster"
Cohesion: 0.40
Nodes (5): lint, if, name, runs-on, timeout-minutes

### Community 151 - "release-dry-run cluster"
Cohesion: 0.40
Nodes (5): js, name, needs, uses, with

### Community 152 - "release-dry-run cluster"
Cohesion: 0.40
Nodes (5): nif, name, needs, uses, with

### Community 153 - "release-dry-run cluster"
Cohesion: 0.40
Nodes (5): packages, name, needs, uses, with

### Community 154 - "release-dry-run cluster"
Cohesion: 0.40
Nodes (5): vendored, name, needs, uses, with

### Community 155 - "release-dry-run cluster"
Cohesion: 0.40
Nodes (5): wheels, name, needs, uses, with

### Community 156 - "release-dry-run cluster"
Cohesion: 0.40
Nodes (5): on, pull_request, schedule, paths, cron

### Community 158 - "oauth cluster"
Cohesion: 0.50
Nodes (3): authorize_url_refuses_what_kick_would(), Other, scopes_round_trip()

### Community 159 - "release-dry-run cluster"
Cohesion: 0.50
Nodes (4): EVENT, REF_NAME, REF_TYPE, env

## Knowledge Gaps
- **470 isolated node(s):** `Cargo`, `version`, `releases`, `assetName`, `args` (+465 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 1433 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **37 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `on` connect `release cluster` to `release cluster`, `Dispatch Layer`?**
  _High betweenness centrality (0.083) - this node is a cross-community bridge._
- **What connects `Cargo`, `version`, `releases` to the rest of the system?**
  _470 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Dart API Surface` be split into smaller, more focused modules?**
  _Cohesion score 0.013888888888888888 - nodes in this community are weakly interconnected._
- **Should `Elixir NIF Bridge` be split into smaller, more focused modules?**
  _Cohesion score 0.07876370887337986 - nodes in this community are weakly interconnected._
- **Should `Event Parsing` be split into smaller, more focused modules?**
  _Cohesion score 0.043406593406593405 - nodes in this community are weakly interconnected._
- **Should `C FFI Sessions` be split into smaller, more focused modules?**
  _Cohesion score 0.06012176560121765 - nodes in this community are weakly interconnected._
- **Should `Dart Native Build Hook` be split into smaller, more focused modules?**
  _Cohesion score 0.02815829528158295 - nodes in this community are weakly interconnected._