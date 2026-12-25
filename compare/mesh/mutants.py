"""Planted bugs: the same small mistake in the Blood and the plain Rust version.

Each entry is (what is wrong, Blood before, Blood after, Rust before, Rust after). A set of tests
that passes on the right code is scored by how many of these it turns red.
"""

BLOOD = "packages/fibrin/triangulate.blood"
RUST = "compare/mesh/rust/src/lib.rs"

MUTANTS = [
    (
        "rings may have two corners",
        "end - start < 3u64",
        "end - start < 2u64",
        "end - start < 3 {",
        "end - start < 2 {",
    ),
    (
        "corners after the last ring are ignored",
        "if start == 0u64 || start != points.len() || start > MOST_CORNERS {",
        "if start == 0u64 || start > points.len() || start > MOST_CORNERS {",
        "if start == 0 || start != points.len() || start > (1 << 30) {",
        "if start == 0 || start > points.len() || start > (1 << 30) {",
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
        "    high > 0i64 || (high == 0i64 && sum.low > 0u64)\n",
        "    (ax * ax + ay * ay).to_f64() * (bx * cy - by * cx).to_f64() + (bx * bx + by * by).to_f64() * (cx * ay - cy * ax).to_f64() + (cx * cx + cy * cy).to_f64() * (ax * by - ay * bx).to_f64() > 0.0\n",
        "    let term = |x: i64, y: i64, area: i64| i128::from(x * x + y * y) * i128::from(area);\n    term(ax, ay, bx * cy - by * cx) + term(bx, by, cx * ay - cy * ax) + term(cx, cy, ax * by - ay * bx) > 0\n",
        "    let term = |x: i64, y: i64, area: i64| (x * x + y * y) as f64 * area as f64;\n    term(ax, ay, bx * cy - by * cx) + term(bx, by, cx * ay - cy * ax) + term(cx, cy, ax * by - ay * bx) > 0.0\n",
    ),
    (
        "the triangles aren't made Delaunay again after the edges are in",
        "    make_delaunay(mut mesh)\n    inside",
        "    inside",
        "    mesh.make_delaunay();\n    mesh.inside()",
        "    mesh.inside()",
    ),
    (
        "edges of rings are flipped like any other",
        "if other == NONE || mesh.cells[cell].ring[side] != NONE {",
        "if other == NONE {",
        "if other == NONE || here.ring[side] != NONE {",
        "if other == NONE {",
    ),
    (
        "a corner on another edge is walked past",
        "        if turn == 0i64 {\n            fail MeshError.CrossingEdges\n        }\n",
        "",
        "                if turn == 0 {\n                    return Err(MeshError::CrossingEdges);\n                }\n",
        "",
    ),
    (
        "the edges of holes may cross each other",
        "        if here.ring[side] != NONE {\n            fail",
        "        if here.ring[side] == 0u32 {\n            fail",
        "                if here.ring[side] != NONE {\n                    return",
        "                if here.ring[side] == 0 {\n                    return",
    ),
    (
        "a hole inside a hole is filled",
        "    if place == Place.Hole(ring) {\n",
        "    if place is .Hole(_) {\n",
        "(Place::Hole(own), ring) if ring == own => Place::Inside,",
        "(Place::Hole(_), _) => Place::Inside,",
    ),
    (
        "holes are filled",
        "return if ring == 0u32 { .Outside } else { .Hole(ring) }",
        "return if ring == 0u32 { .Outside } else { .Inside }",
        "(Place::Inside, ring) => Place::Hole(ring),",
        "(Place::Inside, _) => Place::Inside,",
    ),
    (
        "a hole outside of the outline is an edge problem",
        "    fail MeshError.HoleOutside\n",
        "    fail MeshError.CrossingEdges\n",
        "_ => return Err(MeshError::HoleOutside),",
        "_ => return Err(MeshError::CrossingEdges),",
    ),
    (
        "triangles turn right",
        "b: corners[1u64].to_u64(), c: corners[2u64].to_u64() })",
        "b: corners[2u64].to_u64(), c: corners[1u64].to_u64() })",
        "found.push(Triangle { a, b, c });",
        "found.push(Triangle { a, b: c, c: b });",
    ),
]


def plant(source, language, index):
    """`source` with bug `index` in it."""
    entry = MUTANTS[index]
    before, after = (entry[1], entry[2]) if language == "blood" else (entry[3], entry[4])
    assert source.count(before) == 1, (entry[0], language, source.count(before))
    return source.replace(before, after)
