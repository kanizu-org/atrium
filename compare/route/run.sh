#!/usr/bin/env bash
# Builds the Blood library, the plain Rust version and Kanizu's own route.rs, then compares
# library sizes, speed, and memory (including a 1,000,000-node grid).
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
export ROUTE_BUILD_DIR="$HERE/build"
export BLOOD_CPU="${BLOOD_CPU:-x86-64-v3}"
export RUSTFLAGS="-C target-cpu=$BLOOD_CPU"

# Kanizu's file at a fixed commit. It is read at build time and never checked in here.
KANIZU_COMMIT=a84712724212526fa7f49f9ff353ae4b9a2b6fdc
KANIZU_SHA256=54a875ff5308ea80cf75dd2cb5bb3e5efdc5a4344dbc99b3283089ce62df88d1
KANIZU_FILE=crates/kanizu-core/src/network/route.rs

mkdir -p "$ROUTE_BUILD_DIR"
kanizu="$ROUTE_BUILD_DIR/kanizu_route.rs"
if ! echo "$KANIZU_SHA256  $kanizu" | sha256sum --check --status 2>/dev/null; then
    if ! curl -fsSL -o "$kanizu" "https://raw.githubusercontent.com/kanizu-org/kanizu/$KANIZU_COMMIT/$KANIZU_FILE" 2>/dev/null; then
        gh api "repos/kanizu-org/kanizu/contents/$KANIZU_FILE?ref=$KANIZU_COMMIT" --jq '.content' | base64 -d > "$kanizu"
    fi
    echo "$KANIZU_SHA256  $kanizu" | sha256sum --check --quiet
fi

echo "date:   $(date -u +%Y-%m-%dT%H:%M:%SZ)"
echo "cpu:    $(lscpu | sed -n 's/^Model name: *//p')"
echo "system: $(uname -srm)"
echo "blood:  $(blood --version)"
echo "rust:   $(rustc --version)"
echo "cpu target for all three: $BLOOD_CPU, release builds, overflow checks on"
echo

(cd "$ROOT" && blood build atrium_route_cabi --release --emit cdylib \
    --emit-header "$ROUTE_BUILD_DIR/atrium_route.h" -o "$ROUTE_BUILD_DIR/libatrium_route.so")
cargo build --quiet --release --manifest-path "$HERE/rust_cdylib/Cargo.toml" --target-dir "$ROUTE_BUILD_DIR/target"
cargo build --quiet --release --manifest-path "$HERE/bench/Cargo.toml" --target-dir "$ROUTE_BUILD_DIR/target"

for library in "$ROUTE_BUILD_DIR/libatrium_route.so" "$ROUTE_BUILD_DIR/target/release/librust_route.so"; do
    strip --strip-unneeded -o "$ROUTE_BUILD_DIR/stripped.so" "$library"
    echo "$(basename "$library"), stripped: $(stat -c %s "$ROUTE_BUILD_DIR/stripped.so") bytes"
done
echo
"$ROUTE_BUILD_DIR/target/release/route-bench"
