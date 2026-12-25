#!/usr/bin/env python3
"""Acceptance cases for finding the area that holds each point, written out as Blood and Rust tests.

    python3 compare/join/cases.py           # writes both test files, needs numpy
    python3 compare/join/cases.py --check   # also compares the answers with Shapely

The expected answers come from the brute-force version below, which looks at every area for every
point. `--check` holds them against Shapely: every box search, and all points that aren't within a
millionth of an edge. On an edge, SPEC.md has a rule of its own.
"""
import functools
import re
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
BLOOD_TESTS = ROOT / "packages/marrow/index_acceptance_tests.blood"
RUST_TESTS = HERE / "rust/tests/acceptance.rs"
BLOOD_CHANGE_TESTS = HERE / "change/near_tests.blood"
RUST_CHANGE_TESTS = HERE / "change/near.rs"

MASK = 2**64 - 1
NONE = MASK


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


# Sixteen directions around a circle, in whole numbers, so that every corner is exact.
TURNS = [(16, 0), (15, 6), (11, 11), (6, 15), (0, 16), (-6, 15), (-11, 11), (-15, 6)]
TURNS += [(-x, -y) for x, y in TURNS]


def made_up_areas(seed, count, world, size):
    """Stars with holes, second outlines and overlaps."""
    r = Random(seed)
    points, ring_ends, area_ends = [], [], []

    def star(x, y, low, high, scale):
        for tx, ty in TURNS:
            reach = low + r.below(high - low)
            points.append((x + tx * reach / scale, y + ty * reach / scale))
        ring_ends.append(len(points))

    for i in range(count):
        x, y = r.below(world) / 8.0, r.below(world) / 8.0
        star(x, y, size, 4 * size, 64.0)
        if i % 2 == 0:
            star(x, y, 1, size, 64.0)
        if i % 3 == 0:
            star(x + size, y, size, 2 * size, 64.0)
        area_ends.append(len(ring_ends))
    return points, ring_ends, area_ends


def made_up_points(seed, count, world, corners):
    """Every eighth point is exactly the corner of an area."""
    r = Random(seed)
    points = []
    for i in range(count):
        if i % 8 == 0 and corners:
            points.append(corners[r.below(len(corners))])
        else:
            points.append((r.below(world * 8) / 64.0, r.below(world * 8) / 64.0))
    return points


def grid_map(seed, side):
    """A map without gaps: a grid with its corners pushed around, each cell cut in two."""
    r = Random(seed)
    at = [
        (100.0 * i + r.below(4096) / 64.0 + 0.1, 100.0 * j + r.below(4096) / 64.0 + 0.7)
        for j in range(side + 1)
        for i in range(side + 1)
    ]
    points, ring_ends, area_ends = [], [], []
    for j in range(side):
        for i in range(side):
            a = j * (side + 1) + i
            b, c, d = a + 1, a + side + 2, a + side + 1
            # Neighbours run along their shared edges in opposite directions.
            for ring in ([a, b, c], [a, c, d]):
                points += [at[k] for k in ring]
                ring_ends.append(len(points))
                area_ends.append(len(ring_ends))
    return points, ring_ends, area_ends


def made_up_boxes(seed, count, world):
    """Some long, some flat, some single points, and many equal ones."""
    r = Random(seed)
    boxes = []
    for i in range(count):
        x, y = r.below(world) / 4.0, r.below(world) / 4.0
        w = 0.0 if i % 5 == 0 else r.below(200) / 4.0
        h = r.below(world) / 8.0 if i % 97 == 0 else (0.0 if i % 7 == 0 else r.below(200) / 4.0)
        if i % 11 == 10:
            boxes.append(boxes[i - 10])
        else:
            boxes.append((x, y, x + w, y + h))
    return boxes


