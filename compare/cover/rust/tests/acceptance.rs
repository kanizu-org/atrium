// Written by compare/cover/cases.py. Change that file, not this one.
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

/// Nothing to do.
#[test]
fn one_square_stays_as_it_is() {
    fits(
        &[
            &[&[(0, 0), (10, 0), (10, 10), (0, 10)]],
        ],
        5,
        FIRST,
        &[
            &[&[(0, 0), (10, 0), (10, 10), (0, 10)]],
        ],
        &[
        ],
    );
}

/// An outline that turns right, a hole that turns left, rings in another order.
#[test]
fn rings_are_turned_the_right_way_and_start_at_their_lowest_corner() {
    fits(
        &[
            &[&[(80, 20), (60, 20), (60, 0), (80, 0)], &[(10, 10), (40, 10), (40, 40), (10, 40)], &[(0, 50), (50, 50), (50, 0), (0, 0)]],
        ],
        5,
        FIRST,
        &[
            &[&[(0, 0), (50, 0), (50, 50), (0, 50)], &[(10, 10), (10, 40), (40, 40), (40, 10)], &[(60, 0), (80, 0), (80, 20), (60, 20)]],
        ],
        &[
        ],
    );
}

/// Four rooms and one in a hole, all with each other's corners.
#[test]
fn neighbours_that_fit_already_come_back_the_same() {
    fits(
        &[
            &[&[(0, 0), (50, 0), (50, 20), (50, 50), (20, 50), (0, 50)], &[(10, 10), (10, 30), (30, 30), (30, 10)]],
            &[&[(50, 0), (90, 0), (90, 20), (50, 20)]],
            &[&[(50, 20), (90, 20), (90, 50), (50, 50)]],
            &[&[(0, 50), (20, 50), (50, 50), (90, 50), (90, 60), (0, 60)]],
            &[&[(10, 10), (30, 10), (30, 30), (10, 30)]],
        ],
        8,
        SMALLEST,
        &[
            &[&[(0, 0), (50, 0), (50, 20), (50, 50), (20, 50), (0, 50)], &[(10, 10), (10, 30), (30, 30), (30, 10)]],
            &[&[(50, 0), (90, 0), (90, 20), (50, 20)]],
            &[&[(50, 20), (90, 20), (90, 50), (50, 50)]],
            &[&[(0, 50), (20, 50), (50, 50), (90, 50), (90, 60), (0, 60)]],
            &[&[(10, 10), (30, 10), (30, 30), (10, 30)]],
        ],
        &[
        ],
    );
}

/// Each of three neighbours gets the corners of the others.
#[test]
fn a_shared_side_with_corners_in_different_places() {
    fits(
        &[
            &[&[(0, 0), (30, 0), (30, 7), (30, 20), (0, 20)]],
            &[&[(30, 0), (50, 0), (50, 12), (30, 12), (30, 5)]],
            &[&[(30, 12), (50, 12), (50, 20), (30, 20), (30, 17)]],
        ],
        0,
        FIRST,
        &[
            &[&[(0, 0), (30, 0), (30, 5), (30, 7), (30, 12), (30, 17), (30, 20), (0, 20)]],
            &[&[(30, 0), (50, 0), (50, 12), (30, 12), (30, 7), (30, 5)]],
            &[&[(30, 12), (50, 12), (50, 20), (30, 20), (30, 17)]],
        ],
        &[
        ],
    );
}

/// A flat ring on a side, one across an area, and a spike that folds back.
#[test]
fn flat_rings_and_spikes_leave_only_their_corners() {
    fits(
        &[
            &[&[(0, 0), (10, 0), (10, 10), (0, 10)]],
            &[&[(10, 2), (10, 6), (10, 4)], &[(-5, 5), (20, 5), (7, 5)]],
            &[&[(20, 0), (30, 0), (30, 10), (20, 10), (20, 5), (15, 5), (20, 5)]],
        ],
        3,
        FIRST,
        &[
            &[&[(0, 0), (10, 0), (10, 2), (10, 4), (10, 5), (10, 6), (10, 10), (0, 10), (0, 5)]],
            &[],
            &[&[(20, 0), (30, 0), (30, 10), (20, 10), (20, 5)]],
        ],
        &[
        ],
    );
}

/// It has no edges, but its corner is a node like any other, also half a unit beside a side.
#[test]
fn a_ring_that_is_one_place() {
    fits(
        &[
            &[&[(0, 0), (10, 0), (10, 10), (0, 10)]],
            &[&[(10, 4), (10, 4), (10, 4)], &[(4, 0), (4, 0), (4, 0)]],
            &[&[(10, 0), (20, 0), (21, 10), (10, 10)], &[(20, 5), (20, 5), (20, 5)], &[(12, 4), (12, 4), (12, 4)]],
        ],
        0,
        FIRST,
        &[
            &[&[(0, 0), (4, 0), (10, 0), (10, 4), (10, 10), (0, 10)]],
            &[],
            &[&[(10, 0), (20, 0), (20, 5), (21, 10), (10, 10), (10, 4)]],
        ],
        &[
        ],
    );
}

/// The same corner two and three times in a row, also at the end.
#[test]
fn repeated_corners_count_once() {
    fits(
        &[
            &[&[(0, 0), (0, 0), (9, 0), (9, 9), (9, 9), (9, 9), (0, 9), (0, 0)]],
            &[&[(9, 0), (9, 0), (9, 9)]],
        ],
        0,
        FIRST,
        &[
            &[&[(0, 0), (9, 0), (9, 9), (0, 9)]],
            &[],
        ],
        &[
        ],
    );
}

/// Two flat edges cross a steep one half a unit apart.
#[test]
fn crossings_that_round_to_the_same_node() {
    fits(
        &[
            &[&[(0, 0), (20, 1), (20, 20), (0, 20)]],
            &[&[(9, -10), (11, -10), (11, 10), (9, 10)]],
            &[&[(0, 0), (20, 0), (20, -20), (0, -20)]],
        ],
        0,
        FIRST,
        &[
            &[&[(0, 0), (9, 0), (11, 1), (20, 1), (20, 20), (0, 20)]],
            &[&[(9, -10), (11, -10), (11, 0), (11, 1), (9, 0)]],
            &[&[(0, -20), (20, -20), (20, 0), (11, 0), (11, -10), (9, -10), (9, 0), (0, 0)]],
        ],
        &[
            problem("Overlap", &[1, 2], 40, (9, -10), &[1]),
            problem("Overlap", &[0, 1], 38, (9, 0), &[0]),
        ],
    );
}

/// Edges that cross at (2.5, 2.5) and at (-2.5, -2.5).
#[test]
fn halves_go_up_on_both_sides_of_zero() {
    fits(
        &[
            &[&[(0, 0), (5, 5), (0, 5)]],
            &[&[(0, 5), (5, 0), (5, 5)]],
            &[&[(0, 0), (-5, -5), (0, -5)]],
            &[&[(0, -5), (-5, 0), (-5, -5)]],
        ],
        0,
        FIRST,
        &[
            &[&[(0, 0), (3, 3), (5, 5), (0, 5)]],
            &[&[(3, 3), (5, 0), (5, 5)]],
            &[&[(-5, -5), (0, -5), (0, 0), (-2, -2)]],
            &[&[(-5, -5), (-2, -2), (-5, 0)]],
        ],
        &[
            problem("Overlap", &[2, 3], 15, (-5, -5), &[2]),
            problem("Overlap", &[0, 1], 10, (0, 5), &[0]),
        ],
    );
}

