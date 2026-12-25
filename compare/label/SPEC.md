# Spec: label point of a polygon

Every implementation in this comparison follows this page. It says what goes in, what comes out and which method to use, so that a difference in score comes from the language and not from a different job.

## What it finds

The **label point** of a polygon is the inside point farthest from any edge, also called the pole of inaccessibility. It is where the biggest circle fits, so it suits a label, a room tag or a pin, and its distance is half the width of the widest clear spot.

## Input

- `points`: the vertices of all rings, one ring after another, as `x`, `y` pairs in any plane unit.
- `ring_ends`: for each ring, the index just past its last vertex in `points`. The first ring is the outside. The others are holes.
- `tolerance`: how close to the best possible distance the answer must be, in the unit of the points.
- `max_cells`: the most cells the search may examine.

A ring may run clockwise or anticlockwise, and may or may not repeat its first vertex at the end. Its last vertex always joins back to its first. A point is **inside** when a ray from it crosses the edges of all rings an odd number of times (the even-odd rule).

## Output

- `point`: the label point.
- `distance`: how far `point` is from the nearest edge of any ring. Always above zero. A distance no larger than 1e-15 times the largest coordinate of the outer ring's bounding box is only rounding, and counts as zero.
- `gap`: no inside point is farther from the edges than `distance + gap`. It is never below zero, and never above `tolerance` unless the search stopped at `max_cells`.

## Errors

Checked in this order:

1. `InvalidOptions`: `tolerance` is not a finite number above zero, or `max_cells` is below 100.
2. `BadRings`: there are no rings, `ring_ends` does not rise at every step, its last value is not the number of points, or a ring has fewer than 3 vertices once a repeated closing vertex is left out.
3. `InvalidCoordinate`: a coordinate is NaN, infinite, or beyond ±1e100.
4. `NoInterior`: the search finished and found no point with a distance above zero.
5. `SearchLimit`: the search stopped at `max_cells` and had found no such point.

A search that stops at `max_cells` with an inside point in hand is not an error. It returns that point with its real `gap`.

## Method

A best-first search over square cells ([Mapbox's polylabel](https://github.com/mapbox/polylabel) made the idea popular).

1. The **signed distance** of a point is its distance to the nearest edge, positive inside and negative outside.
2. A **cell** is a square with a centre and half its side, `h`. Its **potential** is the signed distance of its centre plus `h * sqrt(2)`: no point in the cell can do better.
3. Take the bounding box of the outer ring. If both sides are zero, the answer is `NoInterior`. Otherwise cover it with one row of equal cells along its longer side: `n = floor(longer / shorter)`, at most 64 (64 when the shorter side is zero), each of side `longer / n`, centred on the middle of the shorter side. Rounding down makes the side at least as long as the shorter side, so the row covers the whole box.
4. Start the best answer from the better of two points: the middle of the bounding box, and the centroid of the outer ring when its area is not zero. Work the centroid out from the ring's first vertex, not from the origin, so that map coordinates in the millions keep their precision.
5. Take the open cell with the highest potential. If its potential is not more than the best distance plus `tolerance`, stop.
6. Otherwise split it into four. Each child whose centre beats the best answer becomes the best answer. Keep a child open only if its potential is more than the best distance plus `tolerance`.
7. Each signed distance worked out counts as one examined cell, the two starting points included. If a split would go past `max_cells`, stop before it.
8. `gap` is the highest potential of any cell never split, less the best distance, and at least zero.
