"""Planted bugs: the same small mistake in the Blood and the plain Rust version.

Each entry is (what is wrong, Blood before, Blood after, Rust before, Rust after). A set of tests
that passes on the right code is scored by how many of these it turns red.
"""

BLOOD = "packages/marrow/label.blood"
RUST = "compare/label/rust/src/lib.rs"

MUTANTS = [
    (
        "holes are ignored",
        "let start: u64 = 0u64\n    for end in ring_ends {\n        let ring",
        "let start: u64 = 0u64\n    for end in ring_ends[0u64..1u64] {\n        let ring",
        "let mut start = 0;\n    for &end in ring_ends {\n        let ring",
        "let mut start = 0;\n    for &end in &ring_ends[..1] {\n        let ring",
    ),
    (
        "the edge from the last vertex to the first is missing",
        "let a = ring[ring.len() - 1u64]\n        for b in ring {\n            let ex",
        "let a = ring[0u64]\n        for b in ring {\n            let ex",
        "let mut a = ring[ring.len() - 1];\n        for &b in ring {\n            let ex",
        "let mut a = ring[0];\n        for &b in ring {\n            let ex",
    ),
    ("a ring of two points is accepted", "count < 3u64", "count < 2u64", "count < 3", "count < 2"),
    (
        "a repeated closing vertex is counted",
        "count = count - 1u64",
        "count = count - 0u64",
        "count -= 1",
        "count -= 0",
    ),
    (
        "a cell's potential leaves out its corners",
        "distance + half * SQRT_2",
        "distance + half",
        "distance + half * SQRT_2",
        "distance + half",
    ),
    (
        "edges go on past their second end",
        "else if along > 1.0 { 1.0 } else { along }",
        "else { along }",
        ".clamp(0.0, 1.0)",
        ".max(0.0)",
    ),
    (
        "the search stops at ten times the tolerance",
        "if cell.potential <= best.distance + options.tolerance",
        "if cell.potential <= best.distance + 10.0 * options.tolerance",
        "if cell.potential <= best.distance + options.tolerance",
        "if cell.potential <= best.distance + 10.0 * options.tolerance",
    ),
    ("stopping early is reported as no interior", "stopped = true", "stopped = false", "stopped = true", "stopped = false"),
    (
        "the gap is always zero",
        "(left_out - best.distance).max(0.0)",
        "0.0",
        "(left_out - best.distance).max(0.0)",
        "0.0",
    ),
    (
        "the first cells leave strips of the box uncovered",
        "(longer / shorter).floor()",
        "(longer / shorter).ceil()",
        "(longer / shorter).floor()",
        "(longer / shorter).ceil()",
    ),
    (
        "the first cells run along the shorter side",
        "if width >= height",
        "if width < height",
        "if width >= height",
        "if width < height",
    ),
    (
        "a bad y coordinate is accepted",
        "p.x.abs() <= MAX_COORDINATE && p.y.abs() <= MAX_COORDINATE",
        "p.x.abs() <= MAX_COORDINATE && p.x.abs() <= MAX_COORDINATE",
        "p.x.abs() <= MAX_COORDINATE && p.y.abs() <= MAX_COORDINATE",
        "p.x.abs() <= MAX_COORDINATE && p.x.abs() <= MAX_COORDINATE",
    ),
    (
        "max_cells of exactly 100 is refused",
        "options.max_cells < MIN_CELL_LIMIT",
        "options.max_cells <= MIN_CELL_LIMIT",
        "options.max_cells < MIN_CELL_LIMIT",
        "options.max_cells <= MIN_CELL_LIMIT",
    ),
]


def plant(source, language, index):
    """`source` with bug `index` in it."""
    entry = MUTANTS[index]
    before, after = (entry[1], entry[2]) if language == "blood" else (entry[3], entry[4])
    assert source.count(before) == 1, (entry[0], language, source.count(before))
    return source.replace(before, after)