/// An edge through (2.5, 2.5) goes to the corner at (3, 3) and not to the one at (2, 2).
#[test]
fn a_pixel_has_its_lower_left_corner_but_not_its_upper_right_one() {
    fits(
        &[
            &[&[(0, 5), (5, 0), (12, 12)]],
            &[&[(2, 2), (-9, 1), (1, -9)]],
            &[&[(3, 3), (9, 8), (8, 9)]],
        ],
        0,
        SMALLEST,
        &[
            &[&[(0, 5), (3, 3), (8, 9)], &[(3, 3), (5, 0), (9, 8)], &[(8, 9), (9, 8), (12, 12)]],
            &[&[(-9, 1), (1, -9), (2, 2)]],
            &[&[(3, 3), (9, 8), (8, 9)]],
        ],
        &[
            problem("Overlap", &[0, 2], 11, (3, 3), &[2]),
        ],
    );
}

/// An edge from (0, 1) to (6, 7) touches the pixels of (2, 2) and of (2, 4) in one corner only.
#[test]
fn a_pixel_has_neither_its_upper_left_nor_its_lower_right_corner() {
    fits(
        &[
            &[&[(0, 1), (6, 7), (6, 20), (-9, 20)]],
            &[&[(2, 2), (9, -9), (9, 2)]],
            &[&[(2, 4), (3, 15), (-3, 15)]],
        ],
        0,
        SMALLEST,
        &[
            &[&[(-9, 20), (0, 1), (6, 7), (6, 20)], &[(-3, 15), (3, 15), (2, 4)]],
            &[&[(2, 2), (9, -9), (9, 2)]],
            &[&[(-3, 15), (2, 4), (3, 15)]],
        ],
        &[
            problem("Overlap", &[0, 2], 66, (-3, 15), &[2]),
        ],
    );
}

/// Three crossings, two nodes.
#[test]
fn three_edges_that_cross_in_nearly_one_place() {
    fits(
        &[
            &[&[(0, 0), (100, 61), (100, -40)]],
            &[&[(0, 61), (100, 0), (100, 90)]],
            &[&[(49, -50), (51, 110), (-30, 30)]],
        ],
        0,
        LARGEST,
        &[
            &[&[(49, -20), (100, -40), (100, 0), (100, 61), (50, 31), (50, 30)]],
            &[&[(0, 61), (1, 60), (2, 62)], &[(50, 31), (100, 61), (100, 90), (51, 76)]],
            &[&[(-30, 30), (0, 0), (49, -50), (49, -20), (50, 30), (50, 31), (51, 76), (51, 110), (2, 62), (1, 60)]],
        ],
        &[
            problem("Overlap", &[0, 2], 2470, (0, 0), &[2]),
            problem("Overlap", &[1, 2], 2318, (1, 60), &[2]),
            problem("Overlap", &[0, 1], 3100, (50, 30), &[0]),
        ],
    );
}

/// The edge from (0, 2) to (2, 1) goes to (1, 2), and only its second part passes the corner at (2, 2).
#[test]
fn a_part_of_an_edge_that_passes_one_more_pixel() {
    fits(
        &[
            &[&[(0, 1), (2, 2), (2, 9), (0, 9)]],
            &[&[(0, 2), (2, 1), (2, -9), (0, -9)]],
        ],
        0,
        FIRST,
        &[
            &[&[(0, 1), (1, 2), (2, 2), (2, 9), (0, 9), (0, 2)]],
            &[&[(0, -9), (2, -9), (2, 1), (1, 2), (0, 1)]],
        ],
        &[
            problem("Overlap", &[0, 1], 1, (0, 1), &[0]),
        ],
    );
}

/// Rounding moves a border onto a corner that lay just beyond it, and the sliver between is gone.
#[test]
fn an_edge_pulled_over_a_corner() {
    fits(
        &[
            &[&[(0, 0), (100, 1), (100, 30), (0, 30)]],
            &[&[(0, 0), (50, 0), (100, 0), (100, -30), (0, -30)]],
            &[&[(100, 0), (120, 0), (120, 30), (100, 1)]],
        ],
        0,
        FIRST,
        &[
            &[&[(0, 0), (50, 0), (100, 1), (100, 30), (0, 30)]],
            &[&[(0, -30), (100, -30), (100, 0), (50, 0), (0, 0)]],
            &[&[(100, 0), (120, 0), (120, 30), (100, 1)]],
        ],
        &[
        ],
    );
}

/// It has no ground after rounding, and that is no problem to list.
#[test]
fn an_area_thinner_than_a_pixel_is_gone() {
    fits(
        &[
            &[&[(0, 0), (1000, 1), (500, 0)]],
            &[&[(0, 10), (9, 10), (9, 19), (0, 19)]],
            &[&[(20, 10), (29, 10), (29, 19), (20, 19)], &[(0, 5), (700, 6), (350, 5)]],
        ],
        1,
        FIRST,
        &[
            &[],
            &[&[(0, 10), (9, 10), (9, 19), (0, 19)]],
            &[&[(20, 10), (29, 10), (29, 19), (20, 19)]],
        ],
        &[
        ],
    );
}

/// The hall was drawn first and takes everything.
#[test]
fn nested_areas_and_the_first_one() {
    fits(
        &[
            &[&[(0, 0), (100, 0), (100, 100), (0, 100)]],
            &[&[(20, 20), (80, 20), (80, 80), (20, 80)]],
            &[&[(40, 40), (60, 40), (60, 60), (40, 60)]],
        ],
        0,
        FIRST,
        &[
            &[&[(0, 0), (100, 0), (100, 100), (0, 100)]],
            &[],
            &[],
        ],
        &[
            problem("Overlap", &[0, 1], 6400, (20, 20), &[0]),
            problem("Overlap", &[0, 1, 2], 800, (40, 40), &[0]),
        ],
    );
}

/// Each room keeps its ground.
#[test]
fn nested_areas_and_the_smallest_one() {
    fits(
        &[
            &[&[(0, 0), (100, 0), (100, 100), (0, 100)]],
            &[&[(20, 20), (80, 20), (80, 80), (20, 80)]],
            &[&[(40, 40), (60, 40), (60, 60), (40, 60)]],
        ],
        0,
        SMALLEST,
        &[
            &[&[(0, 0), (100, 0), (100, 100), (0, 100)], &[(20, 20), (20, 80), (80, 80), (80, 20)]],
            &[&[(20, 20), (80, 20), (80, 80), (20, 80)], &[(40, 40), (40, 60), (60, 60), (60, 40)]],
            &[&[(40, 40), (60, 40), (60, 60), (40, 60)]],
        ],
        &[
            problem("Overlap", &[0, 1], 6400, (20, 20), &[1]),
            problem("Overlap", &[0, 1, 2], 800, (40, 40), &[2]),
        ],
    );
}

/// The order of the list is turned round.
#[test]
fn nested_areas_and_the_largest_one() {
    fits(
        &[
            &[&[(40, 40), (60, 40), (60, 60), (40, 60)]],
            &[&[(20, 20), (80, 20), (80, 80), (20, 80)]],
            &[&[(0, 0), (100, 0), (100, 100), (0, 100)]],
        ],
        0,
        LARGEST,
        &[
            &[],
            &[],
            &[&[(0, 0), (100, 0), (100, 100), (0, 100)]],
        ],
        &[
            problem("Overlap", &[1, 2], 6400, (20, 20), &[2]),
            problem("Overlap", &[0, 1, 2], 800, (40, 40), &[2]),
        ],
    );
}

/// A hole and an area in it that share one corner with the outline.
#[test]
fn an_island_that_touches_the_shore_in_a_corner() {
    fits(
        &[
            &[&[(0, 0), (40, 0), (40, 40), (0, 40)], &[(0, 0), (10, 30), (30, 10)]],
            &[&[(0, 0), (20, 10), (10, 20)]],
            &[&[(30, 10), (20, 16), (20, 20)]],
        ],
        2,
        FIRST,
        &[
            &[&[(0, 0), (10, 30), (20, 20), (30, 10)], &[(0, 0), (40, 0), (40, 40), (0, 40)]],
            &[&[(0, 0), (20, 10), (10, 20)]],
            &[&[(20, 16), (30, 10), (20, 20)]],
        ],
        &[
        ],
    );
}