def locate(points, ring_ends, area_ends, queries):
    q = np.array(queries, dtype=float).reshape(-1, 2)
    x, y = q[:, 0], q[:, 1]
    best = np.full(len(q), -1)
    ring = first = 0
    for area, area_end in enumerate(area_ends):
        inside = np.zeros(len(q), dtype=bool)
        while ring < area_end:
            corners = points[first : ring_ends[ring]]
            for a, b in zip(corners[-1:] + corners[:-1], corners):
                if a[1] > b[1]:
                    a, b = b, a
                near = np.nonzero((a[1] <= y) & (y < b[1]))[0]
                line = (b[0] - a[0]) * (y[near] - a[1]) / ((b[1] - a[1]) or 1.0) + a[0]
                inside[near] ^= x[near] < line
            first = ring_ends[ring]
            ring += 1
        best[inside & (best < 0)] = area
    return [None if b < 0 else int(b) for b in best]


def search(boxes, area):
    b = np.array(boxes).reshape(-1, 4)
    touch = (b[:, 0] <= area[2]) & (area[0] <= b[:, 2]) & (b[:, 1] <= area[3]) & (area[1] <= b[:, 3])
    return [int(i) for i in np.nonzero(touch)[0]]


def nearest(points, ring_ends, area_ends, queries, reach):
    """What change/CHANGE.md asks for, looking at every edge for every point."""
    held = locate(points, ring_ends, area_ends, queries)
    q = np.array(queries, dtype=float).reshape(-1, 2)
    left = np.array([a is None for a in held]) & np.isfinite(q).all(axis=1)
    x, y = q[left, 0], q[left, 1]
    best = np.full(len(x), np.inf)
    who = np.full(len(x), -1)
    ring = first = 0
    for area, area_end in enumerate(area_ends):
        while ring < area_end:
            corners = points[first : ring_ends[ring]]
            for a, b in zip(corners[-1:] + corners[:-1], corners):
                a, b = sorted((a, b), key=lambda p: (p[1], p[0]))
                dx, dy = b[0] - a[0], b[1] - a[1]
                if dx == 0 and dy == 0:
                    t = np.zeros(len(x))
                else:
                    t = np.clip(((x - a[0]) * dx + (y - a[1]) * dy) / (dx * dx + dy * dy), 0.0, 1.0)
                ex, ey = x - (a[0] + t * dx), y - (a[1] + t * dy)
                apart = ex * ex + ey * ey
                closer = (apart <= reach * reach) & (apart < best)
                best[closer] = apart[closer]
                who[closer] = area
            first = ring_ends[ring]
            ring += 1
    filled = iter(who)
    return [(None if (w := int(next(filled))) < 0 else w) if out else a for a, out in zip(held, left)]


def fnv(numbers):
    h = 0xCBF29CE484222325
    for n in numbers:
        for shift in range(0, 64, 8):
            h = ((h ^ (n >> shift & 255)) * 0x100000001B3) & MASK
    return h


# (name, seed, areas, world in eighths, size, points)
MAPS = [
    ("many small areas", 11, 3000, 60000, 60, 100000),
    ("few areas that overlap a lot", 12, 40, 4000, 400, 20000),
    ("one area", 13, 1, 100, 200, 5000),
]
GRID = (21, 24, 20000)
BOXES = (31, 5000, 20000, 400)


@functools.cache
def answers():
    out = {}
    for name, seed, count, world, size, asked in MAPS:
        areas = made_up_areas(seed, count, world, size)
        queries = made_up_points(seed + 100, asked, world, areas[0])
        found = locate(*areas, queries)
        out[name] = (areas, queries, found)
    seed, side, asked = GRID
    areas = grid_map(seed, side)
    queries = made_up_points(seed + 100, asked, side * 800, areas[0])
    out["grid"] = (areas, queries, locate(*areas, queries))
    return out


# (reach, asked) on the maps "many small areas" and "grid", with points up to 200 outside of it.
NEAR = [(0.0, 20000), (3.0, 20000), (40.0, 20000), (1000.0, 2000)]


