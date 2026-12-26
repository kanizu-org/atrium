#!/usr/bin/env python3
"""Acceptance cases for cutting polygons into triangles, written out as Blood and Rust tests.

    python3 compare/mesh/cases.py           # writes both test files
    python3 compare/mesh/cases.py --check   # also tries the rules on Shapely's triangles

Where four corners lie on one circle, several answers are right. So the tests don't hold a list of
triangles. They hold the four rules of SPEC.md, checked exactly for every triangle and side.
`--check` shows that those rules accept the triangles that GEOS makes for the same polygons, and
that they refuse the same triangles with one side flipped, one left out or one turned round.
"""
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
BLOOD_TESTS = ROOT / "packages/fibrin/triangulate_acceptance_tests.blood"
RUST_TESTS = HERE / "rust/tests/acceptance.rs"
BLOOD_CHANGE_TESTS = HERE / "change/spots_tests.blood"
RUST_CHANGE_TESTS = HERE / "change/spots.rs"
MASK = 2**64 - 1
FAR = 500_000_000


class Random:
    """SplitMix64, the same as in both test files."""

    def __init__(self, seed):
        self.state = seed

    def below(self, n):
        self.state = (self.state + 0x9E3779B97F4A7C15) & MASK
        z = self.state
        z = ((z ^ (z >> 30)) * 0xBF58476D1CE4E5B9) & MASK
        z = ((z ^ (z >> 27)) * 0x94D049BB133111EB) & MASK
        return (z ^ (z >> 31)) % n


# ------------------------------------------------------------------- polygons that are always right


def ragged_strip(seed, teeth, step, high):
    """Two ragged lines from left to right, one above and one below."""
    r = Random(seed)
    left = -(teeth * step) // 2
    low = [(left + i * step + r.below(step), -1 - r.below(high)) for i in range(teeth)]
    top = [(left + i * step + r.below(step), 1 + r.below(high)) for i in range(teeth)]
    return low + top[::-1], [2 * teeth]


def plate(seed, side, cell, loose):
    """A square plate with side x side rectangular holes. `loose` = 1 puts them in a strict grid."""
    r = Random(seed)
    half = side * cell // 2
    points = [(-half - 1, -half - 1), (half + 1, -half - 1), (half + 1, half + 1), (-half - 1, half + 1)]
    ends = [4]
    for j in range(side):
        for i in range(side):
            x = i * cell - half + 1 + r.below(loose)
            y = j * cell - half + 1 + r.below(loose)
            w = cell - loose - 2 - r.below(loose)
            h = cell - loose - 2 - r.below(loose)
            points += [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
            ends.append(len(points))
    return points, ends


def spiral(turns, gap):
    """One long corridor, rolled up. Many corners share a line or a circle."""
    outer, inner = [], []
    size = 4 * turns * gap
    for k in range(turns):
        a, b = 2 * k * gap, size + 2 * gap - 2 * k * gap
        outer += [(a - (2 * gap if k else 0), a), (b, a), (b, b), (a, b)]
        inner += [(a - gap, a + gap) if k else (a + gap, a + gap), (b - gap, a + gap), (b - gap, b - gap), (a + gap, b - gap)]
    return outer + inner[::-1], [len(outer) + len(inner)]


# ----------------------------------------------------------------------------------- the four rules


def turn(a, b, c):
    return (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])


def in_circle(a, b, c, d):
    ax, ay, bx, by, cx, cy = a[0] - d[0], a[1] - d[1], b[0] - d[0], b[1] - d[1], c[0] - d[0], c[1] - d[1]
    total = (ax * ax + ay * ay) * (bx * cy - by * cx)
    total += (bx * bx + by * by) * (cx * ay - cy * ax)
    total += (cx * cx + cy * cy) * (ax * by - ay * bx)
    return total > 0


def twice_area(points, ends):
    """Of the outline without its holes."""
    total, start = 0, 0
    for i, end in enumerate(ends):
        ring = points[start:end]
        area = abs(sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(ring, ring[1:] + ring[:1])))
        total += area if i == 0 else -area
        start = end
    return total


