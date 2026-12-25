# Questions

Answer from the code alone. Use a number, one of the error names, or yes or no.

1. How many cells are examined in all for a rectangle 4 wide and 1 high, with a tolerance of 10 and `max_cells` of 1000?
2. What `distance` comes back for that rectangle?
3. What does the function return for the points (0, 0), (1, 1), (0, 0) as one ring, with a tolerance of 0.1 and `max_cells` of 1000?
4. The outer ring of a polygon is a proper square, but one hole has a NaN coordinate and `max_cells` is 50. What does the function return?
5. A square runs from (0, 0) to (10, 10). A second ring runs from (20, 20) to (30, 30), outside the first. Does the function return an error?
6. In the ring-bounds helper, a corner variable starts as a copy of the first vertex and is then changed. Does the caller's first vertex change too?
7. If the number of examined cells went past the largest value its type holds in a release build made with this project's settings, would it wrap round to zero without a sign?
8. How many cells does the first row have for a polygon 1000 wide and 1 high?
9. The search stops at `max_cells` with a best distance of 2, and the open cell with the highest potential has 5. The highest potential of any cell dropped earlier is 3. What is `gap`?
10. Two cells have the same potential. Can the function fail or stop because of that?
