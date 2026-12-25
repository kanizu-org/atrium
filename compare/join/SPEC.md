# Spec: which area holds each point

Every implementation in this comparison follows this page. It says what goes in, what comes out and what counts as an error, so that a difference in score comes from the language and not from a different job.

## What it is

Which parcel is this tree on? Which room is this sensor in? Asked for a million points and fifty thousand areas, that needs an index, and it is easy to share between threads.

Two things are built here: an index over boxes, and on top of it an index over areas that answers for many points at once.

## Boxes

A `Box2` has `min_x`, `min_y`, `max_x` and `max_y`. It may be a single point or a line.

- `BoxIndex.build(boxes)` makes the index. The number of a box is its position in the list, counted from 0.
- `BoxIndex.search(box)` gives the numbers of all boxes that share at least one point with `box`, rising. Boxes that only touch count. A `box` that `build` wouldn't accept shares no point with anything.

## Areas

An area is an outline with any number of holes, or several of those. All areas come in three flat lists:

- `points`: the corners of all rings, one after the other. A ring closes by itself: its last corner connects to its first.
- `ring_ends`: for each ring, the position in `points` just after its last corner.
- `area_ends`: for each area, the position in `ring_ends` just after its last ring.

So two triangles as two areas are 6 points, `ring_ends = [3, 6]` and `area_ends = [1, 2]`. As one area with two rings, `area_ends = [2]`. Which way a ring turns doesn't matter, nor does which ring comes first.

- `AreaIndex.build(points, ring_ends, area_ends)` makes the index.
- `AreaIndex.locate(points, workers)` gives, for each point in order, the number of the area that holds it, or nothing. Where several areas hold it, the lowest number wins.

**Holding a point.** An area holds the point `p` when an odd number of its edges, over all its rings, cross the line that runs from `p` to the right. An edge does so when exactly one of its ends has a `y` above `p.y`, and

```text
p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x
```

where `a` is the end with the lower `y` and `b` the other. Work it out in 64-bit floats, in this order and without fused steps. Then every version gives the same answer for every point. Areas that share an edge agree on it too, so on a map without gaps or overlaps, exactly one area holds each point.

A point with a coordinate that is NaN or infinite is in no area.

## Threads

`workers` is how many threads may work on the answers at the same time. The caller decides, so `locate` never uses more than that, counting the caller's own if it works too. The answer is the same for any number.

Nothing may outlast the call: when `locate` returns, its threads are done.

## Speed

Neither `search` nor `locate` may look at every box or area for each question, unless the answer makes that necessary. Building takes no longer than sorting would: a million boxes are normal, and they can all be the same box.

## Errors

| Error | When |
|---|---|
| `InvalidBox` | A box has a coordinate that is NaN or infinite, or a minimum above its maximum |
| `InvalidRings` | A ring with fewer than 3 points, an area without rings, or lists that don't fit: `ring_ends` must rise and end at the number of points, and `area_ends` must rise and end at the number of rings |
| `InvalidCoordinate` | A corner with a coordinate that is NaN, or beyond 1e100 on either side of zero |
| `InvalidWorkers` | `workers` is 0 or above 64 |

When several apply, `InvalidRings` comes before `InvalidCoordinate`. No boxes, no areas and no points are all fine, and three empty lists make an index where nothing is found. `InvalidWorkers` is an error even when there are no points.
