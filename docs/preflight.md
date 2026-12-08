# Pre-flight checklist

Run these before pushing. They are the commands CI runs
(`.github/workflows/ci.yml`), grouped by what you touched. A check you
can't run locally (no toolchain) must be named in the commit or PR, and its
CI job watched.

## Always

- [ ] `cargo fmt --check`
- [ ] `cargo clippy --workspace --all-targets --all-features -- -D warnings`
- [ ] `cargo test --workspace --all-features`
- [ ] `scripts/release-check.sh` (one version everywhere)
- [ ] `python3 scripts/docs/api_table.py --check` (every function in every language)

## Touched a public function (core, dispatch, any binding)

- [ ] `cargo doc --no-deps -p kicksdk --all-features`
- [ ] `scripts/ffi-targets.sh --check`
- [ ] Every binding below, even when only one binding changed: tests for a
      new function live in all of them.

## Scripts or workflows (`scripts/`, `.github/`)

- [ ] `bash -n scripts/*.sh && shellcheck scripts/*.sh`. Info-level findings
      fail CI too (SC2016 for `$ENV{..}` in single-quoted perl).
- [ ] `actionlint`
- [ ] Release-path change: `gh workflow run release.yml --ref <branch>`
      (dry run). For a beta, dry-run with the pre-release version already set.

## Python (`bindings/python`)

- [ ] `pytest -q` (after `maturin develop --uv`)
- [ ] `mypy --strict python/kicksdk/aio.py python/kicksdk/webhooks.py tests ../../examples/python/chat.py`
  - `dict`/`list` need type arguments (`Dict[str, Any]`)
  - tests import names from the module that exports them (`from kicksdk import KickError`, not `aio.KickError`)
  - Without the venv: `MYPYPATH=python uvx --with httpx --with pytest --with websockets mypy --strict …`, and read only the errors in those files
- [ ] `python -m mypy.stubtest kicksdk._native`, if the native module changed

## Dart (`bindings/dart`)

- [ ] `dart format --line-length 120 .` (CI uses 120, not the default 80)
- [ ] `dart analyze --fatal-infos`
- [ ] `dart test`

## Elixir (`bindings/elixir`)

- [ ] `mix format --check-formatted`. Without mix locally, follow its layout
      by hand: an `assert pattern = call` longer than 98 columns breaks after
      `=`, a multi-line assert gets a blank line on both sides, and a long list
      pattern puts one element per line.
- [ ] `mix compile --warnings-as-errors && mix credo --strict && mix test`

## JS / WebAssembly (`crates/kicksdk-wasm`, `bindings/js`)

- [ ] `scripts/build-js.sh && (cd bindings/js && npm test)`
- [ ] `npx --yes -p typescript@5.9.3 tsc -p test/types/tsconfig.json` (in `bindings/js`)

## Before a release tag

- [ ] The CI run on the commit you tag is green.
- [ ] The release dry run (above) passed on it. A tag runs its own workflow,
      so a fix after tagging means a new version.

## Failure log

Each red pipeline gets an entry: what failed and which check was skipped.
If no item above would have caught it, add one.

| Date | Run | Failed | Missed check / fix |
|---|---|---|---|
| 2026-11-29 | CI on dev, 8cf4f3b | mypy `--strict` (Python 3.9, 3.14) | mypy not run; `list[dict]` needed type args, tests used `aio.KickError` (not exported) |
| 2026-11-29 | CI on dev, 8cf4f3b | shellcheck | not run on new `scripts/set-version.sh`; SC2016 is info-level but fails |
| 2026-11-29 | CI on dev, 8cf4f3b | `dart format` | formatter not run at `--line-length 120` |
| 2026-11-29 | CI on dev, 8cf4f3b | `mix format --check-formatted` | no mix locally; long asserts not wrapped by hand |
| 2026-11-29 | Release v0.4.0-beta.1 | npm package (WebAssembly) | no release dry run with a pre-release version: `npm publish --dry-run` refuses a pre-release without `--tag`. Fixed in `build.yml`; released as beta.2 |
| 2026-11-29 | CI on dev, 0.4.0-beta.4 | `mix format --check-formatted` | no mix locally; new asserts in `kicksdk_test.exs` over 98 columns or without blank lines around them |
| 2026-11-30 | CI on dev, 0.4.0-beta.6 (8303c68) | mypy `--strict` (3.9, 3.14) | `json.loads(req.body)` on `Optional[str]` in a new test; local mypy run was read only for `website.py`, not the test file. Assert `body is not None` first |
| 2026-11-30 | CI on dev, 0.4.0-beta.6 (8303c68) | `mix format --check-formatted` | no mix locally; a new `do: Kicksdk.call_request(...)` over the 110-column `line_length` in `.formatter.exs`; such a `do:` breaks into a multi-line call |
| 2026-12-01 | Release dry run on dev, 0.4.0-beta.7 | Wheel test macos-latest: `test_leaving_the_block_never_hangs_on_a_busy_feed` hit its 2 s `wait_for` | flaky on a loaded macOS runner, not caught by any local check; passed on re-run of the failed job. No item added: a re-run is the check. If it recurs, raise the timeout |
| 2026-12-08 | CI on dev, a6d8282 | `mix credo --strict` | no mix deps locally, credo not run; a `@doc` string with escaped quotes (>3) is a readability issue. Avoid `\"` in strings in new Elixir modules |