/// The ground between them is an outer ring of its own.
#[test]
fn holes_that_touch_each_other_in_two_corners() {
    fits(
        &[
            &[&[(0, 0), (60, 0), (60, 60), (0, 60)], &[(10, 30), (30, 10), (50, 30), (30, 20)], &[(10, 30), (30, 40), (50, 30), (30, 50)]],
        ],
        0,
        FIRST,
        &[
            &[&[(0, 0), (60, 0), (60, 60), (0, 60)], &[(10, 30), (30, 20), (50, 30), (30, 40)], &[(10, 30), (30, 50), (50, 30), (30, 10)]],
        ],
        &[
        ],
    );
}

/// One area of four squares around a hole, which touch in corners only.
#[test]
fn rooms_that_touch_across_a_corner() {
    fits(
        &[
            &[&[(20, 0), (40, 0), (40, 20), (20, 20)], &[(0, 20), (20, 20), (20, 40), (0, 40)], &[(40, 20), (60, 20), (60, 40), (40, 40)], &[(20, 40), (40, 40), (40, 60), (20, 60)]],
            &[&[(0, 0), (20, 0), (20, 20), (0, 20)], &[(40, 40), (60, 40), (60, 60), (40, 60)]],
        ],
        5,
        FIRST,
        &[
            &[&[(0, 20), (20, 20), (20, 40), (0, 40)], &[(20, 0), (40, 0), (40, 20), (20, 20)], &[(20, 40), (40, 40), (40, 60), (20, 60)], &[(40, 20), (60, 20), (60, 40), (40, 40)]],
            &[&[(0, 0), (20, 0), (20, 20), (0, 20)], &[(40, 40), (60, 40), (60, 60), (40, 60)]],
        ],
        &[
        ],
    );
}

/// They become one ring, and part of a side is enough.
#[test]
fn two_rings_of_one_area_that_share_a_side() {
    fits(
        &[
            &[&[(0, 0), (10, 0), (10, 10), (0, 10)], &[(10, 0), (20, 0), (20, 10), (10, 10)]],
            &[&[(0, 30), (10, 30), (10, 40), (0, 40)], &[(10, 35), (20, 35), (20, 45), (10, 45)]],
        ],
        0,
        FIRST,
        &[
            &[&[(0, 0), (10, 0), (20, 0), (20, 10), (10, 10), (0, 10)]],
            &[&[(0, 30), (10, 30), (10, 35), (20, 35), (20, 45), (10, 45), (10, 40), (0, 40)]],
        ],
        &[
        ],
    );
}

/// Twice is nothing and three times is once.
#[test]
fn a_ring_listed_twice_cancels_out() {
    fits(
        &[
            &[&[(0, 0), (10, 0), (10, 10), (0, 10)], &[(0, 0), (10, 0), (10, 10), (0, 10)]],
            &[&[(20, 0), (29, 0), (29, 9), (20, 9)], &[(20, 9), (29, 9), (29, 0), (20, 0)], &[(20, 0), (29, 0), (29, 9), (20, 9)]],
        ],
        0,
        FIRST,
        &[
            &[],
            &[&[(20, 0), (29, 0), (29, 9), (20, 9)]],
        ],
        &[
        ],
    );
}

/// Each place is inside twice.
#[test]
fn a_ring_that_goes_round_twice_has_no_ground() {
    fits(
        &[
            &[&[(0, 0), (10, 0), (10, 10), (0, 10), (0, 0), (10, 0), (10, 10), (0, 10)]],
            &[&[(0, 0), (10, 0), (10, 5), (0, 5), (0, 0), (10, 0), (10, 10), (0, 10)]],
        ],
        0,
        FIRST,
        &[
            &[],
            &[&[(0, 5), (10, 5), (10, 10), (0, 10)]],
        ],
        &[
        ],
    );
}

/// Its middle is outside, and wide enough to stay.
#[test]
fn a_star_that_crosses_itself() {
    fits(
        &[
            &[&[(0, -100), (59, 81), (-95, -31), (95, -31), (-59, 81)]],
        ],
        20,
        FIRST,
        &[
            &[&[(-95, -31), (-22, -31), (-36, 12)], &[(-59, 81), (-36, 12), (0, 38)], &[(-22, -31), (0, -100), (22, -31)], &[(0, 38), (36, 12), (59, 81)], &[(22, -31), (95, -31), (36, 12)]],
        ],
        &[
        ],
    );
}

/// Its middle is outside, and narrow enough to be filled.
#[test]
fn a_small_star_that_crosses_itself() {
    fits(
        &[
            &[&[(0, -10), (6, 8), (-9, -3), (9, -3), (-6, 8)]],
        ],
        12,
        FIRST,
        &[
            &[&[(-9, -3), (-2, -3), (0, -10), (2, -3), (9, -3), (4, 1), (6, 8), (0, 4), (-6, 8), (-4, 1)]],
        ],
        &[
            problem("Gap", &[0], 72, (-4, 1), &[0]),
        ],
    );
}

/// Three areas over one another.
#[test]
fn an_overlap_goes_to_the_first_area() {
    fits(
        &[
            &[&[(0, 0), (40, 0), (40, 30), (0, 30)]],
            &[&[(30, 10), (50, 10), (50, 20), (30, 20)]],
            &[&[(35, -5), (65, -5), (65, 45), (35, 45)]],
        ],
        0,
        FIRST,
        &[
            &[&[(0, 0), (35, 0), (40, 0), (40, 10), (40, 20), (40, 30), (35, 30), (0, 30)]],
            &[&[(40, 10), (50, 10), (50, 20), (40, 20)]],
            &[&[(35, -5), (65, -5), (65, 45), (35, 45), (35, 30), (40, 30), (40, 20), (50, 20), (50, 10), (40, 10), (40, 0), (35, 0)]],
        ],
        &[
            problem("Overlap", &[0, 1], 100, (30, 10), &[0]),
            problem("Overlap", &[0, 2], 100, (35, 0), &[0]),
            problem("Overlap", &[0, 1, 2], 100, (35, 10), &[0]),
            problem("Overlap", &[0, 2], 100, (35, 20), &[0]),
            problem("Overlap", &[1, 2], 200, (40, 10), &[1]),
        ],
    );
}

/// Three areas over one another.
#[test]
fn an_overlap_goes_to_the_smallest_area() {
    fits(
        &[
            &[&[(0, 0), (40, 0), (40, 30), (0, 30)]],
            &[&[(30, 10), (50, 10), (50, 20), (30, 20)]],
            &[&[(35, -5), (65, -5), (65, 45), (35, 45)]],
        ],
        0,
        SMALLEST,
        &[
            &[&[(0, 0), (35, 0), (40, 0), (40, 10), (35, 10), (30, 10), (30, 20), (35, 20), (40, 20), (40, 30), (35, 30), (0, 30)]],
            &[&[(30, 10), (35, 10), (40, 10), (50, 10), (50, 20), (40, 20), (35, 20), (30, 20)]],
            &[&[(35, -5), (65, -5), (65, 45), (35, 45), (35, 30), (40, 30), (40, 20), (50, 20), (50, 10), (40, 10), (40, 0), (35, 0)]],
        ],
        &[
            problem("Overlap", &[0, 1], 100, (30, 10), &[1]),
            problem("Overlap", &[0, 2], 100, (35, 0), &[0]),
            problem("Overlap", &[0, 1, 2], 100, (35, 10), &[1]),
            problem("Overlap", &[0, 2], 100, (35, 20), &[0]),
            problem("Overlap", &[1, 2], 200, (40, 10), &[1]),
        ],
    );
}

