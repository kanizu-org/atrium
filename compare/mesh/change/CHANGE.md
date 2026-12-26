# Change: loose points inside the polygon

A terrain model needs more than its border. Surveyors also measure heights at single points in between, and each of those should be a corner of the mesh.

Add `{signature}`. `spots` are more points on the same grid that belong to no ring. The function answers like `triangulate`, with these differences:

- Every spot inside the outline and outside all holes is a corner of at least one triangle. Position `points.len() + k` in a triangle means spot `k`.
- A spot outside the outline or inside a hole is left out: no triangle uses it, and it isn't an error.
- With `s` spots inside, there are exactly `n + 2h - 2 + 2s` triangles, where `n` and `h` count corners and holes as before. All four rules of the mesh hold for them, the one on Delaunay too: every triangle turns left, they cover the polygon without overlapping, every ring edge is kept, and no shared side can be flipped to get rid of a corner inside a circle.
- The errors stay in the same order and cover spots as well. A coordinate of a spot can be `CoordinateOutOfRange`. A spot in the same place as a corner or another spot is a `DuplicatePoint`, even outside the polygon. A spot exactly on an edge of a ring is `CrossingEdges`.
- `ring_ends` still ends at `points.len()`, and the wrong end is `BadRings` whatever the spots are.

With no spots, both functions do the same. 100,000 spots take a few seconds at most in an optimized build. `triangulate` itself stays as it is.
