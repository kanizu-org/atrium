#!/usr/bin/env bash
# Times the Blood and the plain Rust version on the same maps, and compares them with GEOS. Needs
# Blood, Rust, Python with Shapely 2.2 and, for the real maps, the network. Give the names of maps
# as `data.py` knows them, or nothing for all that are used on the page.
set -euo pipefail

HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
BUILD="$HERE/build"
export BLOOD_CPU="${BLOOD_CPU:-x86-64-v3}"
export RUSTFLAGS="-C target-cpu=$BLOOD_CPU"
mkdir -p "$BUILD"

echo "date:   $(date -u +%Y-%m-%dT%H:%M:%SZ)"
echo "cpu:    $(lscpu | sed -n 's/^Model name: *//p')"
echo "blood:  $(blood --version)"
echo "rust:   $(rustc --version)"
echo "geos:   $(python3 -c 'import shapely; print(shapely.geos_version_string)')"

(cd "$ROOT" && blood build atrium_cover_show.main --release -o "$BUILD/show-blood")
cargo build --quiet --release --example show --manifest-path "$HERE/rust/Cargo.toml" --target-dir "$BUILD/target"
cp "$BUILD/target/release/examples/show" "$BUILD/show-rust"
for program in show-blood show-rust; do
    strip -o "$BUILD/stripped" "$BUILD/$program"
    echo "$program, stripped: $(stat -c %s "$BUILD/stripped") bytes"
done

for map in "${@:-parcels-2000 parcels-40000 provinces-simplified provinces urban}"; do
    for name in $map; do
        file="$BUILD/$name.txt"
        if [ ! -f "$file" ]; then
            case "$name" in
                parcels-*) python3 "$HERE/data.py" parcels "${name#parcels-}" ;;
                *) python3 "$HERE/data.py" "$name" ;;
            esac
        fi
        case "$name" in
            parcels-*) max_gap=100 ;;
            provinces-simplified) max_gap=5000 ;;
            *) max_gap="${MAX_GAP:-1000}" ;;
        esac
        python3 "$HERE/geos.py" set "$file" "$max_gap" "$BUILD/$name.set"
        echo
        echo "== $name"
        for language in rust blood; do : > "$BUILD/times-$language"; done
        for _ in 1 2 3 4 5; do
            for language in rust blood; do
                "$BUILD/show-$language" "$BUILD/$name.set" 2>> "$BUILD/times-$language" > "$BUILD/$name.$language"
            done
        done
        cmp "$BUILD/$name.rust" "$BUILD/$name.blood" && echo "both give the same result"
        for language in rust blood; do
            echo "$language, best of 5: $(sed 's/.*sets, //' "$BUILD/times-$language" | awk '{print ($2 == "ms") ? $1 / 1000 : $1}' | sort -g | head -1) s"
        done
        python3 "$HERE/geos.py" "$BUILD/$name.set" "$BUILD/$name.rust" ${SNAPS:-1 10 30 100}
    done
done
