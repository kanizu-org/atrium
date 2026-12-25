# Questions

Answer from the code alone. Use a number, one of the error names (such as `BadRings`), or `yes` or `no`.

1. How many triangles does the mesh start with, before the first corner goes in?
2. How many triangles does it hold in the end for an outline of 4 corners without holes, those outside the polygon included?
3. How many of those does `triangulate` give back?
4. After a flip, which side (0, 1 or 2) of both triangles is the new diagonal?
5. Does the order of the corners in `points` decide the order in which they go into the mesh?
6. Can a side that already belongs to a ring be flipped later on?
7. Which error comes back when a corner lies exactly on another ring's edge?
8. Which error comes back when a hole lies inside another hole?
9. A corner of the outline lies outside the grid, and two others are in the same place. Which error comes back?
10. Two sides stand in the way of an edge, and the first one can't be flipped yet. Does the code give up on that edge?
