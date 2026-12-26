#!/usr/bin/env python3
"""Acceptance cases for SPEC.md: works out each length apart and writes them as Blood and Rust tests.

    python3 compare/distance/cases.py           # rewrite both test files from the cases below
    python3 compare/distance/cases.py --check   # also compare the reference with closed forms

The reference uses only Python's `decimal` module at 60 digits, and a different formula from
the code under test: the angle between the two points' unit vectors, atan2(|a x b|, a . b),
with exact pi. Each input is taken as the exact value of its `f64`. City coordinates are
public values, rounded.
"""
import math
import subprocess
import sys
from decimal import Decimal as D, getcontext
from pathlib import Path

getcontext().prec = 60
HERE = Path(__file__).resolve().parent
BLOOD_TESTS = HERE.parent.parent / "packages/transfuse/sphere_acceptance_tests.blood"
RUST_TESTS = HERE / "rust/tests/acceptance.rs"
HEAD = "// Written by compare/distance/cases.py from its table. Edit the table, not this file.\n"
NAN, INF = math.nan, math.inf

R1 = 6371008.8  # IUGG mean Earth radius
WGS84_A = 6378137.0
MARS = 3389500.0  # IAU mean radius of Mars
MOON = 1737400.0  # IAU mean radius of the Moon


# --- 60-digit reference ------------------------------------------------------------------------

def pi():
    getcontext().prec += 2
    three = D(3)
    lasts, t, s, n, na, d, da = 0, three, 3, 1, 0, 0, 24
    while s != lasts:
        lasts = s
        n, na = n + na, na + 8
        d, da = d + da, da + 32
        t = (t * n) / d
        s += t
    getcontext().prec -= 2
    return +s


PI = pi()


def sin_cos(x):
    x = x % (2 * PI)
    getcontext().prec += 4
    s, c, term, i = D(0), D(0), D(1), 0
    # One series gives both: terms x^i / i!, sorted by parity.
    while True:
        if i % 4 == 0:
            c += term
        elif i % 4 == 1:
            s += term
        elif i % 4 == 2:
            c -= term
        else:
            s -= term
        i += 1
        term = term * x / i
        if abs(term) < D(10) ** -(getcontext().prec + 2) and i > 2:
            break
    getcontext().prec -= 4
    return +s, +c


def atan(x):
    if x < 0:
        return -atan(-x)
    if x > 1:
        return PI / 2 - atan(1 / x)
    getcontext().prec += 4
    halvings = 0
    while x > D("0.1"):
        x = x / (1 + (1 + x * x).sqrt())
        halvings += 1
    total, term, k, x2 = D(0), x, 1, x * x
    while abs(term) > D(10) ** -(getcontext().prec + 2):
        total += term / k
        term = -term * x2
        k += 2
    getcontext().prec -= 4
    return +(total * 2**halvings)


def atan2(y, x):
    """For y >= 0, as every use here has."""
    if x > 0:
        return atan(y / x)
    if x < 0:
        return PI - atan(y / -x)
    return PI / 2 if y > 0 else D(0)


def unit(lat, lon):
    sp, cp = sin_cos(D(lat) * PI / 180)
    sl, cl = sin_cos(D(lon) * PI / 180)
    return (cp * cl, cp * sl, sp)


def angle(p, q):
    a, b = unit(p[0], p[1]), unit(q[0], q[1])
    cross = (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])
    dot = sum(u * v for u, v in zip(a, b))
    return atan2(sum(c * c for c in cross).sqrt(), dot)


def exact_length(points, radius):
    return sum((angle(points[i - 1], points[i]) for i in range(1, len(points))), D(0)) * D(radius)


# --- Cases -------------------------------------------------------------------------------------

def ok(name, points, radius, closed=None, zero=False):
    """`closed` is a closed form of the length to check the reference against."""
    return dict(name=name, many=None, points=points, radius=radius, closed=closed, zero=zero, error=None)


def bad(name, points, radius, error):
    return dict(name=name, many=None, points=points, radius=radius, error=error)


def many(name, polylines, radius, ends=None, out_len=None, error=None):
    points = [p for line in polylines for p in line]
    if ends is None:
        ends, at = [], 0
        for line in polylines:
            at += len(line)
            ends.append(at)
    return dict(name=name, many=polylines, points=points, ends=ends, radius=radius,
                out_len=len(ends) if out_len is None else out_len, error=error)


