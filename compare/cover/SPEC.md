# Spec: make areas fit together

Every implementation in this comparison follows this page. It says what goes in, what comes out and what counts as an error, so that a difference in score comes from the language and not from a different job.

## What it is

Parcels, zones, land cover and the rooms of a floor should cover the ground once: no overlaps, no slivers of nothing between neighbours. Drawn data rarely does. Two people draw the same border a centimetre apart, or each area is simplified on its own. This part finds every overlap and every narrow gap, and gives back areas that fit.

The hard part is rounding. All decisions are made with exact whole numbers.

## Input

All areas come in three flat lists, as for [`AreaIndex`](../join/SPEC.md):

- `points`: the corners of all rings, one after the other, as whole numbers `x` and `y` from -500,000,000 to 500,000,000. A ring closes by itself.
- `ring_ends`: for each ring, the position in `points` just after its last corner.
- `area_ends`: for each area, the position in `ring_ends` just after its last ring.

A place is **inside** an area when it is inside an odd number of its rings, whichever way they turn. Rings may cross themselves or each other, repeat corners, fold back or be flat. Hand-drawn data does all of that, and none of it is an error.

`to_grid(points, origin, cell)` turns points in floats into whole numbers: `floor((v - origin) / cell + 0.5)` for each coordinate. The caller chooses `cell`, for example 0.001 for millimetres in data in metres. There is no default.

## Method

1. **Nodes.** Every corner is a node. So is every place where two edges cross or meet, moved to the nearest whole numbers (halves go up). Around each node lies a **pixel**: the square of side 1 with the node in its middle, with its left and lower sides and without its right and upper sides. Every edge is replaced by the chain of nodes whose pixels it passes through, in the order in which it passes them. This is called snap rounding. After it, two edges meet only in nodes. It is done once: parts of edges aren't rounded again.
2. **Pieces.** The edges cut the plane into pieces. An edge that an area has an even number of times isn't a border of that area, and an edge that is a border of no area is dropped. For each piece, list the areas that it is inside of.
3. **Overlaps.** A piece inside two or more areas goes to one of them as a whole, by the caller's rule.
4. **Gaps.** A piece inside no area, and not the endless one outside, is a **gap** when the largest circle that fits in it is at most `max_gap` wide. The width is twice the distance that [`label_point`](../label/SPEC.md) finds, with a tolerance of 0.25 and 100,000 cells at most. That runs out of cells in long thin gaps, so the triangles that follow decide first: a gap is narrow when every triangle is, together with its neighbours, too thin for a circle wider than `max_gap`, and `label_point` only decides where they can't tell. A piece where it stops for another reason is wide.
   A gap is cut into triangles with `triangulate_touching`. It works like [`triangulate`](../mesh/SPEC.md) and also takes a border that touches itself in a corner. Where four or more corners lie on one circle, the cut goes to the lowest of them. The triangles are handed out from the sides inward. A side along the border that has an owner behind it offers to take its triangle. A triangle that was taken offers, for the same side of the border, to take the ones next to it. Of all offers, the one with the smallest **reach** is next: how far the farthest corner of the triangle lies from that side of the border, squared and rounded down to a whole number. When two are the same, the one is taken whose triangle is entered across the side with the lower lower end, then the one with the lower other end. Corners are ordered by `x`, then by `y`. So everyone gets the part of a gap that is close by. Handing it to one neighbour, or letting one go on along its middle, would give that one a spike.
5. **Outlines.** The pieces and triangles of each area are joined and their outline is traced.

## Functions

`cover_check(points, ring_ends, area_ends, max_gap)` gives the list of problems and changes nothing.

`cover_clean(points, ring_ends, area_ends, options)` gives areas that fit, and the list of the problems it solved. `options` holds `max_gap` and the rule for overlaps:

| Rule | An overlap goes to |
|---|---|
| `First` | the area with the lowest number |
| `Smallest` | the area with the smallest surface as it came in, and the lowest number when two are the same. Rooms drawn on top of a hall stay |
| `Largest` | the area with the largest surface as it came in, and the lowest number when two are the same |

The surface of an area is that of its pieces after step 2.

**A problem** says:

- `kind`: `Overlap` or `Gap`
- `areas`: for an overlap, the areas that the piece is inside of; for a gap, all areas that have a side along it, also one that lost that side to another area. Rising
- `double_area`: twice its surface, a whole number
- `at`: the lowest of its corners
- `given_to`: the areas that got a part of it. Rising, and empty from `cover_check`

Problems are ordered by `at`, then by `double_area`, `areas`, `kind` (overlaps first) and `given_to`.

**The areas that come out** have the form of the input, with the same numbers. An area that lost everything has no rings: its `area_ends` is the same as the one before (or 0).

- Outer rings turn counter-clockwise, with `y` pointing up, and holes clockwise. No ring meets itself. Two rings may touch in corners only.
- Each ring starts at its lowest corner. The rings of an area are ordered by their lists of corners, compared corner by corner, so a hole can come before the outline around it.
- A corner is only left out when it is no longer a node of any border. So neighbours have the same corners along the side they share.

## What to know before using it

- A gap is a gap whatever it means. A shaft or a column inside a room disappears when it is narrower than `max_gap`.
- A gap that is open at an end belongs to the outside, and stays.

## Promises

These hold for every input that isn't an error, and a program checks them:

1. Every area that comes out is valid by the OGC rules, once its holes are put into its outer rings.
2. No two of them overlap.
3. Along a shared side, both have the same corners.
4. No gap that isn't wider than `max_gap` is left between them.
5. No border is farther from some border that came in than `max_gap` plus 1.
6. A place that is inside exactly one area, and farther than 1 from every border, stays in that area.
7. Input that fits already, with corners where neighbours have theirs and no corner within a pixel of a side that it isn't on, comes back with the same rings. Cleaning a result again can still move a side by a pixel, because rounding is done once.
8. With `Smallest` and `Largest` and no two areas of the same surface, the order of the areas doesn't matter.
9. An area without rings in the output is one whose whole surface was in overlaps given to others, or that had none to begin with.

## Errors

| Error | When |
|---|---|
| `InvalidRings` | A ring with fewer than 3 points, an area without rings, or lists that don't fit: `ring_ends` must rise and end at the number of points, and `area_ends` must rise and end at the number of rings |
| `CoordinateOutOfRange` | A coordinate beyond 500,000,000 on either side of zero. From `to_grid`, also one that is NaN |
| `InvalidOption` | `max_gap` is below 0 or above 1,000,000,000. From `to_grid`, a `cell` that isn't above zero and finite, or an `origin` that isn't finite |

When several apply, the first one in this table is the answer. `to_grid` looks for points that aren't finite first, then at `cell` and `origin`, then for points out of range. Three empty lists are fine and give nothing.

No input may crash the program or keep it from finishing.

## Speed

Time grows about as `(n + k) log n` for `n` edges and `k` crossings. 40,000 parcels with 200,000 corners take a few seconds at most in an optimized build.

## Files

The same in every version: `nodes` (step 1), `faces` (steps 2 and 3), `gaps` (step 4), `outline` (step 5) and `cover` (the public functions, their types and the checks of the input).
