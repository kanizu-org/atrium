#!/usr/bin/env bash
# Builds the Blood library and the plain Rust version, checks both against an independent
# reference, and times them, plain and tuned, on seeded synthetic links and tracks.
# Needs Blood, Rust, Clang, flock and strip on Linux.
#
# Timing holds the lock file ATRIUM_BENCH_LOCK (default /tmp/atrium-bench-timing.lock), so that
# runs of different parts on one machine don't overlap.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
export DISTANCE_BUILD_DIR="$HERE/build"
export BLOOD_CPU="${BLOOD_CPU:-x86-64-v3}"
export RUSTFLAGS="-C target-cpu=$BLOOD_CPU"
LOCK="${ATRIUM_BENCH_LOCK:-/tmp/atrium-bench-timing.lock}"

mkdir -p "$DISTANCE_BUILD_DIR"
(cd "$ROOT" && blood build atrium_distance_cabi --release --emit cdylib \
    --emit-header "$DISTANCE_BUILD_DIR/atrium_distance.h" -o "$DISTANCE_BUILD_DIR/libatrium_distance.so")
cargo build --quiet --release --locked --manifest-path "$HERE/bench/Cargo.toml" --target-dir "$DISTANCE_BUILD_DIR/target"

echo "date:   $(date -u +%Y-%m-%dT%H:%M:%SZ)"
echo "cpu:    $(lscpu | sed -n 's/^Model name: *//p'), $(nproc) threads"
echo "system: $(uname -srm)"
echo "blood:  $(blood --version)"
echo "rust:   $(rustc --version)"
echo "cpu target for both: $BLOOD_CPU, release builds, overflow checks on"
strip --strip-unneeded -o "$DISTANCE_BUILD_DIR/stripped.so" "$DISTANCE_BUILD_DIR/libatrium_distance.so"
echo "libatrium_distance.so, stripped: $(stat -c %s "$DISTANCE_BUILD_DIR/stripped.so") bytes"
echo
flock "$LOCK" "$DISTANCE_BUILD_DIR/target/release/distance-bench"