def circle(lat, n):
    return [(lat, -180.0 + 360.0 * i / n) for i in range(n + 1)]


def track(seed, n, lat, lon, step_deg):
    """A seeded wander, the way a GPS track or a ship's log goes."""
    import random
    r = random.Random(seed)
    out, heading = [], r.uniform(0, 2 * math.pi)
    for _ in range(n):
        out.append((round(lat, 7), round(lon, 7)))
        heading += r.gauss(0, 0.3)
        lat = max(-89.9, min(89.9, lat + step_deg * math.cos(heading)))
        lon = lon + step_deg * math.sin(heading) / max(0.05, math.cos(math.radians(lat)))
        lon = (lon + 180) % 360 - 180
    return out


LONDON, PARIS = (51.5074, -0.1278), (48.8566, 2.3522)
TOKYO, NAIROBI = (35.6762, 139.6503), (-1.2921, 36.8219)
SYDNEY, AUCKLAND, SANTIAGO = (-33.8688, 151.2093), (-36.8485, 174.7633), (-33.4489, -70.6693)
QUITO, SINGAPORE = (-0.1807, -78.4678), (1.3521, 103.8198)
REYKJAVIK, CAPE_TOWN = (64.1466, -21.9426), (-33.9249, 18.4241)
# 128 half turns along the equator, then 1000 steps of 1.5e-12 degrees: each tiny step is below
# half a unit in the last place of the running sum, so a plain sum would drop all of them.
HALF_TURNS_THEN_TINY = [(0.0, 180.0 * (i % 2)) for i in range(129)] + [(0.0, 1.5e-12 * (i % 2)) for i in range(1, 1001)]
HALF_DEG = 2 * math.asin(math.cos(math.radians(60)) * math.sin(math.radians(0.25)))

