#!/usr/bin/env python3
"""Acceptance cases for SPEC.md: checks them against GEOS and writes them as Blood and Rust tests.

    python3 compare/label/cases.py           # rewrite both test files from the cases below
    python3 compare/label/cases.py --check   # also compare every expected distance with GEOS

`--check` needs shapely 2.x (`python3 -m pip install shapely`). All shapes are made up.
"""
import math
import random
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
BLOOD_TESTS = HERE.parent.parent / "packages/marrow/label_acceptance_tests.blood"
RUST_TESTS = HERE / "rust/tests/acceptance.rs"
NAN, INF = math.nan, math.inf


def rect(x0, y0, x1, y1):
    return [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]


def move(ring, dx, dy, k=1.0):
    return [(x * k + dx, y * k + dy) for x, y in ring]


def ngon(n, r):
    return [(r * math.cos(2 * math.pi * i / n), r * math.sin(2 * math.pi * i / n)) for i in range(n)]


def star(seed, n, low, high):
    rng = random.Random(seed)
    out = []
    for i in range(n):
        r = rng.uniform(low, high)
        a = 2 * math.pi * i / n
        out.append((round(r * math.cos(a), 3), round(r * math.sin(a), 3)))
    return out


L_SHAPE = [(0, 0), (10, 0), (10, 4), (4, 4), (4, 10), (0, 10)]
# Biggest circle in an L with arms 4 wide: it touches both outer walls and the inner corner.
L_BEST = 4 * math.sqrt(2) / (1 + math.sqrt(2))
U_SHAPE = [(0, 0), (30, 0), (30, 20), (22, 20), (22, 6), (8, 6), (8, 20), (0, 20)]
COLUMNS = [rect(x - 0.4, y - 0.4, x + 0.4, y + 0.4) for x in (6, 12, 18) for y in (5, 11)]
THIN_L = [(0, 0), (1000, 0), (1000, 1e-6), (1e-6, 1e-6), (1e-6, 1000), (0, 1000)]


def ok(name, rings, best, tol, cells=100000):
    return dict(name=name, rings=rings, best=best, tol=tol, cells=cells, error=None)


def bad(name, rings, error, tol=0.01, cells=100000, ends=None):
    return dict(name=name, rings=rings, best=None, tol=tol, cells=cells, error=error, ends=ends)


