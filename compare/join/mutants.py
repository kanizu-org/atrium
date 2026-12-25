"""Planted bugs: the same small mistake in the Blood and the plain Rust version.

Each entry is (what is wrong, Blood before, Blood after, Rust before, Rust after). A set of tests
that passes on the right code is scored by how many of these it turns red.
"""

BLOOD = "packages/marrow/index.blood"
RUST = "compare/join/rust/src/lib.rs"

MUTANTS = [
    (
        "boxes that only touch don't count",
        "a.min_x <= b.max_x && b.min_x <= a.max_x && a.min_y <= b.max_y",
        "a.min_x < b.max_x && b.min_x <= a.max_x && a.min_y <= b.max_y",
        "self.min_x <= other.max_x\n",
        "self.min_x < other.max_x\n",
    ),
    (
        "boxes found aren't in rising order",
        "    found.sort_u64()\n",
        "",
        "        found.sort_unstable();\n",
        "",
    ),
    (
        "a box around others is as low as the last one",
        "min_y: lesser(around.min_y, b.min_y),",
        "min_y: b.min_y,",
        "            min_y: a.min_y.min(b.min_y),\n            max_x: a.max_x.max(b.max_x),",
        "            min_y: b.min_y,\n            max_x: a.max_x.max(b.max_x),",
    ),
    (
        "a box may have its minimum above its maximum",
        "        && b.min_y <= b.max_y\n",
        "",
        "            && self.min_y <= self.max_y\n",
        "",
    ),
    (
        "an infinite box is fine",
        "        && b.max_x.is_finite()\n",
        "        && !b.max_x.is_nan()\n",
        "[self.min_x, self.min_y, self.max_x, self.max_y].iter().all(|c| c.is_finite())",
        "[self.min_x, self.min_y, self.max_y].iter().all(|c| c.is_finite()) && !self.max_x.is_nan()",
    ),
    (
        "rings may have two points",
        "ends_fit(ring_ends, 3u64, points.len())",
        "ends_fit(ring_ends, 2u64, points.len())",
        "fits(ring_ends, 3, points.len())",
        "fits(ring_ends, 2, points.len())",
    ),
    (
        "left over rings are ignored",
        "|| !ends_fit(area_ends, 1u64, ring_ends.len())",
        "|| !ends_fit(area_ends, 1u64, if area_ends.is_empty() { 0u64 } else { area_ends[area_ends.len() - 1u64] })\n        || (!area_ends.is_empty() && area_ends[area_ends.len() - 1u64] > ring_ends.len())",
        "|| !fits(area_ends, 1, ring_ends.len())",
        "|| !fits(area_ends, 1, area_ends.last().copied().unwrap_or(0).min(ring_ends.len()))",
    ),
    (
        "corners may lie anywhere",
        "if !(p.x.abs() <= MAX_CORNER && p.y.abs() <= MAX_CORNER) {",
        "if p.x.is_nan() || p.y.is_nan() {",
        "if !points.iter().all(|p| p.x.abs() <= MAX_CORNER && p.y.abs() <= MAX_CORNER) {",
        "if points.iter().any(|p| p.x.is_nan() || p.y.is_nan()) {",
    ),
    (
        "rings stay open at the end",
        "            let last = points[ring_ends[ring] - 1u64]\n",
        "            let last = points[from]\n",
        "let mut last = corners[corners.len() - 1];",
        "let mut last = corners[0];",
    ),
    (
        "a point level with the lower end of an edge is missed",
        "if edge.a.y <= p.y && p.y < edge.b.y {",
        "if edge.a.y < p.y && p.y < edge.b.y {",
        "if edge.a.y <= p.y && p.y < edge.b.y {",
        "if edge.a.y < p.y && p.y < edge.b.y {",
    ),
    (
        "a point exactly on an edge to its right is inside",
        "inside = inside != (p.x < crossing_at(edge, p.y))",
        "inside = inside != (p.x <= crossing_at(edge, p.y))",
        "inside ^= p.x < edge.x_at(p.y)",
        "inside ^= p.x <= edge.x_at(p.y)",
    ),
    (
        "holes are filled",
        "inside = inside != (p.x < crossing_at(edge, p.y))",
        "inside = inside || (p.x < crossing_at(edge, p.y))",
        "inside ^= p.x < edge.x_at(p.y)",
        "inside |= p.x < edge.x_at(p.y)",
    ),
    (
        "where areas overlap, any of them wins",
        "boxes.lowest[i] >= best",
        "best != u64.MAX",
        "self.best.is_none_or(|best| lowest < best)",
        "self.best.is_none_or(|_| lowest == usize::MAX)",
    ),
    (
        "the box around an area ends at its corners",
        "let end = crossing_at(edge, edge.b.y)",
        "let end = edge.b.x",
        "let end = edge.x_at(edge.b.y);",
        "let end = edge.b.x;",
    ),
    (
        "no workers at all is fine",
        "if workers == 0u64 || workers > MAX_WORKERS {",
        "if workers > MAX_WORKERS {",
        "if workers == 0 || workers > MAX_WORKERS {",
        "if workers > MAX_WORKERS {",
    ),
    (
        "each thread's points start one too late",
        "        for p in points[from..smaller(from + CHUNK, points.len())] {\n            answers.push(locate_one(index, p))\n        }",
        "        for k in from..smaller(from + CHUNK, points.len()) {\n            let next = if from > 0u64 && k + 1u64 < points.len() { k + 1u64 } else { k }\n            answers.push(locate_one(index, points[next]))\n        }",
        "let chunks = Mutex::new(points.chunks(CHUNK).zip(found.chunks_mut(CHUNK)));",
        "let late: Vec<Point2> = (0..points.len()).map(|k| points[if k >= CHUNK && k + 1 < points.len() { k + 1 } else { k }]).collect();\n        let chunks = Mutex::new(late.chunks(CHUNK).zip(found.chunks_mut(CHUNK)));",
    ),
]


def plant(source, language, index):
    """`source` with bug `index` in it."""
    entry = MUTANTS[index]
    before, after = (entry[1], entry[2]) if language == "blood" else (entry[3], entry[4])
    assert source.count(before) == 1, (entry[0], language, source.count(before))
    return source.replace(before, after)