@functools.cache
def near_answers():
    seed, count, world, size = 41, 60, 4000, 60
    areas = made_up_areas(seed, count, world, size)
    out = []
    for reach, asked in NEAR:
        queries = made_up_points(seed + 100, asked, world, areas[0])
        out.append((areas, queries, reach, nearest(*areas, queries, reach)))
    return (seed, count, world, size), out


def box_answers():
    seed, count, world, asked = BOXES
    boxes = made_up_boxes(seed, count, world)
    windows = made_up_boxes(seed + 100, asked, world)
    return boxes, windows, [search(boxes, w) for w in windows]


# ---------------------------------------------------------------------------------- writing the tests

SQUARES = {
    # name: (rings of each area, queries)
    "a square with a hole": (
        [[[(0, 0), (10, 0), (10, 10), (0, 10)], [(4, 4), (6, 4), (6, 6), (4, 6)]]],
        [(1, 1), (5, 5), (5, 3), (5, 7), (11, 5), (-1, 5), (5, 11), (5, -1), (3, 5), (7, 5)],
    ),
    "corners and edges follow the rule": (
        [[[(0, 0), (10, 0), (10, 10), (0, 10)]]],
        [(0, 0), (10, 0), (10, 10), (0, 10), (0, 5), (10, 5), (5, 0), (5, 10)],
    ),
    "which way a ring turns doesn't matter": (
        [[[(0, 0), (0, 10), (10, 10), (10, 0)], [(4, 4), (6, 4), (6, 6), (4, 6)]], [[(20, 0), (30, 0), (30, 10), (20, 10)], [(24, 4), (26, 4), (26, 6), (24, 6)]]],
        [(1, 1), (5, 5), (21, 1), (25, 5)],
    ),
    "a hole may come before its outline": (
        [[[(4, 4), (6, 4), (6, 6), (4, 6)], [(0, 0), (10, 0), (10, 10), (0, 10)]]],
        [(1, 1), (5, 5), (4, 4), (6, 6)],
    ),
    "one area with two outlines and an island in a hole": (
        [[[(0, 0), (10, 0), (10, 10), (0, 10)], [(2, 2), (8, 2), (8, 8), (2, 8)], [(4, 4), (6, 4), (6, 6), (4, 6)], [(20, 0), (22, 0), (22, 10)]]],
        [(1, 1), (3, 3), (5, 5), (21.5, 1), (20.5, 5), (15, 5)],
    ),
    "the lowest number wins where areas overlap": (
        [[[(5, 0), (15, 0), (15, 10), (5, 10)]], [[(0, 0), (20, 0), (20, 20), (0, 20)]], [[(5, 0), (15, 0), (15, 10), (5, 10)]], [[(-5, -5), (50, -5), (50, 50), (-5, 50)]]],
        [(6, 1), (1, 1), (6, 15), (30, 30), (60, 0)],
    ),
    "a spike with level edges and a corner on the ray": (
        [[[(0, 0), (4, 2), (8, 0), (8, 4), (6, 4), (6, 2), (5, 4), (0, 4)]]],
        [(1, 2), (4.5, 2), (5.9, 2), (7, 2), (5, 3), (5.6, 3), (3, 1), (7, 4), (2, 4), (-1, 2), (-1, 4), (-1, 0)],
    ),
    "a ring that repeats its first corner, and one without any surface": (
        [[[(0, 0), (10, 0), (10, 10), (0, 0)]], [[(0, 20), (10, 20), (5, 20)]], [[(7, 7), (7, 7), (7, 7)]]],
        [(9, 1), (1, 9), (5, 20), (7, 7), (8, 7)],
    ),
    "rounding can put a crossing to the right of both corners of its edge": (
        [[[(-3, -6.65), (1.2, 2.35), (-20, 0)]]],
        [(1.2, 2.3499999999999996), (1.2, 2.35), (0, 0)],
    ),
    "rounding can put a crossing to the left of both corners of its edge": (
        [[[(8.58, -3.753), (-2.2, 1.72), (20, 0)]]],
        [(-2.200000000000001, 1.7199999999999998), (-2.2, 1.72), (8, 0)],
    ),
    "coordinates up to the limit": (
        [[[(-1e100, -1e100), (1e100, -1e100), (1e100, 1e100), (-1e100, 1e100)]]],
        [(0, 0), (9e99, 9e99), (1.1e100, 0), (0, -1.1e100), (1e300, 1e300)],
    ),
}


