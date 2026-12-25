# Change: also find the nearest area

GPS points of trees and shops often land just outside their parcel. Let the caller ask for the nearest area when none holds the point.

Add `{signature}`. It answers like `locate`, except for a point that no area holds. That point gets the area with an edge nearest to it, if that edge is no farther away than `reach`. Otherwise it gets nothing, as before.

- Of several areas that are equally near, the lowest number wins.
- Every edge of an area counts, those of holes too, and those that are level or have no length.
- The distance to an edge is worked out like this, in 64-bit floats and in this order, so that areas that share an edge agree on it. `a` is the end with the lower `y`, or the lower `x` when both have the same `y`, and `b` is the other. An edge without length has `t = 0`.

  ```text
  dx = b.x - a.x
  dy = b.y - a.y
  t  = ((p.x - a.x) * dx + (p.y - a.y) * dy) / (dx * dx + dy * dy), then not below 0 and not above 1
  ex = p.x - (a.x + t * dx)
  ey = p.y - (a.y + t * dy)
  ```

  The edge is near enough when `ex * ex + ey * ey <= reach * reach`, and the nearest one has the smallest `ex * ex + ey * ey`.
- `reach` may be 0. When it is below 0, NaN or above 1e100, the error is the new `InvalidReach`. `InvalidWorkers` comes before it.
- A point that isn't finite is still in no area and near none.
- It may not look at every area for each point either, unless `reach` makes that necessary. Threads work as they do for `locate`, and `locate` itself stays as it is.