# `best` is the exact distance where the shape has a simple one, and None to take it from GEOS.
CASES = [
    ok("square", [rect(0, 0, 1, 1)], 0.5, 0.001),
    ok("square with a repeated closing vertex", [rect(0, 0, 1, 1) + [(0, 0)]], 0.5, 0.001),
    ok("clockwise square", [rect(0, 0, 1, 1)[::-1]], 0.5, 0.001),
    ok("rectangle on negative coordinates", [rect(-30, -8, -10, -2)], 3.0, 0.001),
    ok("right triangle", [[(0, 0), (3, 0), (0, 4)]], 1.0, 0.0001),
    ok("L-shaped room", [L_SHAPE], L_BEST, 0.001),
    ok("L-shaped room in millimetres", [move(L_SHAPE, 0, 0, 1000.0)], L_BEST * 1000, 1.0),
    ok("L-shaped room at map coordinates", [move(L_SHAPE, 501234.5, 4649776.25)], L_BEST, 0.001),
    ok("U-shaped floor whose centroid is in the gap", [U_SHAPE], None, 0.001),
    ok("square with a square courtyard", [rect(0, 0, 10, 10), rect(4, 4, 6, 6)], None, 0.001),
    ok("courtyard off to one side", [rect(0, 0, 20, 10), rect(1, 2, 7, 8)], None, 0.001),
    ok("hall with six columns", [rect(0, 0, 24, 16)] + COLUMNS, None, 0.001),
    ok("frame with one thick wall, almost square", [rect(0, 0, 10.1, 10), rect(0.1, 0.1, 10, 9)], 0.5, 0.05),
    ok("ring corridor wider on one side", [rect(0, 0, 25, 10), rect(1, 3, 24, 9)], 1.5, 0.05),
    ok("corridor with a room at the end", [[(0, 0), (20, 0), (20, 5), (15, 5), (15, 2), (0, 2)]], 2.5, 0.001),
    ok("long corridor", [rect(0, 0, 100, 2)], 1.0, 0.01),
    ok("corridor longer than 64 squares, up the y axis", [rect(0, 0, 2, 1000)], 1.0, 0.1),
    ok("triangle at the largest coordinates, found from its centroid", [[(-1e100, -1e100), (1e100, -1e100), (-1e100, 1e100)]], (2 - math.sqrt(2)) * 1e100, 1e102),
    ok("tiny square", [rect(0, 0, 1e-6, 1e-6)], 0.5e-6, 1e-9),
    ok("circle of 100 sides", [ngon(100, 50.0)], 50.0 * math.cos(math.pi / 100), 0.001),
    ok("rough coastline of 200 points", [star(7, 200, 60, 100)], None, 0.01),
    ok("spiky star of 60 points", [star(11, 60, 10, 100)], None, 0.01),
    ok("stopped early with a point in hand", [star(7, 200, 60, 100)], None, 1e-9, cells=100),
    bad("tolerance zero", [rect(0, 0, 1, 1)], "InvalidOptions", tol=0.0),
    bad("tolerance NaN", [rect(0, 0, 1, 1)], "InvalidOptions", tol=NAN),
    bad("tolerance infinite", [rect(0, 0, 1, 1)], "InvalidOptions", tol=INF),
    bad("max_cells below 100", [rect(0, 0, 1, 1)], "InvalidOptions", cells=99),
    bad("options are checked before rings", [], "InvalidOptions", tol=-1.0),
    bad("no rings", [], "BadRings"),
    bad("ring ends that do not rise", [rect(0, 0, 1, 1)], "BadRings", ends=[4, 4]),
    bad("ring end past the points", [rect(0, 0, 1, 1)], "BadRings", ends=[5]),
    bad("points after the last ring", [rect(0, 0, 1, 1)], "BadRings", ends=[3]),
    bad("ring of two points", [[(0, 0), (1, 1)]], "BadRings"),
    bad("closed ring of two points", [[(0, 0), (1, 1), (0, 0)]], "BadRings"),
    bad("hole of two points", [rect(0, 0, 9, 9), [(1, 1), (2, 2)]], "BadRings"),
    bad("coordinate NaN", [[(0, 0), (1, NAN), (1, 1)]], "InvalidCoordinate"),
    bad("coordinate infinite", [[(0, 0), (INF, 0), (1, 1)]], "InvalidCoordinate"),
    bad("coordinate too large", [[(0, 0), (1e151, 0), (1, 1)]], "InvalidCoordinate"),
    bad("rings are checked before coordinates", [[(0, 0), (NAN, 0)]], "BadRings"),
    bad("all points in one place", [[(5, 5)] * 4], "NoInterior"),
    bad("points on a slanted line", [[(0, 0), (1, 1), (2, 2)]], "NoInterior"),
    bad("points on a level line", [[(0, 0), (1, 0), (2, 0)]], "NoInterior"),
    bad("sliver too thin to hit in 100 cells", [THIN_L], "SearchLimit", tol=1e-7, cells=100),
]


def geos_best(rings):
    import shapely

    poly = shapely.Polygon(rings[0], rings[1:])
    size = max(poly.bounds[2] - poly.bounds[0], poly.bounds[3] - poly.bounds[1])
    return shapely.maximum_inscribed_circle(poly, tolerance=size * 1e-9).length


# Found with GEOS 3.14.1 through shapely 2.2.0; `--check` finds them again.
FROM_GEOS = {
    "U-shaped floor whose centroid is in the gap": 4.202041025273502,
    "square with a square courtyard": 2.3431457486003637,
    "courtyard off to one side": 5.0,
    "hall with six columns": 3.6769552463649795,
    "rough coastline of 200 points": 60.81905465674498,
    "spiky star of 60 points": 15.942928385682666,
    "stopped early with a point in hand": 60.81905465674498,
}


def flat(case):
    points = [p for ring in case["rings"] for p in ring]
    ends, at = [], 0
    for ring in case["rings"]:
        at += len(ring)
        ends.append(at)
    return points, case.get("ends") or ends


def number(v, blood):
    if math.isnan(v):
        return "std.f64.NAN" if blood else "f64::NAN"
    if math.isinf(v):
        return ("" if v > 0 else "-") + ("std.f64.INFINITY" if blood else "f64::INFINITY")
    text = repr(float(v))
    if "e" in text and "." not in text.split("e")[0]:
        text = text.replace("e", ".0e")
    return text