def flat(areas):
    points, ring_ends, area_ends = [], [], []
    for rings in areas:
        for ring in rings:
            points += [(float(x), float(y)) for x, y in ring]
            ring_ends.append(len(points))
        area_ends.append(len(ring_ends))
    return points, ring_ends, area_ends


def number(x, language):
    text = repr(float(x))
    if "e+" in text:
        text = text.replace("e+", "e")
    return text


def pts(points, language):
    return "[" + ", ".join(f"at({number(x, language)}, {number(y, language)})" for x, y in points) + "]"


def ints(values, language):
    return "[" + ", ".join(f"{v}u64" if language == "blood" else str(v) for v in values) + "]"


def options(values, language):
    if language == "blood":
        return "[" + ", ".join(".None" if v is None else f".Some({v}u64)" for v in values) + "]"
    return "[" + ", ".join("None" if v is None else f"Some({v})" for v in values) + "]"


def slug(name):
    return re.sub("[^a-z0-9]+", "_", name.lower().replace("'", "")).strip("_")



def write_tests():
    import tests_text as t

    found = answers()
    boxes, windows, box_found = box_answers()
    values = {}
    for name, (areas, queries, answer) in found.items():
        key = slug(name)
        values[f"{key}_digest"] = fnv([NONE if a is None else a for a in answer])
        values[f"{key}_none"] = sum(a is None for a in answer)
    values["boxes_digest"] = fnv([n for ids in box_found for n in [len(ids), *ids]])
    values["boxes_total"] = sum(map(len, box_found))
    blood, rust = [t.BLOOD_HEAD], [t.RUST_HEAD]
    for name, (areas, queries) in SQUARES.items():
        points, ring_ends, area_ends = flat(areas)
        want = locate(points, ring_ends, area_ends, queries)
        blood.append(
            f'test "{name}" {{\n    provide {{ std.tasks.PoolTasks }} {{\n        expect({pts(points, "blood")}, {ints(ring_ends, "blood")}, {ints(area_ends, "blood")},\n'
            f'            {pts(queries, "blood")},\n            {options(want, "blood")})?\n    }}\n}}\n'
        )
        rust.append(
            f'#[test]\nfn {slug(name)}() {{\n    expect(&{pts(points, "rust")}, &{ints(ring_ends, "rust")}, &{ints(area_ends, "rust")},\n'
            f'        &{pts(queries, "rust")},\n        &{options(want, "rust")});\n}}\n'
        )
    for name, seed, count, world, size, asked in MAPS:
        key = slug(name)
        d, n = values[f"{key}_digest"], values[f"{key}_none"]
        blood.append(f'test "{name}" {{\n    provide {{ std.tasks.PoolTasks }} {{\n        expect_map(made_up_areas({seed}u64, {count}u64, {world}u64, {size}u64), {seed + 100}u64, {asked}u64, {world}u64, {n}u64, {d:#x}u64)?\n    }}\n}}\n')
        rust.append(f"#[test]\nfn {key}() {{\n    expect_map(&made_up_areas({seed}, {count}, {world}, {size}), {seed + 100}, {asked}, {world}, {n}, {d:#x});\n}}\n")
    blood.append(t.fill(t.BLOOD_TAIL, values, GRID, BOXES, "blood"))
    rust.append(t.fill(t.RUST_TAIL, values, GRID, BOXES, "rust"))
    BLOOD_TESTS.write_text("\n".join(blood))
    RUST_TESTS.parent.mkdir(parents=True, exist_ok=True)
    RUST_TESTS.write_text("\n".join(rust))
    write_change_tests(t)
    print(f"wrote {sum(b.count('test ' + chr(34)) for b in blood)} Blood and {sum(r.count('#[test]') for r in rust)} Rust tests")


