# Spec: cut a polygon into triangles

Every implementation in this comparison follows this page. It says what goes in, what comes out and what counts as an error, so that a difference in score comes from the language and not from a different job.

## What it is

Nothing can draw a floor slab with its shafts, a lake with its islands or a roof until it is cut into triangles. Many ways of cutting work, but most leave long thin slivers that shade badly and break later steps. This part makes the *constrained Delaunay triangulation*: the one that keeps every edge of the polygon and otherwise avoids slivers as well as possible, without adding any points.

All sums on the way must be exact. Rounding here doesn't make a result slightly off. It makes programs loop forever or cut the wrong shape.

## Input

`triangulate(points, ring_ends)`:

- `points`: the corners of all rings, one after the other. A corner has two whole numbers `x` and `y`, each from -500,000,000 to 500,000,000. In millimetres that spans a thousand kilometres. A ring closes by itself: its last corner connects to its first.
- `ring_ends`: for each ring, the position in `points` just after its last corner. The first ring is the outline, and every other one is a hole. Rings may turn either way.

## Output

A list of triangles. Each is three positions in `points`. With `n` points and `h` holes there are exactly `n + 2h - 2` triangles, and:

1. **Turning left.** The corners `a`, `b`, `c` of each triangle go counter-clockwise, with `y` pointing up, and no triangle is flat.
2. **Fitting together.** The triangles cover the inside of the outline without the holes, and nothing else. They don't overlap. Two triangles that touch share a whole edge or just a corner.
3. **Keeping the edges.** Every edge of every ring is an edge of exactly one triangle.
4. **Delaunay.** For every other edge, which two triangles share, the far corner of the one does not lie inside the circle through the three corners of the other. On the circle is fine, so a square may be cut either way.

The order of the triangles, and which corner of a triangle comes first, are up to you.

## Errors

| Error | When |
|---|---|
| `BadRings` | There is no ring, a ring has fewer than 3 corners, or `ring_ends` doesn't rise and end at the number of points |
| `CoordinateOutOfRange` | A coordinate is below -500,000,000 or above 500,000,000 |
| `DuplicatePoint` | Two corners are in the same place, in the same ring or in different ones |
| `CrossingEdges` | Two edges share a point that isn't a corner of both. So edges may not cross, a corner may not lie on an edge that isn't its own, and a ring may not fold back onto itself |
| `HoleOutside` | A hole isn't inside the outline, or is inside another hole |

When several apply, the first one in this table is the answer.

No input may crash the program or keep it from finishing.

## Speed

An outline with 100,000 corners is normal for a coastline or a lake, and takes a few seconds at most in an optimized build. So does one whose corners all lie on a grid, or nearly on a line.

## Rings that touch

This isn't part of the comparison. `triangulate_touching` takes the same input and also lets a ring touch itself and other rings in corners, as the border around a piece of a map does. They must not cross there, and it doesn't check that. A triangle then names the first of the corners in one place. `DuplicatePoint` never comes from it.