/// Three areas over one another.
#[test]
fn an_overlap_goes_to_the_largest_area() {
    fits(
        &[
            &[&[(0, 0), (40, 0), (40, 30), (0, 30)]],
            &[&[(30, 10), (50, 10), (50, 20), (30, 20)]],
            &[&[(35, -5), (65, -5), (65, 45), (35, 45)]],
        ],
        0,
        LARGEST,
        &[
            &[&[(0, 0), (35, 0), (35, 10), (35, 20), (35, 30), (0, 30)]],
            &[],
            &[&[(35, -5), (65, -5), (65, 45), (35, 45), (35, 30), (35, 20), (35, 10), (35, 0)]],
        ],
        &[
            problem("Overlap", &[0, 1], 100, (30, 10), &[0]),
            problem("Overlap", &[0, 2], 100, (35, 0), &[2]),
            problem("Overlap", &[0, 1, 2], 100, (35, 10), &[2]),
            problem("Overlap", &[0, 2], 100, (35, 20), &[2]),
            problem("Overlap", &[1, 2], 200, (40, 10), &[2]),
        ],
    );
}

/// The same three areas, the last one first.
#[test]
fn the_order_of_the_areas_doesn_t_matter() {
    fits(
        &[
            &[&[(35, -5), (65, -5), (65, 45), (35, 45)]],
            &[&[(30, 10), (50, 10), (50, 20), (30, 20)]],
            &[&[(0, 0), (40, 0), (40, 30), (0, 30)]],
        ],
        0,
        SMALLEST,
        &[
            &[&[(35, -5), (65, -5), (65, 45), (35, 45), (35, 30), (40, 30), (40, 20), (50, 20), (50, 10), (40, 10), (40, 0), (35, 0)]],
            &[&[(30, 10), (35, 10), (40, 10), (50, 10), (50, 20), (40, 20), (35, 20), (30, 20)]],
            &[&[(0, 0), (35, 0), (40, 0), (40, 10), (35, 10), (30, 10), (30, 20), (35, 20), (40, 20), (40, 30), (35, 30), (0, 30)]],
        ],
        &[
            problem("Overlap", &[1, 2], 100, (30, 10), &[1]),
            problem("Overlap", &[0, 2], 100, (35, 0), &[2]),
            problem("Overlap", &[0, 1, 2], 100, (35, 10), &[1]),
            problem("Overlap", &[0, 2], 100, (35, 20), &[2]),
            problem("Overlap", &[0, 1], 200, (40, 10), &[1]),
        ],
    );
}

/// The lowest number wins, though the shapes differ.
#[test]
fn areas_with_the_same_surface_and_the_smallest_one() {
    fits(
        &[
            &[&[(5, 0), (11, 0), (11, 10), (5, 10)]],
            &[&[(0, 0), (10, 0), (10, 6), (0, 6)]],
            &[&[(8, 4), (20, 4), (20, 9), (8, 9)]],
        ],
        0,
        SMALLEST,
        &[
            &[&[(5, 0), (10, 0), (11, 0), (11, 4), (11, 9), (11, 10), (5, 10), (5, 6)]],
            &[&[(0, 0), (5, 0), (5, 6), (0, 6)]],
            &[&[(11, 4), (20, 4), (20, 9), (11, 9)]],
        ],
        &[
            problem("Overlap", &[0, 1], 52, (5, 0), &[0]),
            problem("Overlap", &[0, 1, 2], 8, (8, 4), &[0]),
            problem("Overlap", &[0, 2], 22, (8, 6), &[0]),
        ],
    );
}

/// The lowest number wins, though the shapes differ.
#[test]
fn areas_with_the_same_surface_and_the_largest_one() {
    fits(
        &[
            &[&[(5, 0), (11, 0), (11, 10), (5, 10)]],
            &[&[(0, 0), (10, 0), (10, 6), (0, 6)]],
            &[&[(8, 4), (20, 4), (20, 9), (8, 9)]],
        ],
        0,
        LARGEST,
        &[
            &[&[(5, 0), (10, 0), (11, 0), (11, 4), (11, 9), (11, 10), (5, 10), (5, 6)]],
            &[&[(0, 0), (5, 0), (5, 6), (0, 6)]],
            &[&[(11, 4), (20, 4), (20, 9), (11, 9)]],
        ],
        &[
            problem("Overlap", &[0, 1], 52, (5, 0), &[0]),
            problem("Overlap", &[0, 1, 2], 8, (8, 4), &[0]),
            problem("Overlap", &[0, 2], 22, (8, 6), &[0]),
        ],
    );
}

/// The larger outline has the smaller surface, and part of one is drawn twice.
#[test]
fn a_surface_counts_without_holes() {
    fits(
        &[
            &[&[(0, 0), (100, 0), (100, 100), (0, 100)], &[(5, 5), (95, 5), (95, 95), (5, 95)]],
            &[&[(97, 0), (147, 0), (147, 50), (97, 50)]],
            &[&[(0, 98), (60, 98), (60, 158), (0, 158)], &[(0, 100), (60, 100), (60, 157), (0, 157)]],
        ],
        0,
        SMALLEST,
        &[
            &[&[(0, 0), (97, 0), (100, 0), (100, 50), (100, 100), (60, 100), (60, 98), (0, 98)], &[(5, 5), (5, 95), (95, 95), (95, 5)]],
            &[&[(100, 0), (147, 0), (147, 50), (100, 50)]],
            &[&[(0, 98), (60, 98), (60, 100), (0, 100)], &[(0, 157), (60, 157), (60, 158), (0, 158)]],
        ],
        &[
            problem("Overlap", &[0, 2], 240, (0, 98), &[2]),
            problem("Overlap", &[0, 1], 300, (97, 0), &[0]),
        ],
    );
}

/// It lies under two others, and keeps its place in the list.
#[test]
fn an_area_that_loses_everything() {
    fits(
        &[
            &[&[(0, 0), (20, 0), (20, 20), (0, 20)]],
            &[&[(20, 0), (40, 0), (40, 20), (20, 20)]],
            &[&[(10, 5), (30, 5), (30, 15), (10, 15)]],
            &[&[(50, 0), (55, 0), (55, 5), (50, 5)]],
        ],
        0,
        FIRST,
        &[
            &[&[(0, 0), (20, 0), (20, 5), (20, 15), (20, 20), (0, 20)]],
            &[&[(20, 0), (40, 0), (40, 20), (20, 20), (20, 15), (20, 5)]],
            &[],
            &[&[(50, 0), (55, 0), (55, 5), (50, 5)]],
        ],
        &[
            problem("Overlap", &[0, 2], 200, (10, 5), &[0]),
            problem("Overlap", &[1, 2], 200, (20, 5), &[1]),
        ],
    );
}

/// 10 wide, and max_gap is 10.
#[test]
fn a_gap_as_wide_as_allowed() {
    fits(
        &[
            &[&[(0, 0), (100, 0), (100, 20), (0, 20)]],
            &[&[(0, 30), (100, 30), (100, 50), (0, 50)]],
            &[&[(-10, 0), (0, 0), (0, 50), (-10, 50)]],
            &[&[(100, 0), (110, 0), (110, 50), (100, 50)]],
        ],
        10,
        FIRST,
        &[
            &[&[(0, 0), (100, 0), (100, 20), (100, 30), (0, 30), (0, 20)]],
            &[&[(0, 30), (100, 30), (100, 50), (0, 50)]],
            &[&[(-10, 0), (0, 0), (0, 20), (0, 30), (0, 50), (-10, 50)]],
            &[&[(100, 0), (110, 0), (110, 50), (100, 50), (100, 30), (100, 20)]],
        ],
        &[
            problem("Gap", &[0, 1, 2, 3], 2000, (0, 20), &[0]),
        ],
    );
}

/// 11 wide, and max_gap is 10.
#[test]
fn a_gap_one_unit_too_wide() {
    fits(
        &[
            &[&[(0, 0), (100, 0), (100, 20), (0, 20)]],
            &[&[(0, 31), (100, 31), (100, 51), (0, 51)]],
            &[&[(-10, 0), (0, 0), (0, 51), (-10, 51)]],
            &[&[(100, 0), (110, 0), (110, 51), (100, 51)]],
        ],
        10,
        FIRST,
        &[
            &[&[(0, 0), (100, 0), (100, 20), (0, 20)]],
            &[&[(0, 31), (100, 31), (100, 51), (0, 51)]],
            &[&[(-10, 0), (0, 0), (0, 20), (0, 31), (0, 51), (-10, 51)]],
            &[&[(100, 0), (110, 0), (110, 51), (100, 51), (100, 31), (100, 20)]],
        ],
        &[
        ],
    );
}