def broken_rule(points, ends, triangles):
    """The first rule that the triangles break, or None."""
    if len(triangles) != len(points) + 2 * (len(ends) - 1) - 2:
        return "count"
    sides, area = {}, 0
    for t in triangles:
        twice = turn(*(points[k] for k in t))
        if twice <= 0:
            return "turning"
        area += twice
        for i in range(3):
            side = (t[i], t[(i + 1) % 3])
            if side in sides:
                return "overlap"
            sides[side] = t[(i + 2) % 3]
    if area != twice_area(points, ends):
        return "area"
    rings, start = set(), 0
    for end in ends:
        for i in range(start, end):
            rings.add((i, start if i + 1 == end else i + 1))
        start = end
    for a, b in rings:
        if ((a, b) in sides) == ((b, a) in sides):
            return "edge not kept"
    for (a, b), c in sides.items():
        if (a, b) in rings or (b, a) in rings:
            continue
        if (b, a) not in sides:
            return "gap"
        if in_circle(points[a], points[b], points[c], points[sides[b, a]]):
            return "not Delaunay"
    return None


# ---------------------------------------------------------------------------------------- the cases

SQUARE = [(0, 0), (10, 0), (10, 10), (0, 10)]


def rings(*parts):
    points, ends = [], []
    for part in parts:
        points += part
        ends.append(len(points))
    return points, ends


SHAPES = {
    "one triangle": [rings([(0, 0), (4, 0), (0, 3)]), rings([(0, 0), (0, 3), (4, 0)])],
    "a square and a long rectangle": [rings(SQUARE), rings([(0, 0), (1000, 0), (1000, 1), (0, 1)])],
    "an L and a U that turn either way": [
        rings([(0, 0), (20, 0), (20, 10), (10, 10), (10, 30), (0, 30)]),
        rings([(0, 0), (20, 0), (20, 10), (10, 10), (10, 30), (0, 30)][::-1]),
        rings([(0, 0), (30, 0), (30, 40), (20, 40), (20, 10), (10, 10), (10, 40), (0, 40)]),
    ],
    "corners in a row on straight edges": [
        rings([(0, 0), (1, 0), (2, 0), (5, 0), (9, 0), (10, 0), (10, 5), (10, 10), (3, 10), (0, 10), (0, 1)]),
        rings([(0, 0), (1, 0), (2, 0), (3, 0), (2, 1)]),
        rings([(0, 0), (1, 1), (2, 2), (3, 3), (3, 0)]),
    ],
    "the edges win over the Delaunay rule": [
        rings([(0, 0), (100, 0), (100, 1), (50, 2), (0, 1)]),
        rings([(0, 0), (50, 10), (100, 0), (50, 11)]),
        rings([(-100, 0), (0, -1), (100, 0), (0, 100), (0, 1)]),
    ],
    "holes that turn either way": [
        rings(SQUARE, [(4, 4), (6, 4), (6, 6), (4, 6)]),
        rings(SQUARE, [(4, 6), (6, 6), (6, 4), (4, 4)]),
        rings(SQUARE[::-1], [(1, 1), (2, 1), (1, 2)], [(8, 8), (9, 9), (9, 8)], [(4, 4), (5, 6), (6, 4)]),
        rings([(0, 0), (100, 0), (0, 100)], [(1, 1), (97, 1), (1, 97)]),
    ],
    "two holes that nearly touch": [
        rings([(0, 0), (30, 0), (30, 20), (0, 20)], [(5, 5), (14, 5), (14, 15), (5, 15)], [(15, 5), (25, 5), (25, 15), (15, 15)]),
    ],
    "corners on a circle": [
        rings([(5, 0), (4, 3), (3, 4), (0, 5), (-3, 4), (-4, 3), (-5, 0), (-4, -3), (-3, -4), (0, -5), (3, -4), (4, -3)]),
        rings([(65, 0), (63, 16), (60, 25), (56, 33), (52, 39), (39, 52), (33, 56), (25, 60), (16, 63), (0, 65), (0, 0)]),
    ],
    "as large as it gets": [
        rings([(-FAR, -FAR), (FAR, -FAR), (FAR, FAR), (-FAR, FAR)]),
        rings([(-FAR, -FAR), (FAR, -FAR), (FAR, FAR), (-FAR, FAR)], [(-FAR + 1, -FAR + 1), (FAR - 1, -FAR + 2), (FAR - 2, FAR - 1)]),
        rings([(-FAR, -FAR), (FAR, FAR - 1), (FAR, FAR), (-FAR, -FAR + 1)]),
        rings([(-FAR, -FAR), (FAR - 1, FAR), (0, 1), (-FAR + 1, -FAR + 2)][::-1]),
    ],
    "four corners near one large circle": [
        rings([(300000000, 400000000), (-400000000, 300000000), (-300000000, -400000000), (400000000, -300000000 + d)]) for d in (-1, 0, 1)
    ]
    + [rings([(480000000 + d, 140000000), (-140000000, 480000000), (-480000000, -140000000), (140000000, -480000000)]) for d in (-1, 0, 1)],
    # Three lie on the circle around (0, 0) with radius 500,000,000. The square of the distance to
    # the last one is only 1 to 18 more, and 64-bit floats get the side of the circle wrong.
    "four corners almost on one large circle": [
        rings([(140000000, 480000000), (-376096000, 329472000), (-300000000, -400000000), (500000000, -1)]),
        rings([(103193600, 489235200), (-453304320, 210986240), (-329472000, -376096000), (466407551, -180177680)]),
        rings([(329472000, 376096000), (-500000000, 0), (-268800000, -421600000), (497367440, -51240898)]),
        rings([(176000000, 468000000), (-400000000, 300000000), (-140000000, -480000000), (500000000, -3)]),
        rings([(140000000, 480000000), (-421600000, 268800000), (-300000000, -400000000), (493640700, -79491253)]),
        rings([(300000000, 400000000), (-440771584, 236051712), (0, -500000000), (499992063, -2817257)]),
        rings([(37920000, 498560000), (-489235200, 103193600), (-329472000, -376096000), (499479423, -22810217)]),
    ],
}