CASES = [
    ok("no points", [], R1, closed=0, zero=True),
    ok("one point", [LONDON], R1, closed=0, zero=True),
    ok("two equal points", [LONDON, LONDON], R1, closed=0, zero=True),
    ok("a point repeated in a track", [PARIS, LONDON, LONDON, PARIS], R1),
    ok("negative zero latitude and longitude", [(-0.0, -0.0), (0.0, 0.0)], R1, closed=0, zero=True),
    ok("height is ignored, even NaN", [(10.0, 20.0, NAN), (11.0, 21.0, -1e300)], R1),
    ok("quarter of the equator", [(0.0, 0.0), (0.0, 90.0)], R1, closed=math.pi / 2 * R1),
    ok("quarter of a meridian on a unit sphere", [(0.0, 30.0), (90.0, 30.0)], 1.0, closed=math.pi / 2),
    ok("pole to pole", [(90.0, 0.0), (-90.0, 0.0)], WGS84_A, closed=math.pi * WGS84_A),
    ok("opposite points on the equator", [(0.0, -90.0), (0.0, 90.0)], R1, closed=math.pi * R1),
    ok("opposite points off the equator", [(41.0, -3.5), (-41.0, 176.5)], R1, closed=math.pi * R1),
    ok("nearly opposite points", [(0.0, 0.0), (1e-7, 179.9999999)], R1),
    ok("one tenth of a millimetre", [(45.0, 7.0), (45.000000001, 7.0)], R1),
    ok("a micro-degree east near the pole", [(89.999, 0.0), (89.999, 0.000001)], R1),
    ok("both points at the north pole, different longitudes", [(90.0, 0.0), (90.0, 120.0)], R1, closed=0),
    ok("south pole to a point", [(-90.0, 45.0), (-30.0, -100.0)], R1, closed=math.radians(60) * R1),
    ok("octant triangle, closed", [(0.0, 0.0), (0.0, 90.0), (90.0, 0.0), (0.0, 0.0)], R1, closed=1.5 * math.pi * R1),
    ok("across the antimeridian", [(-17.7, 179.5), (-17.7, -179.5)], R1),
    ok("across the antimeridian, unwrapped", [(-17.7, 179.5), (-17.7, 180.5)], R1),
    ok("longitude 0 to 360 convention", [(-33.9, 18.4), (51.5, 359.9)], R1),
    ok("same place at lon -180 and 180", [(12.0, -180.0), (12.0, 180.0)], R1, closed=0),
    ok("longitude limits -540 and 540", [(0.0, -540.0), (0.0, 540.0)], R1, closed=0),
    ok("London to Paris", [LONDON, PARIS], R1),
    ok("Tokyo to Nairobi", [TOKYO, NAIROBI], R1),
    ok("Sydney, Auckland, Santiago", [SYDNEY, AUCKLAND, SANTIAGO], R1),
    ok("Quito to Singapore", [QUITO, SINGAPORE], WGS84_A),
    ok("Reykjavik to Cape Town", [REYKJAVIK, CAPE_TOWN], R1),
    ok("a crater rim on Mars", [(-4.5, 137.4), (-5.4, 137.8), (-5.9, 137.2), (-4.5, 137.4)], MARS),
    ok("lunar traverse", [(20.19, 30.77), (20.17, 30.80), (20.16, 30.76)], MOON),
    ok("parallel at 60 north in 720 steps", circle(60.0, 720), R1, closed=720 * HALF_DEG * R1),
    ok("seeded GPS track, 200 points", track(11, 200, 47.37, 8.54, 0.0003), R1),
    ok("seeded voyage over the south pole and the antimeridian", track(5, 300, -70.0, 170.0, 0.5), R1),
    ok("tiny radius", [LONDON, PARIS], 0.001),
    ok("smallest radius, a quarter circle", [(0.0, 0.0), (0.0, 90.0)], 5e-324),
    ok("half turns then tiny steps, which a plain sum drops", HALF_TURNS_THEN_TINY, 1.0),
    ok("huge radius", [(0.0, 0.0), (0.0, 180.0), (0.0, 0.0)], 1e300, closed=2 * math.pi * 1e300),
    bad("zero radius", [LONDON, PARIS], 0.0, "InvalidRadius"),
    bad("negative radius", [], -R1, "InvalidRadius"),
    bad("NaN radius", [LONDON], NAN, "InvalidRadius"),
    bad("infinite radius", [LONDON, PARIS], INF, "InvalidRadius"),
    bad("radius is checked before points", [(NAN, 0.0)], -1.0, "InvalidRadius"),
    bad("latitude above 90", [LONDON, (90.0000001, 0.0)], R1, ("InvalidCoordinate", 1)),
    bad("latitude below -90", [(-90.5, 0.0)], R1, ("InvalidCoordinate", 0)),
    bad("longitude past 540", [LONDON, PARIS, (0.0, 540.0001)], R1, ("InvalidCoordinate", 2)),
    bad("longitude below -540", [(0.0, -541.0), LONDON], R1, ("InvalidCoordinate", 0)),
    bad("NaN latitude", [LONDON, PARIS, TOKYO, (NAN, 1.0)], R1, ("InvalidCoordinate", 3)),
    bad("infinite longitude", [LONDON, (0.0, -INF)], R1, ("InvalidCoordinate", 1)),
    bad("lowest bad index wins", [LONDON, (NAN, 0.0), (95.0, 0.0)], R1, ("InvalidCoordinate", 1)),
    bad("bad point after a long valid stretch", circle(10.0, 50) + [(0.0, NAN)], R1, ("InvalidCoordinate", 51)),
    bad("length too large", [(0.0, 0.0), (0.0, 180.0), (0.0, 0.0), (0.0, 180.0)], 1e308, "LengthOverflow"),
    bad("bad point before an overflow", [(0.0, 0.0), (0.0, 180.0), (0.0, 0.0), (NAN, 0.0)], 1e308, ("InvalidCoordinate", 3)),
    many("many: links of a small network", [[LONDON, PARIS], [PARIS, (50.85, 4.35), (52.37, 4.90)], [TOKYO, TOKYO]], R1),
    many("many: empty polylines among others", [[], [SYDNEY, AUCKLAND], [], [QUITO], [REYKJAVIK, CAPE_TOWN], []], R1),
    many("many: no polylines and no points", [], R1),
    many("many: every polyline empty", [[], [], []], R1),
    many("many: lengths too short", [[LONDON, PARIS]], R1, out_len=0,
         error=("BufferLengthMismatch", 1, 0)),
    many("many: lengths too long", [[LONDON, PARIS]], R1, out_len=2,
         error=("BufferLengthMismatch", 1, 2)),
    many("many: ends go down", [[LONDON, PARIS], [TOKYO]], R1, ends=[2, 1], error="BadEnds"),
    many("many: last end short of the points", [[LONDON, PARIS, TOKYO]], R1, ends=[2], error="BadEnds"),
    many("many: last end past the points", [[LONDON, PARIS]], R1, ends=[3], error="BadEnds"),
    many("many: points but no ends", [[LONDON]], R1, ends=[], error="BadEnds"),
    many("many: radius before ends", [[LONDON]], NAN, ends=[5], error="InvalidRadius"),
    many("many: buffer before ends", [[LONDON]], R1, ends=[5], out_len=2,
         error=("BufferLengthMismatch", 1, 2)),
    many("many: ends before points", [[(NAN, 0.0)]], R1, ends=[2], error="BadEnds"),
    many("many: bad point reported by its index in all points", [[LONDON, PARIS], [TOKYO, (0.0, 600.0)]], R1,
         error=("InvalidCoordinate", 3)),
    many("many: bad point in a later polyline beats an overflow", [[(0.0, 0.0), (0.0, 180.0), (0.0, 0.0), (0.0, 180.0)], [(91.0, 0.0)]], 1e308,
         error=("InvalidCoordinate", 4)),
    many("many: overflow", [[LONDON], [(0.0, 0.0), (0.0, 180.0), (0.0, 0.0), (0.0, 180.0)]], 1e308, error="LengthOverflow"),
]


