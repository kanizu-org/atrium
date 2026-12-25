# Change: stop when a spot is good enough

Often the question isn't "where is the best spot?" but "is there room for this label?". Then the search can stop much sooner.

Add a third option, `enough`, a distance in the unit of the points:

- As soon as the best answer's distance is `enough` or more, the search stops and returns that answer. This includes the two starting points and the first row of cells.
- Infinity turns it off, and the function then behaves exactly as it does now.{default}
- `gap` keeps its meaning: no inside point is farther from the edges than `distance + gap`. When the search stops early, `gap` must still be true, so it can be above `tolerance`. It must be finite.
- An `enough` that is NaN, zero or below zero is `InvalidOptions`.