BIG = {
    "a small ragged strip": ("ragged_strip", (1, 40, 10, 60)),
    "a ragged strip as wide as the grid": ("ragged_strip", (2, 1000, 1000000, 400000000)),
    "a nearly flat strip": ("ragged_strip", (3, 2000, 400, 2)),
    "a coastline with 100,000 corners": ("ragged_strip", (4, 50000, 2000, 3000000)),
    "a plate with holes here and there": ("plate", (5, 30, 1000, 200)),
    "a plate with holes in a strict grid": ("plate", (6, 40, 20, 1)),
    "a small spiral": ("spiral", (3, 5)),
    "a long spiral": ("spiral", (300, 7)),
}

H = [(4, 4), (6, 4), (6, 6), (4, 6)]
ERRORS = {
    "BadRings": [
        ([], []), ([], [0]), (SQUARE, []), (SQUARE, [3]), (SQUARE, [5]), (SQUARE, [2, 4]), (SQUARE[:2], [2]),
        (SQUARE + H, [4, 4, 8]), (SQUARE + H, [8, 4]), (SQUARE + H, [4]), (SQUARE + H, [0, 4, 8]), (SQUARE + H, [MASK, 8]),
        # Also when something else is wrong.
        ([(0, 0), (0, 0)], [2]), ([(FAR + 1, 0), (0, 0), (5, 5)], [2]),
    ],
    "CoordinateOutOfRange": [
        ([(FAR + 1, 0), (0, 5), (0, 0)], [3]), ([(0, 0), (-FAR - 1, 0), (0, 5)], [3]), ([(0, 0), (5, 0), (0, FAR + 1)], [3]),
        ([(0, 0), (5, 0), (0, -FAR - 1)], [3]), ([(2**31 - 1, 2**31 - 1), (-(2**31), -(2**31)), (0, 5)], [3]),
        ([(FAR + 1, 0), (FAR + 1, 0), (0, 0)], [3]),
    ],
    "DuplicatePoint": [
        ([(0, 0), (10, 0), (10, 10), (0, 0)], [4]), ([(0, 0), (0, 0), (0, 0)], [3]),
        ([(0, 0), (10, 0), (5, 5), (10, 10), (0, 10), (5, 5)], [6]), rings(SQUARE, [(0, 0), (5, 1), (5, 5)]),
        rings(SQUARE, H, [(6, 6), (8, 7), (7, 8)]), ([(0, 0), (10, 10), (10, 0), (0, 10), (0, 0)], [5]),
        (SQUARE + SQUARE, [4, 8]),
    ],
    "CrossingEdges": [
        ([(0, 0), (10, 10), (10, 0), (0, 10)], [4]),
        ([(0, 0), (10, 0), (5, 0)], [3]), ([(0, 0), (5, 5), (9, 9), (2, 2)], [4]),
        ([(0, 0), (10, 0), (10, 10), (5, 0), (0, 10)], [5]), ([(0, 0), (10, 0), (10, 10), (5, -1), (0, 10)], [5]),
        ([(0, 0), (10, 0), (15, 0), (12, 0), (12, 8)], [5]),
        rings(SQUARE, [(5, 5), (15, 5), (5, 8)]), rings(SQUARE, [(5, 0), (6, 3), (4, 3)]), rings(SQUARE, [(5, 5), (10, 6), (5, 8)]),
        rings(SQUARE, H, [(5, 5), (8, 5), (8, 8)]), rings(SQUARE, H, [(5, 6), (7, 8), (3, 8)]),
        rings(SQUARE, [(-5, 3), (15, 3), (15, 6), (-5, 6)]), rings(SQUARE, [(2, 0), (8, 0), (5, 5)]),
        ([(-FAR, -FAR), (FAR, FAR - 1), (FAR, FAR), (0, -1)], [4]),
        ([(-FAR, -FAR), (FAR, FAR), (FAR, -FAR), (-FAR, FAR)], [4]),
        # The corner on the edge is behind others that are close to it.
        ([(0, 0), (100, 0), (100, 40), (50, 0), (10, 1), (-20, 30), (-20, -30), (10, -1)], [8]),
        ([(100, 0), (0, 0), (10, 1), (50, 0), (100, 40), (140, 40), (140, -30), (10, -1)], [8]),
        # Also when a hole is outside too.
        rings(SQUARE, [(20, 20), (30, 30), (30, 20), (20, 30)]),
    ],
    "HoleOutside": [
        rings(SQUARE, [(20, 0), (30, 0), (30, 10)]), rings(H, SQUARE), rings(SQUARE, [(1, 1), (9, 1), (9, 9), (1, 9)], H),
        rings(SQUARE, H, [(1, 1), (9, 1), (9, 9), (1, 9)]), rings(SQUARE, [(-1, -1), (11, -1), (11, 11), (-1, 11)]),
        rings([(0, 0), (30, 0), (30, 40), (20, 40), (20, 10), (10, 10), (10, 40), (0, 40)], [(12, 20), (18, 20), (15, 30)]),
        rings(SQUARE, H, [(20, 0), (30, 0), (30, 10)]),
    ],
}

