#!/usr/bin/env bash
# Builds the Blood library, the plain Rust version and Kanizu's own code, then compares their
# library sizes and speed. Needs Blood, Rust, Clang, curl and strip on Linux.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
export WKB_BUILD_DIR="$HERE/build"
export BLOOD_CPU="${BLOOD_CPU:-x86-64-v3}"
export RUSTFLAGS="-C target-cpu=$BLOOD_CPU"

# Kanizu's file at a fixed commit. It is read at build time and never checked in here.
KANIZU_COMMIT=a84712724212526fa7f49f9ff353ae4b9a2b6fdc
KANIZU_SHA256=2079976c0c7c023c851622dde9b0830d39106c532fdd849d0736d1b84c115c60
KANIZU_FILE=crates/kanizu-core/src/geometry.rs

mkdir -p "$WKB_BUILD_DIR"
kanizu="$WKB_BUILD_DIR/kanizu_geometry.rs"
if ! echo "$KANIZU_SHA256  $kanizu" | sha256sum --check --status 2>/dev/null; then
    curl -fsSL -o "$kanizu" "https://raw.githubusercontent.com/kanizu-org/kanizu/$KANIZU_COMMIT/$KANIZU_FILE"
    echo "$KANIZU_SHA256  $kanizu" | sha256sum --check --quiet
fi

echo "date:   $(date -u +%Y-%m-%dT%H:%M:%SZ)"
echo "cpu:    $(lscpu | sed -n 's/^Model name: *//p')"
echo "system: $(uname -srm)"
echo "blood:  $(blood --version)"
echo "rust:   $(rustc --version)"
echo "cpu target for all three: $BLOOD_CPU, release builds, overflow checks on"
echo

(cd "$ROOT" && blood build atrium_wkb_cabi --release --emit cdylib \
    --emit-header "$WKB_BUILD_DIR/atrium_wkb.h" -o "$WKB_BUILD_DIR/libatrium_wkb.so")
cargo build --quiet --release --manifest-path "$HERE/rust_cdylib/Cargo.toml" --target-dir "$WKB_BUILD_DIR/target"
cargo build --quiet --release --manifest-path "$HERE/bench/Cargo.toml" --target-dir "$WKB_BUILD_DIR/target"

for library in "$WKB_BUILD_DIR/libatrium_wkb.so" "$WKB_BUILD_DIR/target/release/librust_wkb.so"; do
    strip --strip-unneeded -o "$WKB_BUILD_DIR/stripped.so" "$library"
    echo "$(basename "$library"), stripped: $(stat -c %s "$WKB_BUILD_DIR/stripped.so") bytes"
done
echo
"$WKB_BUILD_DIR/target/release/wkb-bench"