/// The ground outside runs into it.
#[test]
fn a_slot_that_is_open_at_one_end_is_no_gap() {
    fits(
        &[
            &[&[(0, 0), (50, 0), (50, 20), (4, 20), (4, 22), (50, 22), (50, 40), (0, 40)]],
        ],
        5,
        FIRST,
        &[
            &[&[(0, 0), (50, 0), (50, 20), (4, 20), (4, 22), (50, 22), (50, 40), (0, 40)]],
        ],
        &[
        ],
    );
}

/// A triangle between three areas, all to the one on its longest side.
#[test]
fn a_gap_goes_to_the_side_that_it_stays_closest_to() {
    fits(
        &[
            &[&[(0, 0), (12, 9), (0, 40)]],
            &[&[(12, 9), (30, 4), (30, 40), (0, 40)]],
            &[&[(0, 0), (30, 0), (30, 4)]],
        ],
        10,
        FIRST,
        &[
            &[&[(0, 0), (12, 9), (0, 40)]],
            &[&[(0, 40), (12, 9), (30, 4), (30, 40)]],
            &[&[(0, 0), (30, 0), (30, 4), (12, 9)]],
        ],
        &[
            problem("Gap", &[0, 1, 2], 222, (0, 0), &[2]),
        ],
    );
}

/// Both borders have corners of their own, and both rooms get a part.
#[test]
fn a_crooked_gap_between_two_rooms() {
    fits(
        &[
            &[&[(0, 0), (100, 0), (100, 40), (70, 37), (30, 42), (0, 40)]],
            &[&[(0, 80), (0, 40), (25, 44), (60, 40), (100, 43), (100, 80)]],
            &[&[(100, 0), (120, 0), (120, 80), (100, 80)]],
        ],
        10,
        FIRST,
        &[
            &[&[(0, 0), (100, 0), (100, 40), (100, 43), (70, 37), (60, 40), (30, 42), (25, 44), (0, 40)]],
            &[&[(0, 40), (25, 44), (30, 42), (60, 40), (70, 37), (100, 43), (100, 80), (0, 80)]],
            &[&[(100, 0), (120, 0), (120, 80), (100, 80), (100, 43), (100, 40)]],
        ],
        &[
            problem("Gap", &[0, 1, 2], 430, (0, 40), &[0, 1]),
        ],
    );
}

/// Each plot gets the part in front of it.
#[test]
fn a_long_thin_gap_along_many_plots() {
    fits(
        &[
            &[&[(0, 7), (100, 8), (100, 60), (0, 60)]],
            &[&[(100, 8), (200, 7), (200, 60), (100, 60)]],
            &[&[(200, 7), (300, 8), (300, 60), (200, 60)]],
            &[&[(300, 8), (400, 7), (400, 60), (300, 60)]],
            &[&[(400, 7), (500, 8), (500, 60), (400, 60)]],
            &[&[(500, 8), (600, 7), (600, 60), (500, 60)]],
            &[&[(600, 7), (700, 8), (700, 60), (600, 60)]],
            &[&[(700, 8), (800, 7), (800, 60), (700, 60)]],
            &[&[(0, -40), (90, -40), (90, 0), (0, 2)]],
            &[&[(90, -40), (180, -40), (180, 1), (90, 0)]],
            &[&[(180, -40), (270, -40), (270, 2), (180, 1)]],
            &[&[(270, -40), (360, -40), (360, 0), (270, 2)]],
            &[&[(360, -40), (450, -40), (450, 1), (360, 0)]],
            &[&[(450, -40), (540, -40), (540, 2), (450, 1)]],
            &[&[(540, -40), (630, -40), (630, 0), (540, 2)]],
            &[&[(630, -40), (720, -40), (720, 1), (630, 0)]],
            &[&[(-20, -40), (0, -40), (0, 60), (-20, 60)]],
            &[&[(720, -40), (820, -40), (820, 60), (800, 60), (800, 8), (720, 1)]],
        ],
        12,
        FIRST,
        &[
            &[&[(0, 7), (90, 0), (100, 8), (100, 60), (0, 60)]],
            &[&[(100, 8), (180, 1), (200, 7), (200, 60), (100, 60)]],
            &[&[(200, 7), (270, 2), (300, 8), (300, 60), (200, 60)]],
            &[&[(300, 8), (360, 0), (400, 7), (400, 60), (300, 60)]],
            &[&[(400, 7), (450, 1), (500, 8), (500, 60), (400, 60)]],
            &[&[(500, 8), (540, 2), (600, 7), (600, 60), (500, 60)]],
            &[&[(600, 7), (630, 0), (700, 8), (700, 60), (600, 60)]],
            &[&[(700, 8), (720, 1), (790, 7), (800, 7), (800, 8), (800, 60), (700, 60)]],
            &[&[(0, -40), (90, -40), (90, 0), (0, 7), (0, 2)]],
            &[&[(90, -40), (180, -40), (180, 1), (100, 8), (90, 0)]],
            &[&[(180, -40), (270, -40), (270, 2), (200, 7), (180, 1)]],
            &[&[(270, -40), (360, -40), (360, 0), (300, 8), (270, 2)]],
            &[&[(360, -40), (450, -40), (450, 1), (400, 7), (360, 0)]],
            &[&[(450, -40), (540, -40), (540, 2), (500, 8), (450, 1)]],
            &[&[(540, -40), (630, -40), (630, 0), (600, 7), (540, 2)]],
            &[&[(630, -40), (720, -40), (720, 1), (700, 8), (630, 0)]],
            &[&[(-20, -40), (0, -40), (0, 2), (0, 7), (0, 60), (-20, 60)]],
            &[&[(720, -40), (820, -40), (820, 60), (800, 60), (800, 8), (800, 7), (790, 7), (720, 1)]],
        ],
        &[
            problem("Gap", &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17], 9940, (0, 2), &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]),
            problem("Overlap", &[7, 17], 10, (790, 7), &[7]),
        ],
    );
}

/// The gap runs around a room that touches neither hall.
#[test]
fn a_gap_with_an_island_in_it() {
    fits(
        &[
            &[&[(0, 0), (30, 0), (30, 10), (20, 10), (20, 30), (30, 30), (30, 40), (0, 40)]],
            &[&[(23, 13), (37, 12), (36, 27), (24, 28)]],
            &[&[(30, 0), (60, 0), (60, 40), (30, 40), (30, 30), (40, 30), (40, 10), (30, 10)]],
        ],
        6,
        FIRST,
        &[
            &[&[(0, 0), (30, 0), (30, 10), (23, 13), (24, 28), (30, 30), (30, 40), (0, 40)]],
            &[&[(23, 13), (30, 10), (37, 12), (36, 27), (30, 30), (24, 28)]],
            &[&[(30, 0), (60, 0), (60, 40), (30, 40), (30, 30), (36, 27), (37, 12), (30, 10)]],
        ],
        &[
            problem("Gap", &[0, 1, 2], 410, (20, 10), &[0, 1, 2]),
        ],
    );
}

/// It runs around a room that shares one corner with the hall.
#[test]
fn a_gap_whose_border_touches_itself() {
    fits(
        &[
            &[&[(0, 0), (60, 0), (60, 40), (0, 40)], &[(20, 30), (40, 30), (40, 10), (20, 10)]],
            &[&[(20, 10), (37, 13), (36, 27), (23, 27)]],
        ],
        6,
        FIRST,
        &[
            &[&[(0, 0), (60, 0), (60, 40), (0, 40)], &[(20, 10), (23, 27), (36, 27), (37, 13)]],
            &[&[(20, 10), (37, 13), (36, 27), (23, 27)]],
        ],
        &[
            problem("Gap", &[0, 1], 338, (20, 10), &[0]),
        ],
    );
}