RING = [(1, 1), (9, 1), (9, 9), (1, 9)]
SPOTS = {
    # name: [(points, ring_ends, spots, which of them lie inside)]
    "no loose points at all": [(*rings(SQUARE), [], []), (*rings(SQUARE, H), [], [])],
    "loose points inside": [
        (*rings(SQUARE), [(5, 5)], [True]), (*rings(SQUARE), [(1, 1), (2, 2), (3, 3), (9, 9), (1, 9)], [True] * 5),
        (*rings([(0, 0), (1000, 0), (0, 1000)]), [(499, 500), (1, 1), (998, 1), (1, 998), (333, 333)], [True] * 5),
        (*rings([(-FAR, -FAR), (FAR, -FAR), (FAR, FAR), (-FAR, FAR)]), [(FAR - 1, FAR - 1), (0, 1 - FAR), (0, 0)], [True] * 3),
    ],
    "loose points outside are left out": [
        (*rings(SQUARE), [(20, 5), (5, 5), (-1, -1), (11, 10), (10, 11)], [False, True, False, False, False]),
        (*rings([(0, 0), (30, 0), (30, 40), (20, 40), (20, 10), (10, 10), (10, 40), (0, 40)]), [(15, 20), (15, 5), (15, 11)], [False, True, False]),
        (*rings(SQUARE), [(FAR, FAR), (-FAR, FAR), (FAR, -FAR), (-FAR, -FAR)], [False] * 4),
    ],
    "loose points in a hole are left out": [
        (*rings(SQUARE, H), [(5, 5), (3, 3), (7, 5)], [False, True, True]), (*rings(SQUARE, RING), [(2, 2), (5, 5), (8, 7)], [False] * 3),
        (*rings(SQUARE[::-1], RING[::-1]), [(2, 2), (5, 5), (8, 7)], [False] * 3),
    ],
    "a loose point in line with an edge": [
        (*rings([(0, 0), (30, 0), (30, 40), (20, 40), (20, 10), (10, 10), (10, 40), (0, 40)]), [(5, 10), (25, 10), (15, 40), (10, 5)], [True, True, False, True]),
    ],
}
SPOT_ERRORS = {
    "errors that only a loose point has": [
        (*rings(SQUARE), [(FAR + 1, 0)], "CoordinateOutOfRange"), (*rings(SQUARE), [(5, 5), (0, -FAR - 1)], "CoordinateOutOfRange"),
        (*rings(SQUARE), [(0, 0)], "DuplicatePoint"), (*rings(SQUARE), [(5, 5), (6, 6), (5, 5)], "DuplicatePoint"), (*rings(SQUARE), [(20, 5), (20, 5)], "DuplicatePoint"),
        (*rings(SQUARE, H), [(6, 6)], "DuplicatePoint"), (*rings(SQUARE), [(5, 0)], "CrossingEdges"), (*rings(SQUARE, H), [(1, 1), (4, 5)], "CrossingEdges"),
        (*rings([(0, 0), (100, 50), (0, 100)]), [(50, 25)], "CrossingEdges"),
    ],
    "the order of errors holds for loose points too": [
        (SQUARE, [3], [(FAR + 1, 0)], "BadRings"), (SQUARE, [5], [(5, 5)], "BadRings"), ([], [], [(5, 5), (6, 6), (7, 8)], "BadRings"), (SQUARE[:3], [4], [(5, 5)], "BadRings"),
        (*rings(SQUARE), [(5, 5), (5, 5), (FAR + 1, 0)], "CoordinateOutOfRange"), (*rings(SQUARE), [(5, 0), (5, 0)], "DuplicatePoint"),
        (*rings(SQUARE, [(20, 0), (30, 0), (30, 10)]), [(5, 0)], "CrossingEdges"), (*rings(SQUARE, [(20, 0), (30, 0), (30, 10)]), [(5, 5)], "HoleOutside"),
    ],
}


