# Questions

Answer from the code alone. Use a number, one of the error names (such as `InvalidBox`), or `yes` or `no`.

1. How many boxes share one parent in the tree?
2. How many boxes, the tree's own included, does an index over 100 boxes store?
3. At most how many points does one thread take at a time?
4. `locate` is asked about 10,000 points with `workers = 8`. At most how many threads work at once?
5. How many edges are stored for one area whose only ring is the square (0, 0), (10, 0), (10, 10), (0, 10)?
6. Does that square hold the point (10, 5)?
7. Which error does a ring of 2 points give when one of them is also NaN?
8. `locate` is asked about no points at all, with `workers = 0`. Which error does it give? Write `no` if it gives none.
9. Two areas hold a point, and the one with the higher number is looked at first. Is the other one still tested against its edges?
10. Two areas hold a point, and the one with the lower number is looked at first. Is the other one still tested against its edges?
