---
id: A-38
title: marrow grows and shrinks shapes
status: claimed
waits_on: A-32
agent: Claude Code, 2026-12-26T10:43Z
---

# A-38: Grow and shrink shapes

Waits for A-32, and shares no files with the other open jobs. A-39 waits for it.

## Why

Checked at `8d05120`: `marrow` can't grow a shape by a distance, which GIS programs call a buffer. It is among the most used operations: everything within 100 m of a river, a safety strip around a pipe, a parcel less its setback, a line drawn with a width.

## Do

Work in new files `packages/marrow/buffer.blood` and `buffer_tests.blood`.

1. **`buffer_areas`** takes areas in the form of `union_areas`, a distance, a style for corners, and a grid size. It gives back a `JoinedAreas`. A distance above zero grows and one below zero shrinks.
2. **`buffer_lines`** does the same for lines, with a style for the ends: round, flat or square. A line of one point gives a circle, or a square with square ends.
3. **Corners** are round, mitred with a limit, or bevelled. For round ones the caller gives the largest distance between the arc and its chords, in the unit of the points, as `max_arc_sagitta` does elsewhere in Atrium. There is no default.

A way that holds up: grow by joining the shape with one piece for each side and each corner, through the winding that `union.blood` works with. Shrink by cutting the grown boundary out of the shape, or by growing the outside. Corners are the hard part, not the sums.

Things to get right:

- **Areas are joined first.** Two neighbours that share a side grow as one shape, and shrink as one too.
- Holes close as the shape grows, and vanish. A narrow neck breaks as it shrinks, and the shape falls into parts, or vanishes. An empty result is no error.
- Mitred corners at a sharp angle go far beyond the distance. The limit is in multiples of the distance, as in Shapely, and beyond it the corner is bevelled.
- With mitred corners, growing by a distance and shrinking by the same gives a rectangle back.
- Very short sides, sides that go back on themselves, and repeated corners are common in real data.
- Distance zero joins the areas on the grid and does nothing else.
- NaN, infinite and too large distances are errors, and so is a result with more than a stated number of corners.

## Leave alone

- `union_areas`, `difference_areas`, `intersect_areas` and their results.
- One distance for each area or side, and one-sided buffers of lines.
- Distances on the ellipsoid. Say in the doc comment that a shape in degrees gives nonsense.

## Done when

- Tests by hand cover a square, an L, a square with a hole, and a line with one bend, each with every style, grown and shrunk, and the four ways in which something vanishes or falls apart.
- For 5,000 made-up shapes and lines, the area of the difference from Shapely's `buffer` with the same style is at most the length of the result's outline times the sum of the grid size and twice the sagitta. Shapely calls every result valid. Explain the cases that are farther off, one by one.
- Every corner of a grown shape is at the distance from the original, to the grid size and the sagitta, but for mitred ones.
- `blood test --fuzz` finds no trap in 60 seconds.
- A shape with 100,000 corners, grown by 10 times its mean side: state the time, beside Shapely's.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- It takes more than 10 times as long as Shapely.
