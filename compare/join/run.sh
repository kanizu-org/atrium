#!/usr/bin/env bash
# Builds the Blood library, and the plain Rust version, then compares their library sizes and
# speed. Needs Blood, Rust, Clang and strip on Linux.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
export JOIN_BUILD_DIR="$HERE/build"
export BLOOD_CPU="${BLOOD_CPU:-x86-64-v3}"
export RUSTFLAGS="-C target-cpu=$BLOOD_CPU"

mkdir -p "$JOIN_BUILD_DIR"

echo "date:   $(date -u +%Y-%m-%dT%H:%M:%SZ)"
echo "cpu:    $(lscpu | sed -n 's/^Model name: *//p')"
echo "system: $(uname -srm)"
echo "blood:  $(blood --version)"
echo "rust:   $(rustc --version)"
echo "cpu target for both: $BLOOD_CPU, release builds, overflow checks on"
echo

(cd "$ROOT" && blood build atrium_join_cabi --release --emit cdylib \
    --emit-header "$JOIN_BUILD_DIR/atrium_join.h" -o "$JOIN_BUILD_DIR/libatrium_join.so")
cargo build --quiet --release --manifest-path "$HERE/rust_cdylib/Cargo.toml" --target-dir "$JOIN_BUILD_DIR/target"
cargo build --quiet --release --manifest-path "$HERE/bench/Cargo.toml" --target-dir "$JOIN_BUILD_DIR/target"

for library in "$JOIN_BUILD_DIR/libatrium_join.so" "$JOIN_BUILD_DIR/target/release/librust_join.so"; do
    strip --strip-unneeded -o "$JOIN_BUILD_DIR/stripped.so" "$library"
    echo "$(basename "$library"), stripped: $(stat -c %s "$JOIN_BUILD_DIR/stripped.so") bytes"
done
echo
"$JOIN_BUILD_DIR/target/release/join-bench"