/// A hole between two halls, with a pillar that touches both of its long ends.
#[test]
fn a_gap_that_touches_itself_in_two_places() {
    fits(
        &[
            &[&[(0, 0), (30, 0), (30, 10), (20, 11), (20, 29), (30, 30), (30, 40), (0, 40)]],
            &[&[(30, 0), (60, 0), (60, 40), (30, 40), (30, 30), (40, 28), (40, 10), (30, 10)]],
            &[&[(30, 10), (34, 20), (26, 20)]],
        ],
        14,
        FIRST,
        &[
            &[&[(0, 0), (30, 0), (30, 10), (20, 11), (26, 20), (30, 30), (30, 40), (0, 40)]],
            &[&[(30, 0), (60, 0), (60, 40), (30, 40), (30, 30), (34, 20), (40, 10), (30, 10)]],
            &[&[(20, 11), (30, 10), (40, 10), (34, 20), (30, 30), (26, 20)]],
        ],
        &[
            problem("Gap", &[0, 1, 2], 680, (20, 11), &[0, 1, 2]),
        ],
    );
}

/// Nobody else has it, so its own area gets it.
#[test]
fn a_narrow_hole_in_one_area_is_filled() {
    fits(
        &[
            &[&[(0, 0), (50, 0), (50, 50), (0, 50)], &[(10, 10), (13, 10), (13, 40), (10, 40)], &[(30, 10), (42, 10), (42, 22), (30, 22)]],
        ],
        5,
        FIRST,
        &[
            &[&[(0, 0), (50, 0), (50, 50), (0, 50)], &[(30, 10), (30, 22), (42, 22), (42, 10)]],
        ],
        &[
            problem("Gap", &[0], 180, (10, 10), &[0]),
        ],
    );
}

/// Most of it is narrow, but a circle of more than max_gap fits at its end.
#[test]
fn a_gap_that_is_wide_in_one_spot_stays() {
    fits(
        &[
            &[&[(0, 0), (100, 0), (100, 40), (0, 40)], &[(10, 10), (70, 10), (70, 5), (90, 5), (90, 25), (70, 25), (70, 13), (10, 13)]],
        ],
        10,
        FIRST,
        &[
            &[&[(0, 0), (100, 0), (100, 40), (0, 40)], &[(10, 10), (10, 13), (70, 13), (70, 25), (90, 25), (90, 5), (70, 5), (70, 10)]],
        ],
        &[
        ],
    );
}

/// Two problems with the same lowest corner, the smaller one first.
#[test]
fn two_gaps_that_touch_in_a_corner() {
    fits(
        &[
            &[&[(0, 0), (60, 0), (60, 40), (0, 40)], &[(30, 20), (50, 25), (50, 31)], &[(30, 20), (50, 13), (50, 17)]],
        ],
        6,
        FIRST,
        &[
            &[&[(0, 0), (60, 0), (60, 40), (0, 40)]],
        ],
        &[
            problem("Gap", &[0], 80, (30, 20), &[0]),
            problem("Gap", &[0], 120, (30, 20), &[0]),
        ],
    );
}

/// Both are listed, and the lowest corner decides which comes first.
#[test]
fn an_overlap_beside_a_gap() {
    fits(
        &[
            &[&[(0, 0), (30, 0), (30, 30), (0, 30)]],
            &[&[(33, 0), (60, 0), (60, 30), (33, 30)]],
            &[&[(0, 28), (60, 28), (60, 48), (0, 48)]],
            &[&[(0, -20), (60, -20), (60, 0), (0, 0)]],
        ],
        5,
        LARGEST,
        &[
            &[&[(0, 0), (30, 0), (33, 0), (33, 28), (30, 28), (0, 28)]],
            &[&[(33, 0), (60, 0), (60, 28), (33, 28)]],
            &[&[(0, 28), (30, 28), (33, 28), (60, 28), (60, 30), (60, 48), (0, 48), (0, 30)]],
            &[&[(0, -20), (60, -20), (60, 0), (33, 0), (30, 0), (0, 0)]],
        ],
        &[
            problem("Overlap", &[0, 2], 120, (0, 28), &[2]),
            problem("Gap", &[0, 1, 2, 3], 168, (30, 0), &[0]),
            problem("Overlap", &[1, 2], 108, (33, 28), &[2]),
        ],
    );
}

/// Area 1 lies along the gap only where area 0 lies over it, so it is named and gets nothing.
#[test]
fn an_area_beside_a_gap_that_lost_its_side_to_another_one() {
    fits(
        &[
            &[&[(0, 0), (30, 0), (30, 30), (0, 30)]],
            &[&[(10, 0), (30, 0), (30, 30), (10, 30)]],
            &[&[(33, 0), (63, 0), (63, 30), (33, 30)]],
            &[&[(0, 30), (63, 30), (63, 40), (0, 40)]],
            &[&[(0, -10), (63, -10), (63, 0), (0, 0)]],
        ],
        5,
        FIRST,
        &[
            &[&[(0, 0), (10, 0), (30, 0), (33, 0), (33, 30), (30, 30), (10, 30), (0, 30)]],
            &[],
            &[&[(33, 0), (63, 0), (63, 30), (33, 30)]],
            &[&[(0, 30), (10, 30), (30, 30), (33, 30), (63, 30), (63, 40), (0, 40)]],
            &[&[(0, -10), (63, -10), (63, 0), (33, 0), (30, 0), (10, 0), (0, 0)]],
        ],
        &[
            problem("Overlap", &[0, 1], 1200, (10, 0), &[0]),
            problem("Gap", &[0, 1, 2, 3, 4], 180, (30, 0), &[0]),
        ],
    );
}

/// As wide as allowed, and too long to look at in small steps.
#[test]
fn a_gap_of_10_by_10000() {
    fits(
        &[
            &[&[(0, 0), (10000, 0), (10000, 20), (0, 20)]],
            &[&[(0, 30), (10000, 30), (10000, 50), (0, 50)]],
            &[&[(-10, 0), (0, 0), (0, 50), (-10, 50)]],
            &[&[(10000, 0), (10010, 0), (10010, 50), (10000, 50)]],
        ],
        10,
        FIRST,
        &[
            &[&[(0, 0), (10000, 0), (10000, 20), (10000, 30), (0, 30), (0, 20)]],
            &[&[(0, 30), (10000, 30), (10000, 50), (0, 50)]],
            &[&[(-10, 0), (0, 0), (0, 20), (0, 30), (0, 50), (-10, 50)]],
            &[&[(10000, 0), (10010, 0), (10010, 50), (10000, 50), (10000, 30), (10000, 20)]],
        ],
        &[
            problem("Gap", &[0, 1, 2, 3], 200000, (0, 20), &[0]),
        ],
    );
}

/// The side is pulled to the corner, though the two areas fitted before.
#[test]
fn a_corner_within_a_pixel_of_a_neighbour_s_side() {
    fits(
        &[
            &[&[(0, 0), (10, -9), (10, 1)]],
            &[&[(5, 1), (9, 9), (0, 9)]],
        ],
        0,
        FIRST,
        &[
            &[&[(0, 0), (10, -9), (10, 1), (5, 1)]],
            &[&[(0, 9), (5, 1), (9, 9)]],
        ],
        &[
        ],
    );
}

/// Both are 120, start in one corner and lie between the same areas, and the overlap comes first.
#[test]
fn an_overlap_and_a_gap_that_are_equal_in_all_else() {
    fits(
        &[
            &[&[(0, 0), (20, -4), (20, 16)]],
            &[&[(-20, -30), (40, -30), (40, 30), (-20, 30)], &[(0, 0), (20, -10), (20, 10)]],
        ],
        9,
        FIRST,
        &[
            &[&[(0, 0), (20, -4), (20, 10), (20, 16)]],
            &[&[(-20, -30), (40, -30), (40, 30), (-20, 30)], &[(0, 0), (20, 16), (20, 10), (20, -4)]],
        ],
        &[
            problem("Overlap", &[0, 1], 120, (0, 0), &[0]),
            problem("Gap", &[0, 1], 120, (0, 0), &[1]),
        ],
    );
}

