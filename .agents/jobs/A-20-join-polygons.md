---
id: A-20
title: marrow joins many polygons into one shape
status: claimed
waits_on:
agent: Antigravity, 2026-12-26T05:01:22Z
---

# A-20: Join polygons

Good for Antigravity. It needs none of the IFC jobs, so it can run beside all of them.

## Why

Checked at `1bbca96`: the README plans polygon booleans in `marrow`, and there are none. Joining shapes, which GIS programs call dissolve or union, is one of the most used operations there is: parcels into a district, sales areas into a region, building parts into a footprint. A-22 needs it for the outlines of floors, and of rooms that are stored as meshes.

## Do

Work in new files `packages/marrow/union.blood` and `union_tests.blood`.

One public function takes any number of areas with holes, in the form that `AreaIndex.build` in `index.blood` takes them (`points`, `ring_ends`, `area_ends`), and a grid size in the unit of the points. It gives back the joined shape in the same form.

1. **Inside** an area means inside an odd number of its own rings. A place belongs to the result if it is inside at least one area.
2. **The grid.** All corners, and all points where edges cross, are moved to the nearest point of a square grid with the caller's size. There is no default. The doc comment helps to choose: 0.001 for metres is a millimetre.
3. **The result** is valid by the OGC rules: outer rings counter-clockwise, holes clockwise, every hole in the area that it belongs to, no edges that cross or lie on each other, and no corner in the middle of a straight side unless it was a corner of the input.

Things to get right:

- **Rounding is where such code breaks.** Moving a crossing to the grid bends its edges a little, and they can then cross something new. Handle that properly (the literature calls it snap rounding), and decide which side a point is on with exact whole numbers. `packages/fibrin/triangulate.blood` shows a 128-bit sum in Blood.
- **Shared and partly shared sides** are the normal case, not a rare one: neighbours whose sides have corners in different places must join without a seam.
- Shapes that only touch in a corner stay separate areas, or a hole that touches its outline in one point. Say which, and keep to it.
- Input rings may turn either way, cross themselves, repeat a corner, or lose all their area on the grid. None of that is an error.
- NaN, infinite and too large coordinates, a grid size that isn't above zero, and lists that don't fit together are errors.
- The result is the same whatever the order of the areas, with rings and areas in a stated order.
- Time grows about as `(n + k) log n` for `n` edges and `k` crossings. Don't compare every edge with every other.

## Leave alone

- Intersection, difference, growing and shrinking shapes, and closing gaps. Each can be a job of its own.
- Joining only the areas that share a value. The caller can do that by calling once per value.
- `index.blood`, `label.blood`, `lib.blood` and `README.md`. Start private helpers with `union_`, so that the jobs can't clash.
- A comparison against Rust. This job isn't scored.

## Done when

- Tests worked out by hand cover: two squares side by side, overlapping, and apart; a ring of squares that leaves a hole; one square inside another; sides that only partly meet; shapes that touch in one corner; and a hole that another area fills.
- For 10,000 made-up sets, with crossing, touching and repeated shapes, the area agrees with Shapely's `unary_union` with the same `grid_size` to within the outline's length times the grid size, and Shapely calls every result valid. Shapely may be installed in the agent's own cloud workspace for this check, and never becomes part of the repository.
- `blood test --fuzz` on random and damaged input finds no trap in 60 seconds.
- 100,000 squares that share sides become one square. State the time in the PR.
- The tests use metres, degrees and millimetres, with coordinates far from zero as map grids have them.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- Exact sums would need coordinates to be limited to less than a map grid in millimetres needs.