def slug(name):
    return "_".join("".join(c if c.isalnum() else " " for c in name.lower()).split())


def best_of(case):
    return case["best"] if case["best"] is not None else FROM_GEOS[case["name"]]


HEAD = "// Written by compare/label/cases.py from its table. Edit the table, not this file.\n"


def blood_file():
    out = [HEAD, "namespace marrow\n"]
    out.append(
        """
// Distance to the nearest edge, worked out apart from the code under test. Negative outside.
priv fn accept_distance(points: [Point2], ring_ends: [u64], p: Point2) -> f64 {
    let nearest = std.f64.INFINITY
    let crossings: u64 = 0u64
    let start: u64 = 0u64
    for end in ring_ends {
        for i in start..end {
            let a = points[i]
            let b = points[if i + 1u64 == end { start } else { i + 1u64 }]
            let len = (b.x - a.x).hypot(b.y - a.y)
            let t = if len > 0.0 { ((p.x - a.x) * (b.x - a.x) + (p.y - a.y) * (b.y - a.y)) / (len * len) } else { 0.0 }
            let s = t.max(0.0).min(1.0)
            nearest = nearest.min((p.x - a.x - s * (b.x - a.x)).hypot(p.y - a.y - s * (b.y - a.y)))
            if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y) {
                crossings = crossings + 1u64
            }
        }
        start = end
    }
    if crossings % 2u64 == 1u64 { nearest } else { -nearest }
}

// `best` is the largest distance possible, known to within `slack`.
priv fn accept_point(points: [Point2], ring_ends: [u64], options: LabelOptions, best: f64, slack: f64, finishes: bool) -> bool {
    let got = label_point(points, ring_ends, options) ?? LabelPoint { point: Point2 { x: 0.0, y: 0.0 }, distance: -1.0, gap: 0.0 }
    let real = accept_distance(points, ring_ends, got.point)
    let within = got.distance >= best - options.tolerance - slack && got.gap <= options.tolerance
    got.distance > 0.0 && (got.distance - real).abs() <= slack && got.distance <= best + slack
        && got.gap >= 0.0 && got.distance + got.gap >= best - slack && within == finishes
}

priv fn accept_error(points: [Point2], ring_ends: [u64], options: LabelOptions, want: LabelError) -> bool {
    match try label_point(points, ring_ends, options) {
        .Ok(_) => false,
        .Err(e) => e == want,
    }
}
"""
    )
    for case in CASES:
        points, ends = flat(case)
        rows = ["(%s, %s)" % (number(x, True), number(y, True)) for x, y in points]
        out.append('\ntest "accept %s" {\n' % case["name"])
        out.append("    let xy: Vec<(f64, f64)> = [\n")
        for i in range(0, len(rows), 4):
            out.append("        " + ", ".join(rows[i : i + 4]) + ",\n")
        out.append("    ]\n")
        out.append("    let points: Vec<Point2> = [Point2 { x: p.0, y: p.1 } for p in xy]\n")
        out.append("    let ends: Vec<u64> = [%s]\n" % ", ".join("%du64" % e for e in ends))
        out.append("    let options = LabelOptions { tolerance: %s, max_cells: %du64 }\n" % (number(case["tol"], True), case["cells"]))
        if case["error"]:
            out.append("    assert accept_error(points.view_of(), ends.view_of(), options, .%s)\n" % case["error"])
        else:
            slack = slack_of(case)
            out.append(
                "    assert accept_point(points.view_of(), ends.view_of(), options, %s, %s, %s)\n"
                % (number(best_of(case), True), number(slack, True), "true" if case["cells"] > 100 else "false")
            )
        out.append("}\n")
    return "".join(out)


