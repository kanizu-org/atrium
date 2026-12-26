"""The fixed parts of the two test files that cases.py writes."""

RUST_HEAD = '''// Written by compare/cover/cases.py. Change that file, not this one.
use std::collections::HashMap;

use marrow_cover::*;

type Ring<'a> = &'a [(i32, i32)];
type Areas<'a> = &'a [&'a [Ring<'a>]];

const FIRST: OverlapRule = OverlapRule::First;
const SMALLEST: OverlapRule = OverlapRule::Smallest;
const LARGEST: OverlapRule = OverlapRule::Largest;

/// The three flat lists that hold a map.
#[derive(Default)]
struct Map {
    points: Vec<GridPoint>,
    ring_ends: Vec<usize>,
    area_ends: Vec<usize>,
}

impl Map {
    fn from(areas: Areas) -> Map {
        let mut map = Map::default();
        for rings in areas {
            for ring in rings.iter() {
                map.ring(ring);
            }
            map.area_ends.push(map.ring_ends.len());
        }
        map
    }

    fn ring(&mut self, ring: Ring) {
        self.points.extend(ring.iter().map(|&(x, y)| GridPoint { x, y }));
        self.ring_ends.push(self.points.len());
    }

    /// An area with one ring.
    fn area(&mut self, ring: Ring) {
        self.ring(ring);
        self.area_ends.push(self.ring_ends.len());
    }

    fn sides(&self, area: usize) -> Vec<Side> {
        let first_ring = if area == 0 { 0 } else { self.area_ends[area - 1] };
        let mut sides = Vec::new();
        for ring in first_ring..self.area_ends[area] {
            let start = if ring == 0 { 0 } else { self.ring_ends[ring - 1] };
            let corners = &self.points[start..self.ring_ends[ring]];
            for (i, &a) in corners.iter().enumerate() {
                sides.push((a, corners[(i + 1) % corners.len()]));
            }
        }
        sides
    }
}

type Side = (GridPoint, GridPoint);

fn problem(kind: &str, areas: &[usize], double_area: i64, at: (i32, i32), given_to: &[usize]) -> String {
    format!("{kind} of {areas:?}, {double_area} at {at:?}, to {given_to:?}")
}

fn problems(found: &[CoverProblem]) -> Vec<String> {
    let show = |p: &CoverProblem| {
        let kind = match p.kind {
            ProblemKind::Overlap => "Overlap",
            ProblemKind::Gap => "Gap",
        };
        problem(kind, &p.areas, p.double_area, (p.at.x, p.at.y), &p.given_to)
    };
    found.iter().map(show).collect()
}

fn name(error: CoverError) -> &'static str {
    match error {
        CoverError::InvalidRings => "InvalidRings",
        CoverError::CoordinateOutOfRange => "CoordinateOutOfRange",
        CoverError::InvalidOption => "InvalidOption",
    }
}

fn clean(map: &Map, max_gap: i64, overlaps: OverlapRule) -> CleanCover {
    match cover_clean(&map.points, &map.ring_ends, &map.area_ends, CoverOptions { max_gap, overlaps }) {
        Ok(cover) => cover,
        Err(error) => panic!("{}", name(error)),
    }
}

fn check(map: &Map, max_gap: i64) -> Vec<CoverProblem> {
    match cover_check(&map.points, &map.ring_ends, &map.area_ends, max_gap) {
        Ok(found) => found,
        Err(error) => panic!("{}", name(error)),
    }
}

/// Twice the surface of the triangle a, b, c, above zero when it turns left.
fn turn(a: GridPoint, b: GridPoint, c: GridPoint) -> i64 {
    let d = |p: GridPoint, q: GridPoint| (i64::from(p.x) - i64::from(q.x), i64::from(p.y) - i64::from(q.y));
    let ((ux, uy), (vx, vy)) = (d(b, a), d(c, a));
    ux * vy - uy * vx
}

/// Whether c lies on the side from a to b, but not at its ends.
fn lies_on(c: GridPoint, (a, b): Side) -> bool {
    c != a
        && c != b
        && turn(a, b, c) == 0
        && (a.x.min(b.x)..=a.x.max(b.x)).contains(&c.x)
        && (a.y.min(b.y)..=a.y.max(b.y)).contains(&c.y)
}

fn crosses((a, b): Side, (c, d): Side) -> bool {
    let apart = |p: i64, q: i64| p.signum() * q.signum() < 0;
    apart(turn(a, b, c), turn(a, b, d)) && apart(turn(c, d, a), turn(c, d, b))
}

/// Whether the place a hair to the left of the middle of `beside` is inside an odd number of rings.
fn holds(sides: &[Side], beside: Side) -> bool {
    let wide = |p: GridPoint| (i64::from(p.x), i64::from(p.y));
    let ((px, py), (qx, qy)) = (wide(beside.0), wide(beside.1));
    let (mx, my) = (px + qx, py + qy); // Twice the middle.
    let (nx, ny) = (py - qy, qx - px); // Which way is left.
    let above = |y: i64| 2 * y > my || (2 * y == my && ny < 0);
    let mut odd = false;
    for &(a, b) in sides {
        let ((ax, ay), (bx, by)) = (wide(a), wide(b));
        if above(ay) != above(by) {
            let mut side = (bx - ax) * (my - 2 * ay) - (mx - 2 * ax) * (by - ay);
            if side == 0 {
                side = (bx - ax) * ny - nx * (by - ay);
            }
            odd ^= (side > 0) == (by > ay);
        }
    }
    odd
}

/// The first promise of SPEC.md that a small result breaks, or an empty text. Exact.
fn broken_promise(count: usize, map: &Map) -> String {
    if map.area_ends.len() != count {
        return format!("there are {} areas", map.area_ends.len());
    }
    for (ends, last) in [(&map.ring_ends, map.points.len()), (&map.area_ends, map.ring_ends.len())] {
        if !ends.is_sorted() || ends.last().copied().unwrap_or(0) != last {
            return "the lists don't fit".into();
        }
    }
    let mut start = 0;
    let mut rings = Vec::new();
    for &end in &map.ring_ends {
        let ring = &map.points[start..end];
        let mut sorted = ring.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        if ring.len() < 3 || sorted.len() < ring.len() {
            return format!("the ring at {start} is too short or meets itself");
        }
        if ring[0] != sorted[0] {
            return format!("the ring at {start} doesn't start at its lowest corner");
        }
        rings.push(ring);
        start = end;
    }
    let mut first = 0;
    for &end in &map.area_ends {
        if !rings[first..end].is_sorted() {
            return "rings in the wrong order".into();
        }
        first = end;
    }

    let areas: Vec<Vec<Side>> = (0..count).map(|area| map.sides(area)).collect();
    let mut left = HashMap::new();
    for (area, sides) in areas.iter().enumerate() {
        for &side in sides {
            if left.insert(side, area).is_some() {
                return format!("two areas are on the same side of {side:?}");
            }
        }
    }
    for (&(a, b), &area) in &left {
        if left.get(&(b, a)) == Some(&area) {
            return format!("area {area} has a border inside itself");
        }
        for &other in left.keys() {
            if crosses((a, b), other) || lies_on(other.0, (a, b)) {
                return format!("{:?} crosses or touches {other:?}", (a, b));
            }
        }
        for (side, owner) in [((a, b), Some(area)), ((b, a), left.get(&(b, a)).copied())] {
            for (i, sides) in areas.iter().enumerate() {
                if holds(sides, side) != (Some(i) == owner) {
                    return format!("area {i} is wrong to the left of {side:?}");
                }
            }
        }
    }
    String::new()
}

/// Both functions, on a small map. `wanted` is the one right answer.
fn fits(areas: Areas, max_gap: i64, overlaps: OverlapRule, wanted: Areas, listed: &[String]) {
    let map = Map::from(areas);
    let found = problems(&check(&map, max_gap));
    let without: Vec<String> = listed.iter().map(|p| p.split(", to ").next().unwrap().to_owned() + ", to []").collect();
    assert_eq!(found, without, "from cover_check");

    let cover = clean(&map, max_gap, overlaps);
    let came = Map { points: cover.points, ring_ends: cover.ring_ends, area_ends: cover.area_ends };
    assert_eq!(broken_promise(areas.len(), &came), "");
    let wanted = Map::from(wanted);
    assert_eq!(came.area_ends, wanted.area_ends, "area_ends");
    for area in 0..areas.len() {
        assert_eq!(came.sides(area), wanted.sides(area), "area {area}");
    }
    assert_eq!(came.ring_ends, wanted.ring_ends, "ring_ends");
    assert_eq!(problems(&cover.problems), listed, "from cover_clean");
}

fn refused(points: &[(i32, i32)], ring_ends: &[usize], area_ends: &[usize], max_gap: i64, wanted: &str) {
    let points: Vec<GridPoint> = points.iter().map(|&(x, y)| GridPoint { x, y }).collect();
    let about = format!("{points:?} {ring_ends:?} {area_ends:?} {max_gap}");
    let found = cover_check(&points, ring_ends, area_ends, max_gap).err().map(name);
    assert_eq!(found, Some(wanted), "cover_check: {about}");
    let options = CoverOptions { max_gap, overlaps: FIRST };
    let found = cover_clean(&points, ring_ends, area_ends, options).err().map(name);
    assert_eq!(found, Some(wanted), "cover_clean: {about}");
}

fn grid(points: &[(f64, f64)], origin: (f64, f64), cell: f64) -> Result<Vec<(i32, i32)>, &'static str> {
    let points: Vec<Point2> = points.iter().map(|&(x, y)| Point2 { x, y }).collect();
    let found = to_grid(&points, Point2 { x: origin.0, y: origin.1 }, cell);
    found.map(|points| points.iter().map(|p| (p.x, p.y)).collect()).map_err(name)
}

/// SplitMix64.
struct Random(u64);

impl Random {
    fn below(&mut self, n: i32) -> i32 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) % n as u64) as i32
    }
}

/// Square plots of `side` units in rows, each corner of each one off by up to `error`.
fn plots(count: i32, side: i32, error: i32) -> Map {
    let mut r = Random(1);
    let across = (count - 1).isqrt() + 1;
    let mut map = Map::default();
    for i in 0..count {
        let (x, y) = (i % across * side, i / across * side);
        let mut ring = [(x, y), (x + side, y), (x + side, y + side), (x, y + side)];
        for corner in &mut ring {
            corner.0 += r.below(2 * error + 1) - error;
            corner.1 += r.below(2 * error + 1) - error;
        }
        map.area(&ring);
    }
    map
}

/// Two squares side by side. The ring of the second runs along the shared side `copies` times.
fn copies_of_one_edge(copies: i32) -> Map {
    let mut map = Map::from(&[&[&[(0, 0), (1000, 0), (1000, 1000), (0, 1000)]]]);
    let mut ring = vec![(1000, 0), (2000, 0), (2000, 1000)];
    ring.extend((0..copies).map(|i| (1000, 1000 * (1 - i % 2))));
    map.area(&ring);
    map
}

fn many_in_one_place(count: usize) -> Map {
    let mut map = Map::default();
    for _ in 0..count {
        map.area(&[(0, 0), (10, 0), (10, 10), (0, 10)]);
    }
    map
}

/// A comb with its teeth up, and a bar across all of them.
fn comb(teeth: i32, high: i32) -> Map {
    let mut ring = vec![(0, 0), (30 * teeth - 20, 0)];
    for i in (0..teeth).rev() {
        let x = 30 * i;
        ring.extend([(x + 10, high), (x, high)]);
        if i > 0 {
            ring.extend([(x, 10), (x - 20, 10)]);
        }
    }
    let mut map = Map::default();
    map.area(&ring);
    let (left, low, right) = (-5, high / 2, 30 * teeth - 15);
    map.area(&[(left, low), (right, low), (right, low + 8), (left, low + 8)]);
    map
}

/// Long thin triangles through nearly one place.
fn needles(count: i32) -> Map {
    let mut r = Random(21);
    let mut map = Map::default();
    for _ in 0..count {
        let (x, y) = (r.below(20001) - 10000, r.below(20001) - 10000);
        let mut end = || (r.below(9) - 4 - x, r.below(9) - 4 - y);
        let ring = [(x, y), end(), end()];
        map.area(&ring);
    }
    map
}

fn add(digest: &mut u64, number: i64) {
    *digest = (*digest ^ number as u64).wrapping_mul(0x9E3779B97F4A7C15);
    *digest ^= *digest >> 29;
}

fn add_problems(digest: &mut u64, problems: &[CoverProblem]) {
    for p in problems {
        add(digest, matches!(p.kind, ProblemKind::Gap) as i64);
        for areas in [&p.areas, &p.given_to] {
            add(digest, areas.len() as i64);
            areas.iter().for_each(|&area| add(digest, area as i64));
        }
        for number in [p.double_area, p.at.x.into(), p.at.y.into()] {
            add(digest, number);
        }
    }
}

/// Both functions, on a large map: how many corners, rings and problems come out, and a digest of
/// every number in the one right answer.
fn fits_large(map: &Map, max_gap: i64, overlaps: OverlapRule, counts: [usize; 3], check_digest: u64, clean_digest: u64) {
    let found = check(map, max_gap);
    assert_eq!(found.len(), counts[2], "problems from cover_check");
    let mut digest = 0;
    add_problems(&mut digest, &found);
    assert_eq!(digest, check_digest, "digest from cover_check");

    let cover = clean(map, max_gap, overlaps);
    assert_eq!(cover.area_ends.len(), map.area_ends.len());
    assert_eq!([cover.points.len(), cover.ring_ends.len(), cover.problems.len()], counts);
    let mut digest = 0;
    for p in &cover.points {
        add(&mut digest, p.x.into());
        add(&mut digest, p.y.into());
    }
    for &end in cover.ring_ends.iter().chain(&cover.area_ends) {
        add(&mut digest, end as i64);
    }
    add_problems(&mut digest, &cover.problems);
    assert_eq!(digest, clean_digest, "digest from cover_clean");
}
'''