def segments(points):
    return max(len(points) - 1, 1)


# One unit of the smallest subnormal, for the rounding of a length that small.
FLOOR = 2.0**-1074


def tolerance(points, radius):
    return 1e-14 * radius * segments(points) + FLOOR


def expected(case):
    if case["many"] is not None:
        return [float(exact_length(line, case["radius"])) for line in case["many"]]
    return float(exact_length(case["points"], case["radius"]))


# --- Writers -----------------------------------------------------------------------------------

def num(x, lang):
    if math.isnan(x):
        return "std.f64.NAN" if lang == "blood" else "f64::NAN"
    if math.isinf(x):
        sign = "-" if x < 0 else ""
        return sign + ("std.f64.INFINITY" if lang == "blood" else "f64::INFINITY")
    text = repr(float(x))
    if "e" in text and "." not in text.split("e")[0]:
        mantissa, exponent = text.split("e")
        text = mantissa + ".0e" + exponent
    return text


def point(p, lang):
    lat, lon = p[0], p[1]
    h = p[2] if len(p) > 2 else 0.0
    if lang == "blood":
        return "GeoCoord { lat_deg: %s, lon_deg: %s, height_m: %s }" % (num(lat, lang), num(lon, lang), num(h, lang))
    return "GeoCoord { lat_deg: %s, lon_deg: %s, height_m: %s }" % (num(lat, lang), num(lon, lang), num(h, lang))


def points_lines(points, lang, indent):
    pad = " " * indent
    return "".join("%s%s,\n" % (pad, point(p, lang)) for p in points)


def error_text(error, lang):
    sep = "." if lang == "blood" else "::"
    if isinstance(error, str):
        return "GreatCircleError%s%s" % (sep, error)
    if error[0] == "InvalidCoordinate":
        suffix = "u64" if lang == "blood" else ""
        return "GreatCircleError%sInvalidCoordinate { index: %d%s }" % (sep, error[1], suffix)
    suffix = "u64" if lang == "blood" else ""
    return "GreatCircleError%sBufferLengthMismatch { input_len: %d%s, output_len: %d%s }" % (
        sep, error[1], suffix, error[2], suffix)


