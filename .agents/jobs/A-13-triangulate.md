---
id: A-13
title: fibrin triangulates polygons with holes, scored against Rust
status: claimed
waits_on:
agent: Claude Code, 2026-12-25T21:35:00Z
---

# A-13: Triangulate polygons

## Why

Checked at `94aafad`: `fibrin`, the mesh package, has no code. Every floor slab, roof, parcel and map fill has to be cut into triangles before it can be drawn, extruded or measured in 3D.

As a comparison it is meant to be hard. Every agent has passed every test so far, so those scores can't tell the languages apart. This one needs exact arithmetic wider than 64 bits and a mesh that changes while it is being walked. Kanizu uses the `spade` crate for this and not its own code, so there is no Kanizu column.

## Do

1. **Spec first:** `compare/mesh/SPEC.md`, following [`compare/README.md`](../../compare/README.md).
2. **`packages/fibrin`:** `triangulate.blood`: a constrained Delaunay triangulation of a polygon with holes, on whole-number coordinates, with exact tests.
3. **Plain Rust** of the same spec in `compare/mesh/rust`, standard library only.
4. **Score both** as `compare/README.md` says, and write `compare/mesh/README.md`.

## Leave alone

- Adding points to improve triangle shapes.
- 3D extrusion.

## Done when

- Every result is checked for area, orientation, kept edges and the Delaunay rule, exactly.
- An outline with 100,000 vertices finishes in seconds.
- The scores, with three agent tries per language, are in `compare/mesh/README.md`.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
./compare/mesh/run.sh
```

## Ask Daniel first if

- Coordinates would have to be floating point.
