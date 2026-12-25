#!/usr/bin/env bash
# Runs Blood's VM tape fuzzer (`blood test --fuzz`) on `packages/plasma/wkb.blood`
# in a temporary package copy, so tape fuzz tests stay separate from `blood test --release`.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
DURATION="${1:-60s}"

TMP="$(mktemp -d "${TMPDIR:-/tmp}/wkb-fuzz.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

cp "$ROOT/packages/plasma/package.blood" "$TMP/"
cp "$ROOT/packages/plasma/lib.blood" "$TMP/"
cp "$ROOT/packages/plasma/wkb.blood" "$TMP/"
cp "$HERE/fuzz/fuzz_tests.blood" "$TMP/wkb_fuzz_tests.blood"

(cd "$TMP" && blood test --fuzz "$DURATION")
