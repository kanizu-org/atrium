---
id: A-9
title: plasma reads and writes WKB geometry, scored against Rust and Kanizu
status: claimed
waits_on: A-8
agent: Antigravity, 2026-12-25T14:31:02Z
---

# A-9: Read and write WKB

Good for Antigravity.

## Why

Checked at `b2d75f7`: `plasma`, the formats package, has no code yet. WKB (well-known binary) is how PostGIS, GeoPackage, GDAL, Shapely and most databases hand geometry to each other, so nearly every GIS tool needs it.

It is also a good second comparison. [Label points](../../compare/label/README.md) are all arithmetic. This part is bytes, untrusted input, many small lists and nested shapes, which is where memory safety and errors matter. Kanizu has its own reader and writer in [`geometry.rs`](https://github.com/kanizu-org/kanizu/blob/a847127/crates/kanizu-core/src/geometry.rs) (`from_wkb` and `to_wkb`).

## Do

1. **Spec first:** `compare/wkb/SPEC.md`, following [`compare/README.md`](../../compare/README.md). Cover the seven simple-feature types, both byte orders, 2D and Z, M and ZM, ISO type codes and the extended flags that PostGIS uses, an SRID when there is one, and empty shapes.
2. **`packages/plasma`:** `wkb.blood` and its tests. The caller chooses ISO or extended when writing. An SRID that is read is kept and handed back, never dropped in silence.
3. **Plain Rust** of the same spec in `compare/wkb/rust`, standard library only.
4. **Score all of it** as `compare/README.md` says, and write `compare/wkb/README.md`.

Things to get right:

- Counts in the input are not to be trusted. A 9-byte input that claims 4 billion points must fail quickly and without a large allocation.
- Collections can hold collections. Limit how deep, state the limit, and test it.
- NaN coordinates mean an empty point. Keep every other value to the last bit.

## Leave alone

- WKT, GeoJSON and Shapefile. Each is a job of its own.
- Whether a shape is valid, such as rings that cross. Reading and judging are separate.

## Done when

- Files written by GEOS (through Shapely) in every type, both byte orders and both styles read back the same, and what Atrium writes reads the same in GEOS.
- Cutting a valid input short at every byte gives an error, never a trap.
- `blood test --fuzz` on random and damaged input finds no trap in 60 seconds.
- The scores, with three agent tries per language, are in `compare/wkb/README.md`.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
./compare/wkb/run.sh
```

## Ask Daniel first if

- A geometry type here would have to live in `marrow` instead, because other packages need it.
- Your app can't start fresh agents for the `write` and `change` tries. Then finish the rest and say so.