def rust_file():
    out = [HEAD, "\nuse marrow_label::{LabelError, LabelOptions, Point2, label_point};\n"]
    out.append(
        """
/// Distance to the nearest edge, worked out apart from the code under test. Negative outside.
fn accept_distance(points: &[Point2], ring_ends: &[usize], p: Point2) -> f64 {
    let mut nearest = f64::INFINITY;
    let mut crossings = 0;
    let mut start = 0;
    for &end in ring_ends {
        for i in start..end {
            let a = points[i];
            let b = points[if i + 1 == end { start } else { i + 1 }];
            let len = (b.x - a.x).hypot(b.y - a.y);
            let t = if len > 0.0 { ((p.x - a.x) * (b.x - a.x) + (p.y - a.y) * (b.y - a.y)) / (len * len) } else { 0.0 };
            let s = t.clamp(0.0, 1.0);
            nearest = nearest.min((p.x - a.x - s * (b.x - a.x)).hypot(p.y - a.y - s * (b.y - a.y)));
            if (a.y > p.y) != (b.y > p.y) && p.x < a.x + (b.x - a.x) * (p.y - a.y) / (b.y - a.y) {
                crossings += 1;
            }
        }
        start = end;
    }
    if crossings % 2 == 1 { nearest } else { -nearest }
}

/// `best` is the largest distance possible, known to within `slack`.
fn accept_point(points: &[Point2], ring_ends: &[usize], options: LabelOptions, best: f64, slack: f64, finishes: bool) -> bool {
    let Ok(got) = label_point(points, ring_ends, options) else { return false };
    let real = accept_distance(points, ring_ends, got.point);
    let within = got.distance >= best - options.tolerance - slack && got.gap <= options.tolerance;
    got.distance > 0.0
        && (got.distance - real).abs() <= slack
        && got.distance <= best + slack
        && got.gap >= 0.0
        && got.distance + got.gap >= best - slack
        && within == finishes
}

fn accept_error(points: &[Point2], ring_ends: &[usize], options: LabelOptions, want: LabelError) -> bool {
    label_point(points, ring_ends, options).is_err_and(|e| e == want)
}

fn points_of(xy: &[(f64, f64)]) -> Vec<Point2> {
    xy.iter().map(|&(x, y)| Point2 { x, y }).collect()
}
"""
    )
    for case in CASES:
        points, ends = flat(case)
        rows = ["(%s, %s)" % (number(x, False), number(y, False)) for x, y in points]
        out.append("\n#[test]\nfn accept_%s() {\n" % slug(case["name"]))
        out.append("    let points = points_of(&[\n")
        for i in range(0, len(rows), 4):
            out.append("        " + ", ".join(rows[i : i + 4]) + ",\n")
        out.append("    ]);\n")
        out.append("    let ends: Vec<usize> = vec![%s];\n" % ", ".join(str(e) for e in ends))
        out.append("    let options = LabelOptions { tolerance: %s, max_cells: %d };\n" % (number(case["tol"], False), case["cells"]))
        if case["error"]:
            out.append("    assert!(accept_error(&points, &ends, options, LabelError::%s));\n" % case["error"])
        else:
            slack = slack_of(case)
            out.append(
                "    assert!(accept_point(&points, &ends, options, %s, %s, %s));\n"
                % (number(best_of(case), False), number(slack, False), "true" if case["cells"] > 100 else "false")
            )
        out.append("}\n")
    return "".join(out)


def slack_of(case):
    """Room for rounding: a part in 1e8 of the shape's size, plus a few last digits of its coordinates."""
    xs = [x for ring in case["rings"] for x, _ in ring]
    ys = [y for ring in case["rings"] for _, y in ring]
    size = max(max(xs) - min(xs), max(ys) - min(ys))
    return size * 1e-8 + max(map(abs, xs + ys)) * 1e-15


def main():
    if "--check" in sys.argv:
        worst = 0.0
        for case in CASES:
            if case["error"]:
                continue
            found = geos_best(case["rings"])
            print("%-50s expected %.9g GEOS %.9g" % (case["name"], best_of(case), found))
            # GEOS stops after a set number of steps. Where many points are equally good, as in a
            # corridor, it can stop a little short of the exact answer, but never beyond it.
            short = 1e-4 if case["best"] is not None else slack_of(case)
            assert -short <= found - best_of(case) <= slack_of(case), case["name"]
            worst = max(worst, abs(found - best_of(case)))
        print("largest difference: %.2g" % worst)
    BLOOD_TESTS.write_text(blood_file())
    RUST_TESTS.write_text(rust_file())
    good = sum(1 for c in CASES if not c["error"])
    print("%d cases: %d shapes, %d errors" % (len(CASES), good, len(CASES) - good))


if __name__ == "__main__":
    main()
