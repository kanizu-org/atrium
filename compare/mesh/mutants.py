"""Planted bugs: the same small mistake in the Blood and the plain Rust version.

Each entry is (what is wrong, Blood before, Blood after, Rust before, Rust after). A set of tests
that passes on the right code is scored by how many of these it turns red.
"""

BLOOD = "packages/fibrin/triangulate.blood"
RUST = "compare/mesh/rust/src/lib.rs"

MUTANTS = [
    (
        "rings may have two corners",
        "end - start < 3 { fail MeshError.BadRings }",
        "end - start < 2 { fail MeshError.BadRings }",
        "end < start || end - start < 3 {",
        "end < start || end - start < 2 {",
    ),
    (
        "corners after the last ring are ignored",
        "if ring_ends.len() == 0 || start != count {",
        "if ring_ends.len() == 0 || start > count {",
        "if ring_ends.is_empty() || start != count {",
        "if ring_ends.is_empty() || start > count {",
    ),
    (
        "the grid ends one step too far up",
        "p.y > MAX_GRID {",
        "p.y > MAX_GRID + 1i32 {",
        "fits(p.x) && fits(p.y))",
        "fits(p.x) && (fits(p.y) || p.y == MAX_GRID + 1))",
    ),
    (
        "two corners in one place are an edge problem",
        "            fail MeshError.DuplicatePoint\n",
        "            fail MeshError.CrossingEdges\n",
        "return Err(MeshError::DuplicatePoint);",
        "return Err(MeshError::CrossingEdges);",
    ),
    (
        "the circle test is done in floats",
        "    sum.hi.to_i64() >= 0 && (sum.hi != 0 || sum.lo != 0)\n",
        "    (ax * ax + ay * ay).to_f64() * (bx * cy - by * cx).to_f64() + (bx * bx + by * by).to_f64() * (cx * ay - cy * ax).to_f64() + (cx * cx + cy * cy).to_f64() * (ax * by - ay * bx).to_f64() > 0.0\n",
        "i128::from(x * x + y * y) * i128::from(area);\n    term(ax, ay, bx * cy - by * cx) + term(bx, by, cx * ay - cy * ax) + term(cx, cy, ax * by - ay * bx) > 0\n",
        "(x * x + y * y) as f64 * area as f64;\n    term(ax, ay, bx * cy - by * cx) + term(bx, by, cx * ay - cy * ax) + term(cx, cy, ax * by - ay * bx) > 0.0\n",
    ),
    (
        "either triangle is good enough where both fit",
        "            || right_fits && w.circle_holds(p, q, w.head(left), w.head(right))\n",
        "",
        "\n                || right_fits && self.circle_holds(p, q, self.head(left), self.head(right));",
        ";",
    ),
    (
        "edges that no longer fit stay on the left",
        "if !w.circle_holds(p, q, w.head(left), w.head(next)) { break }",
        "if w.current_job == 0 || !w.circle_holds(p, q, w.head(left), w.head(next)) { break }",
        "if !self.circle_holds(p, q, self.head(left), self.head(next)) {",
        "if self.current_job == 0 || !self.circle_holds(p, q, self.head(left), self.head(next)) {",
    ),
    (
        "a corner on another edge is walked past",
        "        if bend == 0 { fail MeshError.CrossingEdges }\n        if bend < 0",
        "        if bend < 0",
        "            if bend == 0 {\n                return Err(MeshError::CrossingEdges);\n            }\n            if bend < 0",
        "            if bend < 0",
    ),
    (
        "the edges of holes may cross each other",
        "if w.ring[e >> 1] != NO_RING { fail",
        "if w.ring[e >> 1] == 0 { fail",
        "if self.ring[e >> 1] != NO_RING {",
        "if self.ring[e >> 1] == 0 {",
    ),
    (
        "holes are filled",
        "            if ring == NO_RING {\n",
        "            if ring != 0 {\n                if ring != NO_RING { reached[ring] = true }\n",
        "                    NO_RING => waiting.push(side ^ 1),\n                    ring => reached[ring] = true,\n",
        "                    0 => reached[0] = true,\n                    ring => {\n                        waiting.push(side ^ 1);\n                        if ring != NO_RING {\n                            reached[ring] = true;\n                        }\n                    }\n",
    ),
    (
        "a hole that can't be reached is ignored",
        "    if reached.contains(false) { fail MeshError.HoleOutside }\n",
        "",
        "        if reached.contains(&false) {",
        "        if !reached[0] {",
    ),
    (
        "an outline that turns the other way is cut on the outside",
        "if w.turn(previous, corner, next) > 0 { e } else { e ^ 1 }",
        "if w.turn(previous, corner, next) != 0 { e } else { e ^ 1 }",
        "if self.turn(previous, corner, next) > 0 { e } else { e ^ 1 }",
        "if self.turn(previous, corner, next) != 0 { e } else { e ^ 1 }",
    ),
    (
        "triangles turn right",
        "b: w.corners[w.arrows[f].tail].source,\n            c: w.corners[w.arrows[g].tail].source,",
        "b: w.corners[w.arrows[g].tail].source,\n            c: w.corners[w.arrows[f].tail].source,",
        "triangles.push(Triangle { a, b, c });",
        "triangles.push(Triangle { a, b: c, c: b });",
    ),
]


def plant(source, language, index):
    """`source` with bug `index` in it."""
    entry = MUTANTS[index]
    before, after = (entry[1], entry[2]) if language == "blood" else (entry[3], entry[4])
    assert source.count(before) == 1, (entry[0], language, source.count(before))
    return source.replace(before, after)