/// Both are 120, start in one corner and lie between the same areas.
#[test]
fn two_gaps_that_are_equal_in_all_but_who_gets_them() {
    fits(
        &[
            &[&[(0, 0), (20, -4), (20, 4)]],
            &[&[(-20, -30), (40, -30), (40, 30), (-20, 30)], &[(0, 0), (20, -10), (20, 4), (10, 8)]],
        ],
        9,
        FIRST,
        &[
            &[&[(0, 0), (20, -4), (20, 4), (10, 8)]],
            &[&[(-20, -30), (40, -30), (40, 30), (-20, 30)], &[(0, 0), (10, 8), (20, 4), (20, -4)]],
        ],
        &[
            problem("Gap", &[0, 1], 120, (0, 0), &[0]),
            problem("Gap", &[0, 1], 120, (0, 0), &[1]),
        ],
    );
}

/// Of six sides the two longest get a part.
#[test]
fn a_gap_with_six_corners_on_one_circle() {
    fits(
        &[
            &[&[(-25, 0), (-15, -20), (-40, -40), (-60, 0)]],
            &[&[(-15, -20), (15, -20), (40, -40), (-40, -40)]],
            &[&[(15, -20), (25, 0), (60, 0), (40, -40)]],
            &[&[(25, 0), (15, 20), (40, 40), (60, 0)]],
            &[&[(15, 20), (-15, 20), (-40, 40), (40, 40)]],
            &[&[(-15, 20), (-25, 0), (-60, 0), (-40, 40)]],
        ],
        60,
        FIRST,
        &[
            &[&[(-60, 0), (-40, -40), (-15, -20), (-25, 0)]],
            &[&[(-40, -40), (40, -40), (15, -20), (25, 0), (-25, 0), (-15, -20)]],
            &[&[(15, -20), (40, -40), (60, 0), (25, 0)]],
            &[&[(15, 20), (25, 0), (60, 0), (40, 40)]],
            &[&[(-40, 40), (-15, 20), (-25, 0), (25, 0), (15, 20), (40, 40)]],
            &[&[(-60, 0), (-25, 0), (-15, 20), (-40, 40)]],
        ],
        &[
            problem("Gap", &[0, 1, 2, 3, 4, 5], 3200, (-25, 0), &[1, 4]),
        ],
    );
}

/// Two areas as large as the grid that cross, and one in each corner.
#[test]
fn as_far_out_as_it_goes() {
    fits(
        &[
            &[&[(-500000000, -500000000), (500000000, 499999999), (500000000, 500000000), (-500000000, 500000000)]],
            &[&[(-500000000, 500000000), (500000000, -500000000), (500000000, 500000000)]],
            &[&[(-500000000, -500000000), (-499999999, -500000000), (-500000000, -499999999)]],
            &[&[(500000000, -500000000), (500000000, -499999998), (499999998, -500000000)]],
        ],
        0,
        SMALLEST,
        &[
            &[&[(-500000000, -499999999), (-499999999, -500000000), (0, 0), (-500000000, 500000000)]],
            &[&[(-500000000, 500000000), (0, 0), (499999999, -499999999), (500000000, -499999998), (500000000, 499999999), (500000000, 500000000)]],
            &[&[(-500000000, -500000000), (-499999999, -500000000), (-500000000, -499999999)]],
            &[&[(499999998, -500000000), (500000000, -500000000), (500000000, -499999998), (499999999, -499999999)]],
        ],
        &[
            problem("Overlap", &[0, 2], 1, (-500000000, -500000000), &[2]),
            problem("Overlap", &[0, 1], 500000000500000000, (-500000000, 500000000), &[1]),
            problem("Overlap", &[1, 3], 2, (499999999, -499999999), &[3]),
        ],
    );
}

/// Twice the surface is 2 * 10^18, and the smaller ones are cut out of it.
#[test]
fn the_whole_grid_three_times_over() {
    fits(
        &[
            &[&[(-500000000, -500000000), (500000000, -500000000), (500000000, 500000000), (-500000000, 500000000)]],
            &[&[(-500000000, -500000000), (500000000, -500000000), (500000000, 500000000), (-500000000, 500000000)]],
            &[&[(-500000000, -500000000), (500000000, -500000000), (500000000, 0), (-500000000, 0)]],
        ],
        1000000000,
        SMALLEST,
        &[
            &[&[(-500000000, 0), (500000000, 0), (500000000, 500000000), (-500000000, 500000000)]],
            &[],
            &[&[(-500000000, -500000000), (500000000, -500000000), (500000000, 0), (-500000000, 0)]],
        ],
        &[
            problem("Overlap", &[0, 1, 2], 1000000000000000000, (-500000000, -500000000), &[2]),
            problem("Overlap", &[0, 1], 1000000000000000000, (-500000000, 0), &[0]),
        ],
    );
}

/// Two edges as long as the grid cross within a hair of a half.
#[test]
fn crossings_that_floats_round_wrong_1() {
    fits(
        &[
            &[&[(-499999942, -338811409), (499999049, -260781040), (499999049, 500000000), (-499999942, 500000000)]],
            &[&[(-247231039, -499999968), (361546896, 499999386), (500000000, 499999386), (500000000, -499999968)]],
        ],
        0,
        FIRST,
        &[
            &[&[(-499999942, -338811409), (-131602882, -310065221), (499999049, -260781040), (499999049, 499999386), (499999049, 500000000), (-499999942, 500000000)]],
            &[&[(-247231039, -499999968), (500000000, -499999968), (500000000, 499999386), (499999049, 499999386), (499999049, -260781040), (-131602882, -310065221)]],
        ],
        &[
            problem("Overlap", &[0, 1], 592665575036851477, (-131602882, -310065221), &[0]),
        ],
    );
}

/// Two edges as long as the grid cross within a hair of a half.
#[test]
fn crossings_that_floats_round_wrong_2() {
    fits(
        &[
            &[&[(-499999336, -253564032), (499999011, 302730449), (499999011, 500000000), (-499999336, 500000000)]],
            &[&[(237940711, -499999345), (446587287, 499999001), (500000000, 499999001), (500000000, -499999345)]],
        ],
        0,
        FIRST,
        &[
            &[&[(-499999336, -253564032), (393009626, 243212746), (499999011, 302730449), (499999011, 499999001), (499999011, 500000000), (-499999336, 500000000)]],
            &[&[(237940711, -499999345), (500000000, -499999345), (500000000, 499999001), (499999011, 499999001), (499999011, 302730449), (393009626, 243212746)]],
        ],
        &[
            problem("Overlap", &[0, 1], 34821037637374140, (393009626, 243212746), &[0]),
        ],
    );
}

/// Two edges as long as the grid cross within a hair of a half.
#[test]
fn crossings_that_floats_round_wrong_3() {
    fits(
        &[
            &[&[(-499999059, -247903711), (499999926, 373648033), (499999926, 500000000), (-499999059, 500000000)]],
            &[&[(-474465133, -499999266), (32597646, 499999654), (500000000, 499999654), (500000000, -499999266)]],
        ],
        0,
        FIRST,
        &[
            &[&[(-499999059, -247903711), (-276058031, -108712634), (499999926, 373648033), (499999926, 499999654), (499999926, 500000000), (-499999059, 500000000)]],
            &[&[(-474465133, -499999266), (500000000, -499999266), (500000000, 499999654), (499999926, 499999654), (499999926, 373648033), (-276058031, -108712634)]],
        ],
        &[
            problem("Overlap", &[0, 1], 382569692132114937, (-276058031, -108712634), &[0]),
        ],
    );
}