RUST_TAIL = '''/// Nothing goes in, and nothing comes out.
#[test]
fn three_empty_lists_give_nothing() {
    for overlaps in [FIRST, SMALLEST, LARGEST] {
        let cover = clean(&Map::default(), 5, overlaps);
        assert!(cover.points.is_empty() && cover.ring_ends.is_empty() && cover.area_ends.is_empty());
        assert!(cover.problems.is_empty() && check(&Map::default(), 5).is_empty());
    }
}

/// What comes out has no problems left and comes back the same, on a map where no corner came to
/// lie within a pixel of another area's side.
#[test]
fn what_came_out_fits_already() {
    let cover = clean(&plots(60, 2500, 20), 100, FIRST);
    let first = Map { points: cover.points, ring_ends: cover.ring_ends, area_ends: cover.area_ends };
    let again = clean(&first, 100, FIRST);
    assert!(again.problems.is_empty() && again.points == first.points);
    assert!(again.ring_ends == first.ring_ends && again.area_ends == first.area_ends);
}

/// No plot runs along the gaps past its neighbours.
#[test]
fn no_plot_grows_a_spike() {
    let map = plots(2000, 2500, 20);
    let cover = clean(&map, 100, FIRST);
    let reach = |points: &[GridPoint], ring_ends: &[usize], area_ends: &[usize], area: usize| {
        let ring = |area: usize| if area == 0 { 0 } else { area_ends[area - 1] };
        let point = |ring: usize| if ring == 0 { 0 } else { ring_ends[ring - 1] };
        let corners = &points[point(ring(area))..point(area_ends[area])];
        let (x, y) = (corners.iter().map(|p| p.x), corners.iter().map(|p| p.y));
        [-x.clone().min().unwrap(), x.max().unwrap(), -y.clone().min().unwrap(), y.max().unwrap()]
    };
    for area in 0..2000 {
        let before = reach(&map.points, &map.ring_ends, &map.area_ends, area);
        let after = reach(&cover.points, &cover.ring_ends, &cover.area_ends, area);
        assert!((0..4).all(|i| after[i] <= before[i] + 100), "area {area}: {before:?} {after:?}");
    }
}

/// To whole numbers: halves go up, whatever the sign, and only the result has to be in range.
#[test]
fn floats_to_the_grid() {
    let halves = [(0.5, -0.5), (1.5, -1.5), (2.25, -2.25), (2.75, -2.75), (-0.0, 0.0)];
    assert_eq!(grid(&halves, (0.0, 0.0), 1.0), Ok(vec![(1, 0), (2, -1), (2, -2), (3, -3), (0, 0)]));
    assert_eq!(grid(&[(10.25, 19.5), (9.0, 21.0)], (10.0, 20.0), 0.25), Ok(vec![(1, -2), (-4, 4)]));
    assert_eq!(grid(&[(6e8, -7e9)], (0.0, 0.0), 1000.0), Ok(vec![(600_000, -7_000_000)]));
    assert_eq!(grid(&[(5e8, -5e8), (499_999_999.5, -500_000_000.5)], (0.0, 0.0), 1.0), Ok(vec![(500_000_000, -500_000_000); 2]));
    assert_eq!(grid(&[], (0.0, 0.0), 1.0), Ok(vec![]));
}

#[test]
fn floats_that_the_grid_can_t_hold() {
    let far = Err("CoordinateOutOfRange");
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 500_000_000.5, -500_000_001.0, 1e300] {
        assert_eq!(grid(&[(0.0, 0.0), (bad, 0.0)], (0.0, 0.0), 1.0), far);
        assert_eq!(grid(&[(0.0, bad), (0.0, 0.0)], (0.0, 0.0), 1.0), far);
    }
    assert_eq!(grid(&[(1.0, 0.0)], (0.0, 0.0), 1e-9), far);
    for cell in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(grid(&[], (0.0, 0.0), cell), Err("InvalidOption"));
    }
    assert_eq!(grid(&[(1.0, 2.0)], (0.0, 0.0), -1.0), Err("InvalidOption"));
    // A point that isn't finite comes first, then the options, then a point out of range.
    assert_eq!(grid(&[(6e8, 0.0)], (0.0, 0.0), -1.0), Err("InvalidOption"));
    assert_eq!(grid(&[(6e8, 0.0), (0.0, f64::NAN)], (0.0, f64::INFINITY), -1.0), far);
    for bad in [f64::NAN, f64::INFINITY] {
        assert_eq!(grid(&[], (bad, 0.0), 1.0), Err("InvalidOption"));
        assert_eq!(grid(&[], (0.0, bad), 1.0), Err("InvalidOption"));
    }
}

/// A quick look at whether the tests themselves can see a mistake.
#[test]
fn the_promises_refuse_what_is_wrong() {
    let good: Areas = &[&[&[(0, 0), (9, 0), (9, 9), (0, 9)], &[(3, 3), (3, 6), (6, 6), (6, 3)]], &[&[(9, 0), (12, 0), (9, 9)]]];
    assert_eq!(broken_promise(2, &Map::from(good)), "");
    let bad: [Areas; 9] = [
        &[good[0]],
        &[&[good[0][0]], &[&[(3, 3), (6, 3), (6, 6), (3, 6)]]],
        &[&[good[0][0]], &[&[(3, 3), (3, 6), (6, 6), (6, 3)]]],
        &[&[good[0][1], good[0][0]], good[1]],
        &[good[0], &[&[(12, 0), (9, 9), (9, 0)]]],
        &[good[0], &[&[(9, 0), (9, 9), (12, 0)]]],
        &[good[0], &[&[(9, 1), (12, 0), (9, 9)]]],
        &[good[0], &[&[(8, 0), (12, 0), (9, 9)]]],
        &[good[0], &[&[(9, 0), (12, 0), (12, 0), (9, 9)]]],
    ];
    for (i, areas) in bad.into_iter().enumerate() {
        assert_ne!(broken_promise(2, &Map::from(areas)), "", "{i}");
    }
}
'''