NEAR_SQUARES = {
    # name: (rings of each area, reach, queries)
    "near a square with a hole": (
        [[[(0, 0), (10, 0), (10, 10), (0, 10)], [(4, 4), (6, 4), (6, 6), (4, 6)]]],
        2.0,
        [(1, 1), (5, 5), (12, 5), (12.1, 5), (5, 12), (5, -2), (5, -2.1), (-2, 5), (11, 11), (11.5, 11.5), (10, 5), (3, 12), (-1, 0)],
    ),
    "near takes the nearest and then the lowest": (
        [[[(0, 0), (1, 0), (1, 1), (0, 1)]], [[(4, 0), (5, 0), (5, 1), (4, 1)]], [[(4, 0), (5, 0), (5, 1), (4, 1)]], [[(0, 5), (1, 5), (1, 6), (0, 6)]]],
        10.0,
        [(2, 0.5), (2.5, 0.5), (2.6, 0.5), (3.9, 0.5), (0.5, 3), (0.5, 2.9), (0.5, 3.1), (5, 1), (30, 30)],
    ),
    "near counts level edges, points and lines": (
        [[[(0, 0), (4, 0), (2, 0)]], [[(9, 9), (9, 9), (9, 9)]], [[(0, 20), (0, 24), (0, 22)]]],
        1.0,
        [(2, 0.5), (2, -1), (2, 1.01), (5, 0), (5.1, 0), (9, 9), (9.5, 9.5), (10, 10), (1, 23), (0, 25), (0, 22)],
    ),
    "near with no reach finds what lies on an edge": (
        [[[(0, 0), (10, 0), (10, 10), (0, 10)]]],
        0.0,
        [(10, 5), (5, 10), (10, 10), (10.001, 5), (5, 5)],
    ),
    "near with a great reach": (
        [[[(0, 0), (10, 0), (10, 10), (0, 10)]], [[(20, 0), (30, 0), (30, 10), (20, 10)]]],
        1e100,
        [(1e50, 0), (-1e50, 5), (16, 5), (14, 5), (15, 5)],
    ),
}


def write_change_tests(t):
    blood, rust = [t.BLOOD_HEAD + t.BLOOD_NEAR_HEAD], [t.RUST_HEAD + t.RUST_NEAR_HEAD]
    for name, (areas, reach, queries) in NEAR_SQUARES.items():
        points, ring_ends, area_ends = flat(areas)
        want = nearest(points, ring_ends, area_ends, queries, reach)
        blood.append(
            f'test "{name}" {{\n    provide {{ std.tasks.PoolTasks }} {{\n        expect_near({pts(points, "blood")}, {ints(ring_ends, "blood")}, {ints(area_ends, "blood")},\n'
            f'            {number(reach, "blood")}, {pts(queries, "blood")},\n            {options(want, "blood")})?\n    }}\n}}\n'
        )
        rust.append(
            f'#[test]\nfn {slug(name)}() {{\n    expect_near(&{pts(points, "rust")}, &{ints(ring_ends, "rust")}, &{ints(area_ends, "rust")},\n'
            f'        {number(reach, "rust")}, &{pts(queries, "rust")},\n        &{options(want, "rust")});\n}}\n'
        )
    (seed, count, world, size), found = near_answers()
    for i, (_, queries, reach, answer) in enumerate(found):
        digest, none = fnv([NONE if a is None else a for a in answer]), sum(a is None for a in answer)
        name = f"near on a made up map, reach {reach:g}"
        u = [f"{n}u64" for n in (seed, count, world, size, seed + 100, len(queries), world, none)]
        blood.append(
            f'test "{name}" {{\n    provide {{ std.tasks.PoolTasks }} {{\n        expect_near_map(made_up_areas({", ".join(u[:4])}), {reach}, {", ".join(u[4:])}, {digest:#x}u64)?\n    }}\n}}\n'
        )
        rust.append(
            f"#[test]\nfn {slug(name)}() {{\n    expect_near_map(&made_up_areas({seed}, {count}, {world}, {size}), {reach}, {seed + 100}, {len(queries)}, {world}, {none}, {digest:#x});\n}}\n"
        )
    blood.append(t.BLOOD_NEAR_TAIL)
    rust.append(t.RUST_NEAR_TAIL)
    BLOOD_CHANGE_TESTS.write_text("\n".join(blood))
    RUST_CHANGE_TESTS.write_text("\n".join(rust))


