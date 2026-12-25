#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
BUILD_DIR="$SCRIPT_DIR/build"
mkdir -p "$BUILD_DIR"

export BLOOD_CPU="${BLOOD_CPU:-x86-64-v3}"
export RUSTFLAGS="-C target-cpu=${BLOOD_CPU} -C overflow-checks=yes"
export ATRIUM_PLANE_BUILD_DIR="$BUILD_DIR"

echo "=== ENVIRONMENT ==="
echo "Date (UTC): $(date -u +"%Y-%m-%dT%H:%M:%SZ")"
echo "Kernel/Arch: $(uname -srm)"
echo "CPU: $(lscpu | awk -F: '/Model name/ {gsub(/^[ \t]+/, "", $2); print $2; exit}')"
echo "Blood: $(blood --version)"
echo "Rust: $(rustc --version)"
echo "Cargo: $(cargo --version)"
echo "Clang: $(clang --version | head -n 1)"
echo "BLOOD_CPU: $BLOOD_CPU"
echo "RUSTFLAGS: $RUSTFLAGS"
echo

echo "=== BUILDING BLOOD CDYLIB ==="
(
    cd "$REPO_ROOT"
    blood build atrium_plane_cabi --release \
        --emit cdylib \
        --emit-header "$BUILD_DIR/atrium_plane.h" \
        -o "$BUILD_DIR/libatrium_plane.so"
)

echo "=== BUILDING PLAIN-RUST CDYLIB (FOR SIZE COMPARISON) ==="
cargo build --manifest-path "$SCRIPT_DIR/rust_cdylib/Cargo.toml" --release --target-dir "$BUILD_DIR/rust_cdylib_target"

echo "=== BUILDING COMPARISON BENCHMARK (INCLUDING BUNDLED PROJ) ==="
cargo build --manifest-path "$SCRIPT_DIR/rust_bench/Cargo.toml" --release --target-dir "$BUILD_DIR/rust_bench_target"

echo
echo "=== STRIPPED ARTIFACT SIZES ==="
cp "$BUILD_DIR/libatrium_plane.so" "$BUILD_DIR/libatrium_plane.stripped.so"
strip --strip-unneeded "$BUILD_DIR/libatrium_plane.stripped.so"

cp "$BUILD_DIR/rust_cdylib_target/release/librust_plane.so" "$BUILD_DIR/librust_plane.stripped.so"
strip --strip-unneeded "$BUILD_DIR/librust_plane.stripped.so"

PROJ_LIB="$(find "$BUILD_DIR/rust_bench_target/release/build" -path '*/proj-sys*/out/lib/libproj.a' | head -n 1)"
PROJ_DB="$(find "$BUILD_DIR/rust_bench_target/release/build" -path '*/proj-sys*/out/share/proj/proj.db' | head -n 1)"

PROJ_VER="unknown"
if [[ -n "${PROJ_DB:-}" && -f "$PROJ_DB" ]] && command -v sqlite3 >/dev/null 2>&1; then
    PROJ_VER="$(sqlite3 "$PROJ_DB" "SELECT value FROM metadata WHERE key = 'PROJ.VERSION';" 2>/dev/null || echo unknown)"
fi
echo "Bundled PROJ version: $PROJ_VER"

BLOOD_SO_BYTES="$(stat -c%s "$BUILD_DIR/libatrium_plane.stripped.so")"
RUST_SO_BYTES="$(stat -c%s "$BUILD_DIR/librust_plane.stripped.so")"

echo "Blood cdylib (libatrium_plane.so, stripped): $BLOOD_SO_BYTES bytes ($(numfmt --to=iec-i --suffix=B "$BLOOD_SO_BYTES"))"
echo "Plain Rust cdylib (librust_plane.so, stripped): $RUST_SO_BYTES bytes ($(numfmt --to=iec-i --suffix=B "$RUST_SO_BYTES"))"

if [[ -n "${PROJ_LIB:-}" && -f "$PROJ_LIB" ]]; then
    cp "$PROJ_LIB" "$BUILD_DIR/libproj.stripped.a"
    strip --strip-debug "$BUILD_DIR/libproj.stripped.a"
    PROJ_LIB_BYTES="$(stat -c%s "$BUILD_DIR/libproj.stripped.a")"
    echo "PROJ static library (libproj.a, stripped): $PROJ_LIB_BYTES bytes ($(numfmt --to=iec-i --suffix=B "$PROJ_LIB_BYTES"))"
fi
if [[ -n "${PROJ_DB:-}" && -f "$PROJ_DB" ]]; then
    PROJ_DB_BYTES="$(stat -c%s "$PROJ_DB")"
    echo "PROJ database (proj.db): $PROJ_DB_BYTES bytes ($(numfmt --to=iec-i --suffix=B "$PROJ_DB_BYTES"))"
    if [[ -n "${PROJ_LIB_BYTES:-}" ]]; then
        PROJ_TOTAL=$((PROJ_LIB_BYTES + PROJ_DB_BYTES))
        echo "PROJ combined (libproj.a stripped + proj.db): $PROJ_TOTAL bytes ($(numfmt --to=iec-i --suffix=B "$PROJ_TOTAL"))"
    fi
fi

cp "$BUILD_DIR/rust_bench_target/release/plane-compare" "$BUILD_DIR/plane-compare.stripped"
strip --strip-unneeded "$BUILD_DIR/plane-compare.stripped"
BENCH_BIN_BYTES="$(stat -c%s "$BUILD_DIR/plane-compare.stripped")"
echo "Benchmark binary (plane-compare, links PROJ + SQLite + Blood FFI, stripped): $BENCH_BIN_BYTES bytes ($(numfmt --to=iec-i --suffix=B "$BENCH_BIN_BYTES"))"

echo
echo "=== RUNNING COMPARISON ==="
"$BUILD_DIR/rust_bench_target/release/plane-compare"