BLOOD_HEAD = '''namespace marrow

// Written by compare/cover/cases.py. Change that file, not this one.

// The three flat lists that hold a map.
priv struct AcceptCoverMap {
    points: Vec<fibrin.GridPoint>
    ring_ends: Vec<u64>
    area_ends: Vec<u64>
}

@derive(Copy, Eq, Show)
priv struct AcceptCoverSide {
    a: fibrin.GridPoint
    b: fibrin.GridPoint
}

priv fn accept_cover_empty() -> AcceptCoverMap {
    AcceptCoverMap { points: [], ring_ends: [], area_ends: [] }
}

priv fn accept_cover_corners(ring: [(i32, i32)]) -> Vec<fibrin.GridPoint> {
    let points: Vec<fibrin.GridPoint> = []
    for corner in ring {
        points.push(fibrin.GridPoint { x: corner.0, y: corner.1 })
    }
    points
}

// Adds an area with one ring.
priv fn accept_cover_add(mut map: AcceptCoverMap, ring: [(i32, i32)]) {
    for p in accept_cover_corners(ring) {
        map.points.push(p)
    }
    map.ring_ends.push(map.points.len())
    map.area_ends.push(map.ring_ends.len())
}

priv fn accept_cover_map(areas: [Vec<Vec<(i32, i32)>>]) -> AcceptCoverMap {
    let map = accept_cover_empty()
    for rings in areas {
        for ring in rings {
            for p in accept_cover_corners(ring) {
                map.points.push(p)
            }
            map.ring_ends.push(map.points.len())
        }
        map.area_ends.push(map.ring_ends.len())
    }
    map
}

priv fn accept_cover_start(ends: [u64], i: u64) -> u64 {
    if i == 0u64 { 0u64 } else { ends[i - 1u64] }
}

priv fn accept_cover_sides(map: AcceptCoverMap, area: u64) -> Vec<AcceptCoverSide> {
    let sides: Vec<AcceptCoverSide> = []
    for ring in accept_cover_start(map.area_ends, area)..map.area_ends[area] {
        let (start, end) = (accept_cover_start(map.ring_ends, ring), map.ring_ends[ring])
        for i in start..end {
            let next = if i + 1u64 == end { start } else { i + 1u64 }
            sides.push(AcceptCoverSide { a: map.points[i], b: map.points[next] })
        }
    }
    sides
}

priv fn accept_cover_list(numbers: [u64]) -> str {
    let texts: Vec<str> = []
    for number in numbers {
        texts.push("$number")
    }
    std.text.join(texts, ", ")
}

priv fn accept_cover_problem(kind: str, areas: [u64], double_area: i64, x: i32, y: i32, given_to: [u64]) -> str {
    "$kind of ${accept_cover_list(areas)}, $double_area at ($x, $y), to ${accept_cover_list(given_to)}"
}

priv fn accept_cover_problems(found: [CoverProblem]) -> Vec<str> {
    let texts: Vec<str> = []
    for p in found {
        let kind = match p.kind {
            .Overlap => "Overlap",
            .Gap => "Gap",
        }
        texts.push(accept_cover_problem(kind, p.areas, p.double_area, p.at.x, p.at.y, p.given_to))
    }
    texts
}

priv fn accept_cover_error(error: CoverError) -> str {
    match error {
        .InvalidRings => "InvalidRings",
        .CoordinateOutOfRange => "CoordinateOutOfRange",
        .InvalidOption => "InvalidOption",
    }
}

priv fn accept_cover_wide(p: fibrin.GridPoint) -> (i64, i64) {
    (p.x.to_i64(), p.y.to_i64())
}

// Twice the surface of the triangle a, b, c, above zero when it turns left.
priv fn accept_cover_turn(a: fibrin.GridPoint, b: fibrin.GridPoint, c: fibrin.GridPoint) -> i64 {
    let (ax, ay) = accept_cover_wide(a)
    let (bx, by) = accept_cover_wide(b)
    let (cx, cy) = accept_cover_wide(c)
    (bx - ax) * (cy - ay) - (by - ay) * (cx - ax)
}

priv fn accept_cover_between(c: i32, a: i32, b: i32) -> bool {
    if a < b { a <= c && c <= b } else { b <= c && c <= a }
}

// Whether c lies on a side, but not at its ends.
priv fn accept_cover_lies_on(c: fibrin.GridPoint, side: AcceptCoverSide) -> bool {
    let (a, b) = (side.a, side.b)
    if (c.x == a.x && c.y == a.y) || (c.x == b.x && c.y == b.y) {
        return false
    }
    accept_cover_between(c.x, a.x, b.x) && accept_cover_between(c.y, a.y, b.y) && accept_cover_turn(a, b, c) == 0i64
}

priv fn accept_cover_apart(p: i64, q: i64) -> bool {
    (p < 0i64 && q > 0i64) || (p > 0i64 && q < 0i64)
}

priv fn accept_cover_crosses(s: AcceptCoverSide, t: AcceptCoverSide) -> bool {
    accept_cover_apart(accept_cover_turn(s.a, s.b, t.a), accept_cover_turn(s.a, s.b, t.b))
        && accept_cover_apart(accept_cover_turn(t.a, t.b, s.a), accept_cover_turn(t.a, t.b, s.b))
}

// Whether the place a hair to the left of the middle of `beside` is inside an odd number of rings.
priv fn accept_cover_holds(sides: [AcceptCoverSide], beside: AcceptCoverSide) -> bool {
    let (px, py) = accept_cover_wide(beside.a)
    let (qx, qy) = accept_cover_wide(beside.b)
    // Twice the middle, and which way is left.
    let (mx, my) = (px + qx, py + qy)
    let (nx, ny) = (py - qy, qx - px)
    let odd = false
    for s in sides {
        let (ax, ay) = accept_cover_wide(s.a)
        let (bx, by) = accept_cover_wide(s.b)
        let a_above = 2i64 * ay > my || (2i64 * ay == my && ny < 0i64)
        let b_above = 2i64 * by > my || (2i64 * by == my && ny < 0i64)
        if a_above != b_above {
            let side = (bx - ax) * (my - 2i64 * ay) - (mx - 2i64 * ax) * (by - ay)
            if side == 0i64 {
                side = (bx - ax) * ny - nx * (by - ay)
            }
            if (side > 0i64) == (by > ay) {
                odd = !odd
            }
        }
    }
    odd
}

// Below zero when p comes before q.
priv fn accept_cover_order(p: fibrin.GridPoint, q: fibrin.GridPoint) -> i64 {
    if p.x != q.x { p.x.to_i64() - q.x.to_i64() } else { p.y.to_i64() - q.y.to_i64() }
}

priv fn accept_cover_rises(p: [fibrin.GridPoint], q: [fibrin.GridPoint]) -> bool {
    for i in 0u64..std.num.min(p.len(), q.len()) {
        let order = accept_cover_order(p[i], q[i])
        if order != 0i64 {
            return order < 0i64
        }
    }
    p.len() < q.len()
}

priv fn accept_cover_ends_fit(ends: [u64], last: u64) -> bool {
    let before = 0u64
    for end in ends {
        if end < before {
            return false
        }
        before = end
    }
    before == last
}

// The first promise of SPEC.md that a small result breaks, or an empty text. Exact.
priv fn accept_cover_broken(count: u64, map: AcceptCoverMap) -> str {
    if map.area_ends.len() != count {
        return "there are ${map.area_ends.len()} areas"
    }
    if !accept_cover_ends_fit(map.ring_ends, map.points.len()) || !accept_cover_ends_fit(map.area_ends, map.ring_ends.len()) {
        return "the lists don't fit"
    }
    for ring in 0u64..map.ring_ends.len() {
        let (start, end) = (accept_cover_start(map.ring_ends, ring), map.ring_ends[ring])
        if end - start < 3u64 {
            return "ring $ring is too short"
        }
        for i in start..end {
            if i > start && accept_cover_order(map.points[start], map.points[i]) > 0i64 {
                return "ring $ring doesn't start at its lowest corner"
            }
            for j in start..i {
                if accept_cover_order(map.points[i], map.points[j]) == 0i64 {
                    return "ring $ring meets itself"
                }
            }
        }
    }
    let areas: Vec<Vec<AcceptCoverSide>> = []
    for area in 0u64..count {
        for ring in (accept_cover_start(map.area_ends, area) + 1u64)..map.area_ends[area] {
            let middle = accept_cover_start(map.ring_ends, ring)
            let before = map.points[accept_cover_start(map.ring_ends, ring - 1u64)..middle]
            if !accept_cover_rises(before, map.points[middle..map.ring_ends[ring]]) {
                return "rings in the wrong order"
            }
        }
        areas.push(accept_cover_sides(map, area))
    }
    for area in 0u64..count {
        for i in 0u64..areas[area].len() {
            let side = areas[area][i]
            let back = AcceptCoverSide { a: side.b, b: side.a }
            // The area on the other side.
            let beyond = count
            for other in 0u64..count {
                for j in 0u64..areas[other].len() {
                    let t = areas[other][j]
                    if t == side && (other != area || i != j) {
                        return "two areas are on the same side of $side"
                    }
                    if t == back {
                        beyond = other
                    }
                    if accept_cover_crosses(side, t) || accept_cover_lies_on(t.a, side) {
                        return "$side crosses or touches $t"
                    }
                }
            }
            if beyond == area {
                return "area $area has a border inside itself"
            }
            for other in 0u64..count {
                if accept_cover_holds(areas[other], side) != (other == area) {
                    return "area $other is wrong to the left of $side"
                }
                if accept_cover_holds(areas[other], back) != (other == beyond) {
                    return "area $other is wrong to the right of $side"
                }
            }
        }
    }
    ""
}

// Both functions, on a small map. `wanted` is the one right answer.
priv fn accept_cover_fits(
    areas: Vec<Vec<Vec<(i32, i32)>>>,
    max_gap: i64,
    overlaps: OverlapRule,
    wanted: Vec<Vec<Vec<(i32, i32)>>>,
    listed: Vec<str>,
) fails { CoverError } {
    let map = accept_cover_map(areas)
    let without: Vec<str> = []
    for text in listed {
        without.push("${text.split(", to ")[0u64]}, to ")
    }
    assert accept_cover_problems(cover_check(map.points, map.ring_ends, map.area_ends, max_gap)?) == without

    let cover = cover_clean(map.points, map.ring_ends, map.area_ends, CoverOptions { max_gap, overlaps })?
    let found = accept_cover_problems(cover.problems)
    let came = AcceptCoverMap { points: cover.points.clone(), ring_ends: cover.ring_ends.clone(), area_ends: cover.area_ends.clone() }
    assert accept_cover_broken(areas.len(), came) == ""
    let right = accept_cover_map(wanted)
    assert came.area_ends == right.area_ends
    for area in 0u64..areas.len() {
        assert accept_cover_sides(came, area) == accept_cover_sides(right, area)
    }
    assert came.ring_ends == right.ring_ends
    assert found == listed
}

priv fn accept_cover_refused(points: Vec<(i32, i32)>, ring_ends: Vec<u64>, area_ends: Vec<u64>, max_gap: i64, wanted: str) {
    let corners = accept_cover_corners(points)
    let (from_check, from_clean) = ("", "")
    try {
        let _ = cover_check(corners, ring_ends, area_ends, max_gap)?
    } catch {
        error => from_check = accept_cover_error(error),
    }
    try {
        let _ = cover_clean(corners, ring_ends, area_ends, CoverOptions { max_gap, overlaps: .First })?
    } catch {
        error => from_clean = accept_cover_error(error),
    }
    assert from_check == wanted
    assert from_clean == wanted
}

// The corners as text, or the error.
priv fn accept_cover_grid(points: Vec<(f64, f64)>, origin: (f64, f64), cell: f64) -> str {
    let floats: Vec<Point2> = []
    for p in points {
        floats.push(Point2 { x: p.0, y: p.1 })
    }
    let texts: Vec<str> = []
    try {
        for p in to_grid(floats, Point2 { x: origin.0, y: origin.1 }, cell)? {
            texts.push("${p.x} ${p.y}")
        }
        std.text.join(texts, ", ")
    } catch {
        error => accept_cover_error(error),
    }
}

// SplitMix64.
@derive(Copy)
priv struct AcceptCoverRandom {
    state: u64
}

@overflow(wrap)
priv fn AcceptCoverRandom.below(mut r: AcceptCoverRandom, n: i32) -> i32 {
    r.state += 0x9E3779B97F4A7C15u64
    let z = r.state
    z = (z ^ (z >> 30u64)) * 0xBF58476D1CE4E5B9u64
    z = (z ^ (z >> 27u64)) * 0x94D049BB133111EBu64
    ((z ^ (z >> 31u64)) % n.to_u64()).to_i32()
}

// Square plots of `side` units in rows, each corner of each one off by up to `error`.
priv fn accept_cover_plots(count: i32, side: i32, error: i32) -> AcceptCoverMap {
    let r = AcceptCoverRandom { state: 1u64 }
    let across = 1i32
    while across * across < count {
        across += 1i32
    }
    let map = accept_cover_empty()
    for i in 0i32..count {
        let (x, y) = (i % across * side, i / across * side)
        let ring: Vec<(i32, i32)> = []
        for (dx, dy) in [(0i32, 0i32), (side, 0i32), (side, side), (0i32, side)] {
            let px = x + dx + r.below(2i32 * error + 1i32) - error
            ring.push((px, y + dy + r.below(2i32 * error + 1i32) - error))
        }
        accept_cover_add(mut map, ring)
    }
    map
}

// Two squares side by side. The ring of the second runs along the shared side `copies` times.
priv fn accept_cover_copies_of_one_edge(copies: i32) -> AcceptCoverMap {
    let map = accept_cover_empty()
    accept_cover_add(mut map, [(0i32, 0i32), (1000i32, 0i32), (1000i32, 1000i32), (0i32, 1000i32)])
    let ring: Vec<(i32, i32)> = [(1000i32, 0i32), (2000i32, 0i32), (2000i32, 1000i32)]
    for i in 0i32..copies {
        ring.push((1000i32, 1000i32 * (1i32 - i % 2i32)))
    }
    accept_cover_add(mut map, ring)
    map
}

priv fn accept_cover_many_in_one_place(count: i32) -> AcceptCoverMap {
    let map = accept_cover_empty()
    for _ in 0i32..count {
        accept_cover_add(mut map, [(0i32, 0i32), (10i32, 0i32), (10i32, 10i32), (0i32, 10i32)])
    }
    map
}

// A comb with its teeth up, and a bar across all of them.
priv fn accept_cover_comb(teeth: i32, high: i32) -> AcceptCoverMap {
    let ring: Vec<(i32, i32)> = [(0i32, 0i32), (30i32 * teeth - 20i32, 0i32)]
    for k in 0i32..teeth {
        let x = 30i32 * (teeth - 1i32 - k)
        ring.push((x + 10i32, high))
        ring.push((x, high))
        if x > 0i32 {
            ring.push((x, 10i32))
            ring.push((x - 20i32, 10i32))
        }
    }
    let map = accept_cover_empty()
    accept_cover_add(mut map, ring)
    let (left, low, right) = (-5i32, high / 2i32, 30i32 * teeth - 15i32)
    accept_cover_add(mut map, [(left, low), (right, low), (right, low + 8i32), (left, low + 8i32)])
    map
}

// Long thin triangles through nearly one place.
priv fn accept_cover_needles(count: i32) -> AcceptCoverMap {
    let r = AcceptCoverRandom { state: 21u64 }
    let map = accept_cover_empty()
    for _ in 0i32..count {
        let x = r.below(20001i32) - 10000i32
        let y = r.below(20001i32) - 10000i32
        let ring: Vec<(i32, i32)> = [(x, y)]
        for _ in 0i32..2i32 {
            let px = r.below(9i32) - 4i32 - x
            ring.push((px, r.below(9i32) - 4i32 - y))
        }
        accept_cover_add(mut map, ring)
    }
    map
}

@overflow(wrap)
priv fn accept_cover_digest(mut digest: u64, number: i64) {
    digest = (digest ^ number.to_u64()) * 0x9E3779B97F4A7C15u64
    digest = digest ^ (digest >> 29u64)
}

priv fn accept_cover_digest_problems(mut digest: u64, problems: [CoverProblem]) {
    for p in problems {
        let gap = match p.kind {
            .Overlap => 0i64,
            .Gap => 1i64,
        }
        accept_cover_digest(mut digest, gap)
        accept_cover_digest(mut digest, p.areas.len().to_i64())
        for area in p.areas {
            accept_cover_digest(mut digest, area.to_i64())
        }
        accept_cover_digest(mut digest, p.given_to.len().to_i64())
        for area in p.given_to {
            accept_cover_digest(mut digest, area.to_i64())
        }
        accept_cover_digest(mut digest, p.double_area)
        accept_cover_digest(mut digest, p.at.x.to_i64())
        accept_cover_digest(mut digest, p.at.y.to_i64())
    }
}

// Both functions, on a large map: how many corners, rings and problems come out, and a digest of
// every number in the one right answer.
priv fn accept_cover_fits_large(
    map: AcceptCoverMap,
    max_gap: i64,
    overlaps: OverlapRule,
    corners: u64,
    rings: u64,
    problems: u64,
    check_digest: u64,
    clean_digest: u64,
) fails { CoverError } {
    let listed = cover_check(map.points, map.ring_ends, map.area_ends, max_gap)?
    assert listed.len() == problems
    let digest = 0u64
    accept_cover_digest_problems(mut digest, listed)
    assert digest == check_digest

    let cover = cover_clean(map.points, map.ring_ends, map.area_ends, CoverOptions { max_gap, overlaps })?
    assert cover.points.len() == corners
    assert cover.ring_ends.len() == rings
    assert cover.area_ends.len() == map.area_ends.len()
    assert cover.problems.len() == problems
    digest = 0u64
    for p in cover.points {
        accept_cover_digest(mut digest, p.x.to_i64())
        accept_cover_digest(mut digest, p.y.to_i64())
    }
    for end in cover.ring_ends {
        accept_cover_digest(mut digest, end.to_i64())
    }
    for end in cover.area_ends {
        accept_cover_digest(mut digest, end.to_i64())
    }
    accept_cover_digest_problems(mut digest, cover.problems)
    assert digest == clean_digest
}
'''

