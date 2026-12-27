#!/usr/bin/env bash
# Builds the Blood library, and the plain Rust version, then compares their library sizes and
# speed. Needs Blood, Rust, Clang and strip on Linux.
# With --check, run the Rust mesh tests and exercise the Blood interface without timing.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
export MESH_BUILD_DIR="$HERE/build"
export BLOOD_CPU="${BLOOD_CPU:-x86-64-v3}"
export RUSTFLAGS="-C target-cpu=$BLOOD_CPU"

mkdir -p "$MESH_BUILD_DIR"

echo "date:   $(date -u +%Y-%m-%dT%H:%M:%SZ)"
echo "cpu:    $(lscpu | sed -n 's/^Model name: *//p')"
echo "system: $(uname -srm)"
echo "blood:  $(blood --version)"
echo "rust:   $(rustc --version)"
echo "cpu target for both: $BLOOD_CPU, release builds, overflow checks on"
echo

(cd "$ROOT" && blood build atrium_mesh_cabi --release --emit cdylib \
    --emit-header "$MESH_BUILD_DIR/atrium_mesh.h" -o "$MESH_BUILD_DIR/libatrium_mesh.so")
if [[ ${1:-} == --check ]]; then
    # Check Blood's field order too. Swapping both axes preserves triangle counts.
    clang -std=c11 -fsyntax-only -I"$MESH_BUILD_DIR" -x c - <<'C'
#include <stddef.h>
#include <atrium_mesh.h>
_Static_assert(sizeof(fibrin_GridPoint) == 8, "GridPoint size");
_Static_assert(_Alignof(fibrin_GridPoint) == 4, "GridPoint alignment");
_Static_assert(offsetof(fibrin_GridPoint, x) == 0, "GridPoint.x offset");
_Static_assert(offsetof(fibrin_GridPoint, y) == 4, "GridPoint.y offset");
C
    for package in rust bench; do
        cargo test --release --manifest-path "$HERE/$package/Cargo.toml" --target-dir "$MESH_BUILD_DIR/target"
    done
    exit 0
fi
cargo build --quiet --release --manifest-path "$HERE/rust_cdylib/Cargo.toml" --target-dir "$MESH_BUILD_DIR/target"
cargo build --quiet --release --manifest-path "$HERE/bench/Cargo.toml" --target-dir "$MESH_BUILD_DIR/target"

for library in "$MESH_BUILD_DIR/libatrium_mesh.so" "$MESH_BUILD_DIR/target/release/librust_mesh.so"; do
    strip --strip-unneeded -o "$MESH_BUILD_DIR/stripped.so" "$library"
    echo "$(basename "$library"), stripped: $(stat -c %s "$MESH_BUILD_DIR/stripped.so") bytes"
done
echo
"$MESH_BUILD_DIR/target/release/mesh-bench"