def check():
    import shapely

    boxes, windows, box_found = box_answers()
    tree = shapely.STRtree(shapely.box(*np.array(boxes).T))
    for window, ids in zip(windows, box_found):
        assert sorted(tree.query(shapely.box(*window), predicate="intersects").tolist()) == ids
    print(f"Shapely {shapely.__version__} agrees on {len(windows)} searches of {len(boxes)} boxes")
    for name, (areas, queries, answer) in answers().items():
        points, ring_ends, area_ends = areas
        shapes, ring, first = [], 0, 0
        for end in area_ends:
            shape = shapely.Polygon()
            while ring < end:
                # Odd-even over rings is the same as "in one but not both", ring by ring.
                one = shapely.Polygon(points[first : ring_ends[ring]])
                assert one.is_valid
                shape = shape.symmetric_difference(one)
                first = ring_ends[ring]
                ring += 1
            shapes.append(shape)
        spots = shapely.points(np.array(queries))
        theirs = np.full(len(queries), len(shapes))
        close = np.zeros(len(queries), dtype=bool)
        tree = shapely.STRtree(spots)
        for i, shape in enumerate(shapes):
            near = tree.query(shape.buffer(1.0))
            hit = shapely.contains_properly(shape, spots[near])
            theirs[near[hit]] = np.minimum(theirs[near[hit]], i)
            close[near] |= shapely.distance(shape.boundary, spots[near]) < 1e-6
        ours = np.array([len(shapes) if a is None else a for a in answer])
        assert (ours == theirs)[~close].all(), name
        print(f"  and on {int((~close).sum())} points in {len(shapes)} areas: {name} ({int(close.sum())} more lie on an edge)")
        if name == "grid":
            whole = shapely.union_all(shapes).buffer(-1e-6)
            inside = shapely.contains(whole, spots)
            assert (ours[inside] < len(shapes)).all()
    check_near(shapely)


def check_near(shapely):
    _, found = near_answers()
    for (points, ring_ends, area_ends), queries, reach, answer in found:
        lines, first, ring = [], 0, 0
        for end in area_ends:
            rings = []
            while ring < end:
                corners = points[first : ring_ends[ring]]
                rings.append(shapely.LinearRing(corners))
                first, ring = ring_ends[ring], ring + 1
            lines.append(shapely.MultiLineString(rings))
        spots = shapely.points(np.array(queries))
        held = locate(points, ring_ends, area_ends, queries)
        apart = np.array([shapely.distance(line, spots) for line in lines])
        checked = 0
        for i, (a, h) in enumerate(zip(answer, held)):
            if h is not None:
                assert a == h
                continue
            order = np.sort(apart[:, i])
            if order[1] - order[0] < 1e-9 or abs(order[0] - reach) < 1e-9 or order[0] < 1e-9:
                continue
            assert a == (int(apart[:, i].argmin()) if order[0] <= reach else None)
            checked += 1
        print(f"  and on the nearest area of {checked} points outside, within {reach:g}")


if __name__ == "__main__":
    sys.dont_write_bytecode = True
    sys.path.insert(0, str(HERE))
    write_tests()
    if "--check" in sys.argv[1:]:
        check()
