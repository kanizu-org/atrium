#!/usr/bin/env bash
# Builds the Blood library, the plain Rust version and Kanizu's own code, then compares their
# library sizes and speed. Needs Blood, Rust, Clang, curl and strip on Linux.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
export LABEL_BUILD_DIR="$HERE/build"
export BLOOD_CPU="${BLOOD_CPU:-x86-64-v3}"
export RUSTFLAGS="-C target-cpu=$BLOOD_CPU"

# Kanizu's file at a fixed commit. It is read at build time and never checked in here.
KANIZU_COMMIT=a84712724212526fa7f49f9ff353ae4b9a2b6fdc
KANIZU_SHA256=67d9e1257964d4535d1e07ca55cfba4fd597e6e80f06e4e1a873ba18cbc16329
KANIZU_FILE=crates/kanizu-core/src/editing/polylabel.rs

mkdir -p "$LABEL_BUILD_DIR"
kanizu="$LABEL_BUILD_DIR/kanizu_polylabel.rs"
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

(cd "$ROOT" && blood build atrium_label_cabi --release --emit cdylib \
    --emit-header "$LABEL_BUILD_DIR/atrium_label.h" -o "$LABEL_BUILD_DIR/libatrium_label.so")
cargo build --quiet --release --manifest-path "$HERE/rust_cdylib/Cargo.toml" --target-dir "$LABEL_BUILD_DIR/target"
cargo build --quiet --release --manifest-path "$HERE/bench/Cargo.toml" --target-dir "$LABEL_BUILD_DIR/target"

for library in "$LABEL_BUILD_DIR/libatrium_label.so" "$LABEL_BUILD_DIR/target/release/librust_label.so"; do
    strip --strip-unneeded -o "$LABEL_BUILD_DIR/stripped.so" "$library"
    echo "$(basename "$library"), stripped: $(stat -c %s "$LABEL_BUILD_DIR/stripped.so") bytes"
done
echo
"$LABEL_BUILD_DIR/target/release/label-bench"