/// Two edges as long as the grid cross within a hair of a half.
#[test]
fn crossings_that_floats_round_wrong_4() {
    fits(
        &[
            &[&[(-499999846, -268179495), (499999374, -498054173), (499999374, 500000000), (-499999846, 500000000)]],
            &[&[(459940050, -499999945), (51049676, 499999485), (500000000, 499999485), (500000000, -499999945)]],
        ],
        0,
        FIRST,
        &[
            &[&[(-499999846, -268179495), (454905945, -487688328), (499999374, -498054173), (499999374, 499999485), (499999374, 500000000), (-499999846, 500000000)]],
            &[&[(454905945, -487688328), (459940050, -499999945), (500000000, -499999945), (500000000, 499999485), (499999374, 499999485), (499999374, -498054173)]],
        ],
        &[
            problem("Overlap", &[0, 1], 488427807129843756, (51049676, 499999485), &[0]),
        ],
    );
}

/// Every corner of every plot is off by up to 20 units.
#[test]
fn a_2000_plots_measured_one_by_one() {
    let map = plots(2000, 2500, 20);
    fits_large(&map, 100, FIRST, [27936, 2033, 5555], 14949039512783577837, 17127642991541400083);
}

/// The same plots with another rule, and a max_gap of 0.
#[test]
fn a_2000_plots_and_the_largest_one() {
    let map = plots(2000, 2500, 20);
    fits_large(&map, 0, LARGEST, [21428, 2039, 4382], 8431609467191687594, 581203828974316118);
}

/// Errors as large as half a plot, so everything crosses.
#[test]
fn a_400_plots_on_a_grid_of_single_units() {
    let map = plots(400, 12, 6);
    fits_large(&map, 30, SMALLEST, [5475, 481, 989], 2447430498392171538, 17474887210077321168);
}

/// A ring that runs back and forth along one side.
#[test]
fn a_hundred_thousand_copies_of_one_edge() {
    let map = copies_of_one_edge(100001);
    fits_large(&map, 5, FIRST, [8, 2, 0], 0, 8376007274927068524);
}

/// All the same square, and one problem that names them all.
#[test]
fn five_thousand_areas_in_one_place() {
    let map = many_in_one_place(5000);
    fits_large(&map, 5, SMALLEST, [4, 1, 1], 15209948366222648722, 12000278555721092705);
}

/// 2,000 teeth and 4,000 crossings with one long edge each.
#[test]
fn a_long_comb_with_a_bar_across() {
    let map = comb(2000, 400);
    fits_large(&map, 20, FIRST, [20006, 2002, 3999], 8983457584570419358, 14813752821786535841);
}

/// About 40,000 crossings close together.
#[test]
fn a_200_needles_through_one_place() {
    let map = needles(200);
    fits_large(&map, 0, SMALLEST, [11304, 1925, 3050], 659993399865421712, 13929894944173984837);
}

/// Lists that don't rise or end in the wrong place, short rings, and areas without rings.
#[test]
fn rings_that_don_t_fit() {
    refused(&[(0, 0), (10, 0), (10, 10)], &[], &[], 5, "InvalidRings");
    refused(&[(0, 0), (10, 0), (10, 10)], &[3], &[], 5, "InvalidRings");
    refused(&[(0, 0), (10, 0), (10, 10)], &[], &[1], 5, "InvalidRings");
    refused(&[], &[], &[0], 5, "InvalidRings");
    refused(&[], &[0], &[1], 5, "InvalidRings");
    refused(&[(0, 0), (10, 0), (10, 10)], &[2], &[1], 5, "InvalidRings");
    refused(&[(0, 0), (10, 0), (10, 10)], &[4], &[1], 5, "InvalidRings");
    refused(&[(0, 0), (10, 0)], &[2], &[1], 5, "InvalidRings");
    refused(&[(0, 0), (10, 0), (10, 10), (0, 0), (10, 0), (10, 10)], &[3], &[1], 5, "InvalidRings");
    refused(&[(0, 0), (10, 0), (10, 10), (0, 0), (10, 0), (10, 10)], &[6, 3], &[2], 5, "InvalidRings");
    refused(&[(0, 0), (10, 0), (10, 10), (0, 0), (10, 0), (10, 10)], &[3, 3, 6], &[3], 5, "InvalidRings");
    refused(&[(0, 0), (10, 0), (10, 10), (0, 0), (10, 0), (10, 10)], &[0, 3, 6], &[3], 5, "InvalidRings");
    refused(&[(0, 0), (10, 0), (10, 10), (0, 0), (10, 0), (10, 10)], &[4, 6], &[2], 5, "InvalidRings");
    refused(&[(0, 0), (10, 0), (10, 10), (0, 0), (10, 0), (10, 10)], &[usize::MAX, 6], &[2], 5, "InvalidRings");
    refused(&[(0, 0), (10, 0), (10, 10), (0, 0), (10, 0), (10, 10)], &[3, 6], &[1], 5, "InvalidRings");
    refused(&[(0, 0), (10, 0), (10, 10), (0, 0), (10, 0), (10, 10)], &[3, 6], &[3], 5, "InvalidRings");
    refused(&[(0, 0), (10, 0), (10, 10), (0, 0), (10, 0), (10, 10)], &[3, 6], &[0, 2], 5, "InvalidRings");
    refused(&[(0, 0), (10, 0), (10, 10), (0, 0), (10, 0), (10, 10)], &[3, 6], &[1, 1, 2], 5, "InvalidRings");
    refused(&[(0, 0), (10, 0), (10, 10), (0, 0), (10, 0), (10, 10)], &[3, 6], &[2, 1], 5, "InvalidRings");
    refused(&[(0, 0), (10, 0), (10, 10), (0, 0), (10, 0), (10, 10)], &[3, 6], &[2, 2], 5, "InvalidRings");
    refused(&[(0, 0), (10, 0), (10, 10), (0, 0), (10, 0), (10, 10)], &[3, 6], &[usize::MAX, 2], 5, "InvalidRings");
}

/// One coordinate beyond 500,000,000 is enough.
#[test]
fn corners_off_the_grid() {
    refused(&[(500000001, 0), (0, 5), (0, 0)], &[3], &[1], 5, "CoordinateOutOfRange");
    refused(&[(0, 0), (-500000001, 0), (0, 5)], &[3], &[1], 5, "CoordinateOutOfRange");
    refused(&[(0, 0), (5, 0), (0, 500000001)], &[3], &[1], 5, "CoordinateOutOfRange");
    refused(&[(0, 0), (10, 0), (10, 10), (0, 0), (5, 0), (0, -500000001)], &[3, 6], &[1, 2], 5, "CoordinateOutOfRange");
    refused(&[(2147483647, 2147483647), (-2147483648, -2147483648), (0, 5)], &[3], &[1], 5, "CoordinateOutOfRange");
}

/// Below 0 and above 1,000,000,000, also when there are no areas.
#[test]
fn gaps_that_can_t_be_asked_for() {
    refused(&[(0, 0), (10, 0), (10, 10)], &[3], &[1], -1, "InvalidOption");
    refused(&[(0, 0), (10, 0), (10, 10)], &[3], &[1], 1000000001, "InvalidOption");
    refused(&[(0, 0), (10, 0), (10, 10)], &[3], &[1], 9223372036854775807, "InvalidOption");
    refused(&[(0, 0), (10, 0), (10, 10)], &[3], &[1], i64::MIN, "InvalidOption");
    refused(&[], &[], &[], -1, "InvalidOption");
}

/// Each of these has two or three things wrong.
#[test]
fn the_first_error_in_the_table_is_the_answer() {
    refused(&[(500000001, 0), (0, 5)], &[2], &[1], -1, "InvalidRings");
    refused(&[(500000001, 0), (0, 5), (0, 0)], &[3], &[2], 5, "InvalidRings");
    refused(&[(0, 0), (10, 0), (10, 10)], &[3], &[1, 1], -1, "InvalidRings");
    refused(&[(500000001, 0), (0, 5), (0, 0)], &[3], &[1], -1, "CoordinateOutOfRange");
}

/// Nothing goes in, and nothing comes out.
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
