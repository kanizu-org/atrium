---
id: A-32
title: marrow cuts polygons and finds what they share
status: claimed
waits_on:
agent: Codex 2026-12-26T10:18:08Z
---

# A-32: Cut polygons, and find what they share

Shares no files with the other open jobs. A-37 waits for it.

## Why

Checked at `8d05120`: `marrow` joins areas (`union_areas` in `packages/marrow/union.blood`) and can't do the other two things that every GIS user does with them. **Difference** cuts one shape out of another: a lake out of a parcel, a stairwell out of a floor. **Intersection** finds what two shapes share: the part of a building inside a flood zone, or a map cut to a frame.

`union_areas` already has the hard parts: exact sums, snap rounding, and building valid rings. This job puts them to a second use.

## Do

Work in `packages/marrow`, with the public functions in a new file `overlay.blood` and tests in `overlay_tests.blood`.

1. **Two public functions**, `difference_areas` and `intersect_areas`. Each takes two sets of areas, A and B, both in the form that `union_areas` takes, and one grid size. Each gives back a `JoinedAreas`.
2. **What belongs to the result.** A place is in A if it is inside at least one area of A, and the same for B. Inside an area means inside an odd number of its own rings. Difference is what is in A and not in B. Intersection is what is in both.
3. **Share the machinery.** Change the private functions of `union.blood` where both need them, instead of copying them. The union's results must stay the same to the last bit.

Things to get right:

- **Round once.** Put the edges of A and B into one arrangement and snap them together. Joining A, joining B and then cutting would move corners up to three times, and leave slivers along sides that A and B share.
- **Shared sides are the normal case.** Cutting a shape by its neighbour changes nothing and leaves no line behind. Cutting a shape by itself leaves nothing.
- One side can belong to several areas of A and several of B at once, in either direction.
- What is left can touch itself in one corner. Treat that as `JoinedAreas` says.
- A or B can be empty. A without B is A joined, on the grid.
- The errors are those of `union_areas`. Say whether A or B was wrong.
- The order of the areas doesn't change the result.

## Leave alone

- The names and results of `union_areas` and `JoinedAreas`.
- Growing, shrinking, and repairing sets of areas that should fit together. Other work covers the last one, in files that start with `cover`.
- `packages/atrium`. A-37 puts this to use there.

## Done when

- Tests worked out by hand cover: a hole cut in the middle, a corner cut off, a shape cut in two, a cut along a shared side, a cut by itself, a cut through a hole, two shapes that touch in one corner, and intersections that are empty, one point or one line (both give an empty result).
- They use metres, degrees and millimetres, with coordinates far from zero as map grids have them.
- For 10,000 made-up pairs of sets on a coarse grid, where corners and sides often meet, the area of the difference from Shapely's `difference` and `intersection` with the same `grid_size` is at most the length of the outlines times the grid size. Shapely calls every result valid.
- In the same cases, difference and intersection don't overlap and together have the area of A, to the same tolerance.
- `blood test --fuzz` on random and damaged input finds no trap in 60 seconds.
- Cutting 10,000 small squares out of one large area takes at most three times as long as `union_areas` for the same edges. State both times.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- The union can't stay the same to the last bit.