BLOOD_TAIL = '''// Nothing goes in, and nothing comes out.
test "three empty lists give nothing" {
    let rules: [OverlapRule; 3] = [.First, .Smallest, .Largest]
    for overlaps in rules {
        let cover = cover_clean([], [], [], CoverOptions { max_gap: 5i64, overlaps })?
        assert cover.points.is_empty() && cover.ring_ends.is_empty() && cover.area_ends.is_empty()
        assert cover.problems.is_empty() && cover_check([], [], [], 5i64)?.is_empty()
    }
}

// What comes out has no problems left and comes back the same, on a map where no corner came to lie
// within a pixel of another area's side.
test "what came out fits already" {
    let map = accept_cover_plots(60i32, 2500i32, 20i32)
    let options = CoverOptions { max_gap: 100i64, overlaps: .First }
    let first = cover_clean(map.points, map.ring_ends, map.area_ends, options)?
    let again = cover_clean(first.points, first.ring_ends, first.area_ends, options)?
    assert again.problems.is_empty()
    assert again.points == first.points && again.ring_ends == first.ring_ends && again.area_ends == first.area_ends
}

priv fn accept_cover_reach(points: [fibrin.GridPoint], ring_ends: [u64], area_ends: [u64], area: u64) -> Vec<i32> {
    let ring = accept_cover_start(area_ends, area)
    let first = points[accept_cover_start(ring_ends, ring)]
    let reach: Vec<i32> = [-first.x, first.x, -first.y, first.y]
    for p in points[accept_cover_start(ring_ends, ring)..ring_ends[area_ends[area] - 1]] {
        let sides: Vec<i32> = [-p.x, p.x, -p.y, p.y]
        for i in 0..4u64 { reach[i] = std.num.max(reach[i], sides[i]) }
    }
    reach
}

// No plot runs along the gaps past its neighbours.
test "no plot grows a spike" {
    let map = accept_cover_plots(2000i32, 2500i32, 20i32)
    let options = CoverOptions { max_gap: 100i64, overlaps: .First }
    let cover = cover_clean(map.points, map.ring_ends, map.area_ends, options)?
    for area in 0..2000u64 {
        let before = accept_cover_reach(map.points, map.ring_ends, map.area_ends, area)
        let after = accept_cover_reach(cover.points, cover.ring_ends, cover.area_ends, area)
        for i in 0..4u64 { assert after[i] <= before[i] + 100i32 }
    }
}

// To whole numbers: halves go up, whatever the sign, and only the result has to be in range.
test "floats to the grid" {
    assert accept_cover_grid([(0.5, -0.5), (1.5, -1.5), (2.25, -2.25), (2.75, -2.75), (-0.0, 0.0)], (0.0, 0.0), 1.0) == "1 0, 2 -1, 2 -2, 3 -3, 0 0"
    assert accept_cover_grid([(10.25, 19.5), (9.0, 21.0)], (10.0, 20.0), 0.25) == "1 -2, -4 4"
    assert accept_cover_grid([(6.0e8, -7.0e9)], (0.0, 0.0), 1000.0) == "600000 -7000000"
    assert accept_cover_grid([(5.0e8, -5.0e8), (499999999.5, -500000000.5)], (0.0, 0.0), 1.0) == "500000000 -500000000, 500000000 -500000000"
    assert accept_cover_grid([], (0.0, 0.0), 1.0) == ""
}

test "floats that the grid can't hold" {
    let nothing: f64 = 0.0
    let nan = nothing / nothing
    let endless = 1.0f64 / nothing
    for bad in [nan, endless, -endless, 500000000.5, -500000001.0, 1.0e300] {
        assert accept_cover_grid([(0.0, 0.0), (bad, 0.0)], (0.0, 0.0), 1.0) == "CoordinateOutOfRange"
        assert accept_cover_grid([(0.0, bad), (0.0, 0.0)], (0.0, 0.0), 1.0) == "CoordinateOutOfRange"
    }
    assert accept_cover_grid([(1.0, 0.0)], (0.0, 0.0), 1.0e-9) == "CoordinateOutOfRange"
    for cell in [nothing, -1.0, nan, endless] {
        assert accept_cover_grid([], (0.0, 0.0), cell) == "InvalidOption"
    }
    assert accept_cover_grid([(1.0, 2.0)], (0.0, 0.0), -1.0) == "InvalidOption"
    // A point that isn't finite comes first, then the options, then a point out of range.
    assert accept_cover_grid([(6.0e8, 0.0)], (0.0, 0.0), -1.0) == "InvalidOption"
    assert accept_cover_grid([(6.0e8, 0.0), (0.0, nan)], (0.0, endless), -1.0) == "CoordinateOutOfRange"
    for bad in [nan, endless] {
        assert accept_cover_grid([], (bad, 0.0), 1.0) == "InvalidOption"
        assert accept_cover_grid([], (0.0, bad), 1.0) == "InvalidOption"
    }
}

// A quick look at whether the tests themselves can see a mistake.
test "the promises refuse what is wrong" {
    let square: Vec<(i32, i32)> = [(0, 0), (9, 0), (9, 9), (0, 9)]
    let hole: Vec<(i32, i32)> = [(3, 3), (3, 6), (6, 6), (6, 3)]
    let wedge: Vec<(i32, i32)> = [(9, 0), (12, 0), (9, 9)]
    assert accept_cover_broken(2u64, accept_cover_map([[square.clone(), hole.clone()], [wedge.clone()]])) == ""
    assert accept_cover_broken(2u64, accept_cover_map([[square.clone(), hole.clone()]])) != ""
    assert accept_cover_broken(2u64, accept_cover_map([[square.clone()], [[(3, 3), (6, 3), (6, 6), (3, 6)]]])) != ""
    assert accept_cover_broken(2u64, accept_cover_map([[square.clone()], [hole.clone()]])) != ""
    assert accept_cover_broken(2u64, accept_cover_map([[hole.clone(), square.clone()], [wedge.clone()]])) != ""
    let bad: Vec<Vec<(i32, i32)>> = [
        [(12, 0), (9, 9), (9, 0)],
        [(9, 0), (9, 9), (12, 0)],
        [(9, 1), (12, 0), (9, 9)],
        [(8, 0), (12, 0), (9, 9)],
        [(9, 0), (12, 0), (12, 0), (9, 9)],
    ]
    for ring in bad {
        assert accept_cover_broken(2u64, accept_cover_map([[square.clone(), hole.clone()], [ring.clone()]])) != ""
    }
}
'''