def blood_file():
    out = [HEAD, "namespace transfuse\n"]
    out.append("""
priv fn accept_length(points: [GeoCoord], radius_m: f64, want: f64, tol: f64) -> bool {
    match try great_circle_length(points, radius_m) {
        .Ok(got) => (got - want).abs() <= tol,
        .Err(_) => false,
    }
}

priv fn accept_zero(points: [GeoCoord], radius_m: f64) -> bool {
    match try great_circle_length(points, radius_m) {
        .Ok(got) => got == 0.0,
        .Err(_) => false,
    }
}

priv fn accept_error(points: [GeoCoord], radius_m: f64, want: GreatCircleError) -> bool {
    match try great_circle_length(points, radius_m) {
        .Ok(_) => false,
        .Err(e) => e == want,
    }
}

priv fn accept_many(points: [GeoCoord], ends: [u64], radius_m: f64, want: [f64], tol: [f64]) -> bool {
    let lengths: Vec<f64> = Vec.filled<f64>(ends.len(), -1.0)
    match try great_circle_lengths(points, ends, radius_m, mut lengths.slice_mut(0u64, ends.len())) {
        .Ok(_) => {
            let fine = true
            for i in 0u64..want.len() {
                fine = fine && (lengths[i] - want[i]).abs() <= tol[i]
            }
            fine
        }
        .Err(_) => false,
    }
}

priv fn accept_many_error(points: [GeoCoord], ends: [u64], radius_m: f64, out_len: u64, want: GreatCircleError) -> bool {
    let lengths: Vec<f64> = Vec.filled<f64>(out_len, 0.0)
    match try great_circle_lengths(points, ends, radius_m, mut lengths.slice_mut(0u64, out_len)) {
        .Ok(_) => false,
        .Err(e) => e == want,
    }
}
""")
    for c in CASES:
        r = num(c["radius"], "blood")
        body = ["    let points: Vec<GeoCoord> = [\n", points_lines(c["points"], "blood", 8), "    ]\n"]
        if c["many"] is not None:
            body.append("    let ends: Vec<u64> = [%s]\n" % ", ".join("%du64" % e for e in c["ends"]))
            if c["error"] is None:
                want = expected(c)
                tols = [tolerance(line, c["radius"]) for line in c["many"]]
                body.append("    let want: Vec<f64> = [%s]\n" % ", ".join(num(w, "blood") for w in want))
                body.append("    let tol: Vec<f64> = [%s]\n" % ", ".join(num(t, "blood") for t in tols))
                body.append("    assert accept_many(points.view_of(), ends.view_of(), %s, want.view_of(), tol.view_of())\n" % r)
            else:
                body.append("    assert accept_many_error(points.view_of(), ends.view_of(), %s, %du64, %s)\n"
                            % (r, c["out_len"], error_text(c["error"], "blood")))
        elif c["error"] is not None:
            body.append("    assert accept_error(points.view_of(), %s, %s)\n" % (r, error_text(c["error"], "blood")))
        elif c["zero"]:
            body.append("    assert accept_zero(points.view_of(), %s)\n" % r)
        else:
            body.append("    assert accept_length(points.view_of(), %s, %s, %s)\n"
                        % (r, num(expected(c), "blood"), num(tolerance(c["points"], c["radius"]), "blood")))
        if not c["points"]:
            body[0:3] = ["    let points: Vec<GeoCoord> = Vec.new<GeoCoord>()\n"]
        out.append('\ntest "great circle %s" {\n%s}\n' % (c["name"], "".join(body)))
    return "".join(out)


