#!/usr/bin/env bash
# Sets every package's version, everywhere scripts/release-check.sh looks,
# and adds the CHANGELOG.md heading when it is missing:
#   scripts/set-version.sh 0.4.0-beta.1
# Cargo.lock follows on the next cargo build; commit it with the rest.
# The perl programs read $ENV{V}; single quotes keep the shell out of them.
# shellcheck disable=SC2016
set -euo pipefail
cd "$(dirname "$0")/.."
v=${1:?usage: scripts/set-version.sh <x.y.z or x.y.z-pre>}
if ! [[ "$v" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]]; then
  echo "'$v' is not x.y.z or x.y.z-pre" >&2
  exit 1
fi
# perl, the same on macOS and Linux; each edit changes the first match only.
set_first() { V="$v" perl -0pi -e "$1" "$2"; }
set_first 's/^version = ".*"$/version = "$ENV{V}"/m' Cargo.toml
set_first 's/^(kicksdk = \{.*version = "=?)[^"]*/$1$ENV{V}/m' Cargo.toml
set_first 's/^  "version": ".*",$/  "version": "$ENV{V}",/m' bindings/js/package.json
set_first 's/^  \@version ".*"$/  \@version "$ENV{V}"/m' bindings/elixir/mix.exs
set_first 's/^version = ".*"$/version = "$ENV{V}"/m' bindings/python/pyproject.toml
set_first 's/^version: .*$/version: $ENV{V}/m' bindings/dart/pubspec.yaml
set_first "s/^const version = '.*';\$/const version = '\$ENV{V}';/m" bindings/dart/hook/build.dart
if ! grep -qxF "## $v" CHANGELOG.md; then
  # The new heading goes over the Unreleased notes, which become its own.
  set_first 's/^## Unreleased$/## $ENV{V}/m' CHANGELOG.md
  grep -qxF "## $v" CHANGELOG.md || { echo "CHANGELOG.md: no '## Unreleased' to name $v; add the heading by hand" >&2; exit 1; }
fi
scripts/release-check.sh "$v"