# ---------------------------------------------------------------------------------- writing the tests


def write_tests():
    import tests_text as t

    blood, rust = [t.BLOOD_HEAD], [t.RUST_HEAD]
    pts = lambda points: "[" + ", ".join(f"at({x}, {y})" for x, y in points) + "]"
    b_ints = lambda values: "[" + ", ".join(f"{v}u64" for v in values) + "]"
    r_ints = lambda values: "[" + ", ".join("usize::MAX" if v == MASK else str(v) for v in values) + "]"

    def test(name, b_lines, r_lines):
        slug = "".join(c if c.isalnum() else "_" for c in name.lower()).strip("_").replace("__", "_").replace("__", "_")
        blood.append(f'test "{name}" {{\n' + "".join(f"    {line}\n" for line in b_lines) + "}\n")
        rust.append(f"#[test]\nfn {slug}() {{\n" + "".join(f"    {line}\n" for line in r_lines) + "}\n")

    for name, shapes in SHAPES.items():
        test(
            name,
            [f"expect_mesh({pts(points)}, {b_ints(ends)})" for points, ends in shapes],
            [f"expect_mesh(&{pts(points)}, &{r_ints(ends)});" for points, ends in shapes],
        )
    for name, (maker, args) in BIG.items():
        b_args = ", ".join(f"{a}u64" for a in args)
        test(
            name,
            [f"let shape = {maker}({b_args})", "expect_mesh(shape.points, shape.ends)"],
            [f"let (points, ends) = {maker}({', '.join(map(str, args))});", "expect_mesh(&points, &ends);"],
        )
    names = {"BadRings": "rings that don't fit", "CoordinateOutOfRange": "corners off the grid", "DuplicatePoint": "two corners in one place"}
    names |= {"CrossingEdges": "edges that cross, touch or fold back", "HoleOutside": "holes that aren't inside"}
    for error, shapes in ERRORS.items():
        test(
            names[error],
            [f"expect_error({pts(points)}, {b_ints(ends)}, .{error})" for points, ends in shapes],
            [f"expect_error(&{pts(points)}, &{r_ints(ends)}, MeshError::{error});" for points, ends in shapes],
        )
    blood.append(t.BLOOD_TAIL)
    rust.append(t.RUST_TAIL)
    save(blood, BLOOD_TESTS, rust, RUST_TESTS)

    blood, rust = [t.BLOOD_HEAD + t.BLOOD_SPOTS_HEAD], [t.RUST_HEAD + t.RUST_SPOTS_HEAD]
    for name, shapes in SPOTS.items():
        words = [["true" if u else "false" for u in used] for *_, used in shapes]
        test(
            name,
            [f"expect_spots({pts(p)}, {b_ints(e)}, {pts(s)}, [{', '.join(w)}])" for (p, e, s, _), w in zip(shapes, words)],
            [f"expect_spots(&{pts(p)}, &{r_ints(e)}, &{pts(s)}, &[{', '.join(w)}]);" for (p, e, s, _), w in zip(shapes, words)],
        )
    for name, shapes in SPOT_ERRORS.items():
        test(
            name,
            [f"expect_spots_error({pts(p)}, {b_ints(e)}, {pts(s)}, .{error})" for p, e, s, error in shapes],
            [f"expect_spots_error(&{pts(p)}, &{r_ints(e)}, &{pts(s)}, MeshError::{error});" for p, e, s, error in shapes],
        )
    blood.append(t.BLOOD_SPOTS_TAIL)
    rust.append(t.RUST_SPOTS_TAIL)
    save(blood, BLOOD_CHANGE_TESTS, rust, RUST_CHANGE_TESTS)