def rust_file():
    out = [HEAD, "// The expected values come from the reference, so some equal constants such as PI / 2.\n",
           "#![allow(clippy::approx_constant)]\n", "\nuse sphere_length::{GeoCoord, GreatCircleError, great_circle_length, great_circle_lengths, plain};\n"]
    out.append("""
type Lengths = fn(&[GeoCoord], &[usize], f64, &mut [f64]) -> Result<(), GreatCircleError>;
const BOTH: [Lengths; 2] = [great_circle_lengths, plain::great_circle_lengths];

fn accept_length(points: &[GeoCoord], radius_m: f64, want: f64, tol: f64) {
    let got = great_circle_length(points, radius_m).unwrap();
    assert!((got - want).abs() <= tol, "got {got}, want {want} within {tol}");
    for lengths in BOTH {
        let mut out = [0.0];
        lengths(points, &[points.len()], radius_m, &mut out).unwrap();
        assert_eq!(out[0].to_bits(), got.to_bits());
    }
}

fn accept_zero(points: &[GeoCoord], radius_m: f64) {
    assert_eq!(great_circle_length(points, radius_m), Ok(0.0));
    for lengths in BOTH {
        let mut out = [1.0];
        lengths(points, &[points.len()], radius_m, &mut out).unwrap();
        assert_eq!(out[0], 0.0);
    }
}

fn accept_error(points: &[GeoCoord], radius_m: f64, want: GreatCircleError) {
    assert_eq!(great_circle_length(points, radius_m), Err(want));
    for lengths in BOTH {
        assert_eq!(lengths(points, &[points.len()], radius_m, &mut [0.0]), Err(want));
    }
}

fn accept_many(points: &[GeoCoord], ends: &[usize], radius_m: f64, want: &[f64], tol: &[f64]) {
    let mut first = vec![-1.0; ends.len()];
    great_circle_lengths(points, ends, radius_m, &mut first).unwrap();
    for i in 0..want.len() {
        assert!((first[i] - want[i]).abs() <= tol[i], "{i}: got {}, want {}", first[i], want[i]);
    }
    let mut second = vec![-1.0; ends.len()];
    plain::great_circle_lengths(points, ends, radius_m, &mut second).unwrap();
    assert_eq!(first.iter().map(|x| x.to_bits()).collect::<Vec<_>>(), second.iter().map(|x| x.to_bits()).collect::<Vec<_>>());
}

fn accept_many_error(points: &[GeoCoord], ends: &[usize], radius_m: f64, out_len: usize, want: GreatCircleError) {
    for lengths in BOTH {
        assert_eq!(lengths(points, ends, radius_m, &mut vec![0.0; out_len]), Err(want));
    }
}
""")
    for c in CASES:
        r = num(c["radius"], "rust")
        fn = "great_circle_" + "".join(ch if ch.isalnum() else "_" for ch in c["name"].lower())
        while "__" in fn:
            fn = fn.replace("__", "_")
        fn = fn.strip("_")
        if c["points"]:
            body = ["    let points = [\n", points_lines(c["points"], "rust", 8), "    ];\n"]
        else:
            body = ["    let points: [GeoCoord; 0] = [];\n"]
        if c["many"] is not None:
            body.append("    let ends = [%s];\n" % ", ".join("%dusize" % e for e in c["ends"]) if c["ends"] else "    let ends: [usize; 0] = [];\n")
            if c["error"] is None:
                want = expected(c)
                tols = [tolerance(line, c["radius"]) for line in c["many"]]
                body.append("    accept_many(&points, &ends, %s, &[%s], &[%s]);\n"
                            % (r, ", ".join(num(w, "rust") for w in want), ", ".join(num(t, "rust") for t in tols)))
            else:
                body.append("    accept_many_error(&points, &ends, %s, %d, %s);\n"
                            % (r, c["out_len"], error_text(c["error"], "rust")))
        elif c["error"] is not None:
            body.append("    accept_error(&points, %s, %s);\n" % (r, error_text(c["error"], "rust")))
        elif c["zero"]:
            body.append("    accept_zero(&points, %s);\n" % r)
        else:
            body.append("    accept_length(&points, %s, %s, %s);\n"
                        % (r, num(expected(c), "rust"), num(tolerance(c["points"], c["radius"]), "rust")))
        out.append("\n/// %s\n#[test]\nfn %s() {\n%s}\n" % (c["name"], fn, "".join(body)))
    return "".join(out)


def check():
    """Checks the reference itself: closed forms, and float haversine where it is well-conditioned."""
    worst = 0.0
    for c in CASES:
        if c["many"] is not None or c["error"] is not None:
            continue
        ref = exact_length(c["points"], c["radius"])
        if c.get("closed") is not None:
            gap = abs(ref - D(c["closed"])) / D(c["radius"])
            # A closed form in f64 carries its own rounding, so allow a few units in the last place.
            assert gap < D("1e-14") * segments(c["points"]), (c["name"], ref, c["closed"])
            worst = max(worst, float(gap))
        hav = 0.0
        for (p, q) in zip(c["points"], c["points"][1:]):
            dp, dl = math.radians(q[0] - p[0]), math.radians(q[1] - p[1])
            a = math.sin(dp / 2) ** 2 + math.cos(math.radians(p[0])) * math.cos(math.radians(q[0])) * math.sin(dl / 2) ** 2
            hav += 2 * math.asin(min(1.0, math.sqrt(a)))
        # Haversine loses digits near opposite points, so this is only a coarse cross-check.
        assert abs(float(ref) - hav * c["radius"]) <= 1e-7 * c["radius"] * segments(c["points"]) + FLOOR, (c["name"], ref, hav)
    print("reference agrees with every closed form within %.1e of the radius, and with float haversine" % worst)


def main():
    if "--check" in sys.argv:
        check()
    BLOOD_TESTS.write_text(blood_file())
    RUST_TESTS.parent.mkdir(parents=True, exist_ok=True)
    RUST_TESTS.write_text(rust_file())
    subprocess.run(["rustfmt", "--edition", "2024", str(RUST_TESTS)], check=True)
    errors = sum(1 for c in CASES if c["error"] is not None)
    print("%d cases: %d lengths, %d errors" % (len(CASES), len(CASES) - errors, errors))


if __name__ == "__main__":
    main()