def save(blood, blood_file, rust, rust_file):
    blood_file.write_text("\n".join(blood))
    rust_file.write_text("\n".join(rust))
    print(f"wrote {sum(b.count('test ' + chr(34)) for b in blood)} Blood and {sum(r.count('#[test]') for r in rust)} Rust tests")


# ----------------------------------------------------------------------------- the check with Shapely


def all_shapes():
    for name, shapes in SHAPES.items():
        for i, shape in enumerate(shapes):
            yield f"{name} {i}", shape
    for name, (maker, args) in BIG.items():
        yield name, globals()[maker](*args)


def check():
    import shapely

    print(f"Shapely {shapely.__version__}, GEOS {shapely.geos_version_string}")
    total = refused = 0
    for name, (points, ends) in all_shapes():
        parts = [points[a:b] for a, b in zip([0, *ends], ends)]
        shape = shapely.Polygon(parts[0], parts[1:])
        assert shape.is_valid, name
        assert abs(shape.area * 2 - twice_area(points, ends)) <= 1e-9 * (shape.length**2), name
        if len(points) > 5000:
            continue
        number = {p: i for i, p in enumerate(points)}
        triangles = []
        for t in shapely.get_parts(shapely.constrained_delaunay_triangles(shape)):
            corners = [number[int(x), int(y)] for x, y in shapely.get_coordinates(t)[:3]]
            if turn(*(points[k] for k in corners)) < 0:
                corners.reverse()
            triangles.append(tuple(corners))
        broken = broken_rule(points, ends, triangles)
        if broken:
            # GEOS isn't exact and gives up after a number of flips, so this rule alone may differ.
            assert broken == "not Delaunay", (name, broken)
            print(f"  its triangles keep every rule but the last: {name}")
            continue
        total += 1
        spoiled = [triangles[1:], [triangles[0][::-1], *triangles[1:]]]
        if len(triangles) > 1:
            spoiled.append([*triangles[1:], triangles[-1]])
        sides = {(t[i], t[(i + 1) % 3]): t for t in triangles for i in range(3)}
        for (a, b), t in sides.items():
            if (b, a) in sides:
                u = sides[b, a]
                c, d = next(k for k in t if k not in (a, b)), next(k for k in u if k not in (a, b))
                if turn(points[a], points[d], points[c]) > 0 and turn(points[d], points[b], points[c]) > 0:
                    spare = [x for x in triangles if x not in (t, u)] + [(a, d, c), (d, b, c)]
                    same = not in_circle(points[a], points[d], points[c], points[b])
                    if not same:
                        spoiled.append(spare)
                        break
        for bad in spoiled:
            assert broken_rule(points, ends, bad), name
            refused += 1
    print(f"the rules accept its triangles for {total} shapes, and refuse {refused} spoiled sets")
    touching = 0
    for error, shapes in ERRORS.items():
        for points, ends in shapes:
            if error in ("BadRings", "CoordinateOutOfRange"):
                continue
            parts = [points[a:b] for a, b in zip([0, *ends], ends)]
            made = shapely.Polygon(parts[0], parts[1:])
            # Shapely allows a hole that touches at a single corner, which SPEC.md doesn't.
            # And it can't know that a ring shouldn't repeat its first corner.
            if made.is_valid and error == "DuplicatePoint":
                assert points[0] == points[-1] or len(ends) > 1, points
            elif made.is_valid:
                rest = [shapely.LinearRing(part) for part in parts]
                assert any(a.intersects(b) for i, a in enumerate(rest) for b in rest[:i]), (error, points)
                touching += 1
    print(f"Shapely calls the polygons with errors wrong too, but for {touching} where rings touch at one corner and those that repeat a corner")


if __name__ == "__main__":
    sys.dont_write_bytecode = True
    sys.path.insert(0, str(HERE))
    write_tests()
    if "--check" in sys.argv[1:]:
        check()
