// Written by compare/cover/tasks.py. Change that file, not this one.
#![allow(dead_code)]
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

/// Goes wrong with the fault `stale-meeting`.
#[test]
fn hunt_stale_meeting_1() {
    fits(
        &[
            &[&[(12, 5), (18, 9), (0, 0)]],
            &[&[(18, 4), (0, 8), (0, 0)]],
            &[&[(15, 6), (0, 3), (2, 1)]],
        ],
        1,
        SMALLEST,
        &[
            &[&[(7, 3), (12, 5), (13, 5), (13, 6), (11, 6), (10, 5)]],
            &[&[(0, 0), (2, 1), (0, 3)], &[(0, 3), (10, 5), (11, 6), (0, 8)], &[(2, 1), (18, 4), (13, 5), (12, 5), (7, 3)]],
            &[&[(0, 3), (2, 1), (7, 3), (10, 5)], &[(13, 5), (15, 6), (13, 6)]],
        ],
        &[
            problem("Overlap", &[1, 2], 28, (0, 3), &[2]),
            problem("Overlap", &[0, 1, 2], 4, (7, 3), &[0]),
            problem("Overlap", &[0, 1], 2, (10, 5), &[0]),
            problem("Overlap", &[0, 2], 1, (12, 5), &[0]),
        ],
    );
}

/// Goes wrong with the fault `stale-meeting`.
#[test]
fn hunt_stale_meeting_2() {
    fits(
        &[
            &[&[(0, 3), (8, 3), (6, 8)]],
            &[&[(0, 0), (13, 5), (7, 5)]],
            &[&[(5, 4), (15, 1), (1, 9)]],
        ],
        3,
        SMALLEST,
        &[
            &[&[(0, 3), (4, 3), (5, 4), (7, 5), (7, 6), (6, 8), (5, 7), (3, 6)]],
            &[&[(0, 0), (8, 3), (10, 4), (13, 5), (8, 5), (7, 5), (5, 4), (4, 3)]],
            &[&[(1, 9), (3, 6), (5, 7)], &[(8, 3), (15, 1), (10, 4)]],
        ],
        &[
            problem("Overlap", &[0, 2], 14, (3, 6), &[0]),
            problem("Overlap", &[0, 1], 4, (4, 3), &[1]),
            problem("Overlap", &[0, 1, 2], 5, (5, 4), &[1]),
            problem("Overlap", &[1, 2], 6, (7, 5), &[1]),
        ],
    );
}

/// Goes wrong with the fault `one-edge-erased`.
#[test]
fn hunt_one_edge_erased_1() {
    fits(
        &[
            &[&[(8, 184), (18, 192), (44, 184)]],
            &[&[(13, 140), (1, 163), (8, 184)]],
            &[&[(4, 102), (0, 130), (1, 163)]],
            &[&[(12, 49), (14, 41), (26, 33), (41, 38), (8, 0), (0, 130)]],
            &[&[(41, 38), (45, 54), (44, 0)]],
            &[&[(45, 54), (48, 93), (46, 124), (43, 136), (29, 141), (44, 184), (81, 54)]],
        ],
        140,
        FIRST,
        &[
            &[&[(8, 184), (44, 184), (18, 192)]],
            &[&[(1, 163), (13, 140), (29, 141), (8, 184)]],
            &[&[(0, 130), (4, 103), (46, 124), (29, 141), (13, 140), (1, 163)]],
            &[&[(0, 130), (8, 0), (41, 38), (26, 33), (45, 54), (12, 49), (48, 93), (4, 103)]],
            &[&[(26, 33), (41, 38), (44, 0), (45, 54)]],
            &[&[(4, 103), (48, 93), (12, 49), (45, 54), (81, 54), (44, 184), (8, 184), (29, 141), (46, 124)]],
        ],
        &[
            problem("Gap", &[0, 1, 2, 3, 4, 5], 10533, (1, 163), &[1, 2, 3, 4, 5]),
        ],
    );
}

/// Goes wrong with the fault `one-edge-erased`.
#[test]
fn hunt_one_edge_erased_2() {
    fits(
        &[
            &[&[(89, 106), (68, 137), (38, 155), (20, 148), (5, 192), (126, 132)]],
            &[&[(1, 148), (2, 174), (5, 192)]],
            &[&[(3, 107), (0, 116), (1, 148)]],
            &[&[(4, 81), (0, 84), (0, 116)]],
            &[&[(16, 44), (1, 52), (0, 84)]],
            &[&[(16, 44), (50, 53), (61, 58), (74, 73), (24, 0)]],
            &[&[(74, 73), (84, 92), (89, 106), (110, 39)]],
        ],
        140,
        FIRST,
        &[
            &[&[(1, 148), (20, 148), (3, 107), (74, 73), (84, 92), (89, 106), (126, 132), (5, 192)]],
            &[&[(1, 148), (5, 192), (2, 174)]],
            &[&[(0, 116), (3, 107), (20, 148), (1, 148)]],
            &[&[(0, 84), (4, 81), (74, 73), (3, 107), (0, 116)]],
            &[&[(0, 84), (1, 52), (16, 44), (50, 53), (61, 58), (4, 81)]],
            &[&[(4, 81), (61, 58), (50, 53), (16, 44), (24, 0), (74, 73)]],
            &[&[(74, 73), (110, 39), (89, 106), (84, 92)]],
        ],
        &[
            problem("Gap", &[0, 1, 2, 3, 4, 5, 6], 14898, (0, 84), &[0, 2, 3, 4, 5]),
        ],
    );
}

/// Goes wrong with the fault `meeting-too-early`.
#[test]
fn hunt_meeting_too_early_1() {
    fits(
        &[
            &[&[(8, 0), (1, 14), (12, 0)], &[(0, 0), (5, 12), (0, 5)]],
        ],
        5,
        LARGEST,
        &[
            &[&[(0, 0), (4, 9), (8, 0), (12, 0), (4, 10), (1, 14), (3, 10), (0, 5)]],
        ],
        &[
            problem("Gap", &[0], 1, (3, 10), &[0]),
        ],
    );
}

/// Goes wrong with the fault `meeting-too-early`.
#[test]
fn hunt_meeting_too_early_2() {
    fits(
        &[
            &[&[(0, 0), (6, 1), (0, 6)], &[(1, 1), (4, 5), (8, 7)]],
        ],
        1,
        SMALLEST,
        &[
            &[&[(0, 0), (6, 1), (3, 3), (8, 7), (4, 5), (3, 4), (0, 6)]],
        ],
        &[
        ],
    );
}

/// Goes wrong with the fault `three-is-none`.
#[test]
fn hunt_three_is_none_1() {
    fits(
        &[
            &[&[(1, 0), (1, 1), (0, 0), (3, 2), (0, 2)]],
        ],
        0,
        SMALLEST,
        &[
            &[&[(0, 0), (1, 0), (1, 1)], &[(0, 2), (1, 1), (3, 2)]],
        ],
        &[
        ],
    );
}

/// Goes wrong with the fault `three-is-none`.
#[test]
fn hunt_three_is_none_2() {
    fits(
        &[
            &[&[(1, 0), (2, 3), (0, 0)], &[(0, 0), (1, 4), (3, 0)]],
        ],
        5,
        LARGEST,
        &[
            &[&[(0, 0), (2, 2), (2, 3), (1, 4)], &[(1, 0), (3, 0), (2, 2)]],
        ],
        &[
        ],
    );
}

/// Goes wrong with the fault `passes-over`.
#[test]
fn hunt_passes_over_1() {
    fits(
        &[
            &[&[(2, 0), (2, 3), (0, 0)]],
            &[&[(1, 0), (3, 4), (0, 0)]],
        ],
        8,
        FIRST,
        &[
            &[&[(0, 0), (1, 0), (2, 0), (2, 2)]],
            &[],
        ],
        &[
            problem("Overlap", &[0, 1], 2, (0, 0), &[0]),
        ],
    );
}

/// Goes wrong with the fault `passes-over`.
#[test]
fn hunt_passes_over_2() {
    fits(
        &[
            &[&[(0, 0), (3, 1), (1, 2)]],
            &[&[(2, 0), (2, 1), (0, 0)]],
        ],
        1,
        SMALLEST,
        &[
            &[&[(0, 0), (2, 1), (1, 2)]],
            &[&[(0, 0), (2, 0), (2, 1)]],
        ],
        &[
        ],
    );
}

/// Goes wrong with the fault `endless-walls`.
#[test]
fn hunt_endless_walls_1() {
    fits(
        &[
            &[&[(0, 0), (1, 0), (0, 1)]],
            &[&[(0, 0), (2, 4), (8, 37)]],
            &[&[(1, 0), (8, 2), (2, 1)]],
            &[&[(7, 2), (10, 3), (8, 37)]],
        ],
        5,
        FIRST,
        &[
            &[&[(0, 0), (1, 0), (0, 1)]],
            &[&[(0, 1), (2, 4), (8, 37)]],
            &[&[(1, 0), (7, 2), (2, 1)]],
            &[&[(7, 2), (8, 2), (10, 3), (8, 37)]],
        ],
        &[
        ],
    );
}

/// Goes wrong with the fault `endless-walls`.
#[test]
fn hunt_endless_walls_2() {
    fits(
        &[
            &[&[(0, 0), (3, 1), (0, 1)]],
            &[&[(0, 0), (2, 2), (0, 3)]],
            &[&[(2, 0), (3, 0), (3, 3)]],
            &[&[(0, 3), (3, 3), (0, 4)]],
        ],
        1,
        LARGEST,
        &[
            &[&[(0, 0), (2, 1), (1, 1)]],
            &[&[(0, 0), (1, 1), (2, 2), (0, 3), (0, 1)]],
            &[&[(2, 0), (3, 0), (3, 1), (3, 3), (2, 1)]],
            &[&[(0, 3), (3, 3), (0, 4)]],
        ],
        &[
            problem("Overlap", &[0, 1], 1, (0, 0), &[1]),
        ],
    );
}

/// Goes wrong with the fault `surface-with-islands`.
#[test]
fn hunt_surface_with_islands_1() {
    fits(
        &[
            &[&[(0, 0), (5, 0), (5, 6), (0, 5)], &[(1, 2), (2, 1), (1, 1)]],
            &[&[(0, 4), (3, 5), (3, 14), (0, 14)]],
        ],
        3,
        LARGEST,
        &[
            &[&[(0, 0), (5, 0), (5, 6), (3, 6), (3, 5), (0, 4)]],
            &[&[(0, 4), (3, 5), (3, 6), (3, 14), (0, 14), (0, 5)]],
        ],
        &[
            problem("Overlap", &[0, 1], 6, (0, 4), &[1]),
            problem("Gap", &[0], 1, (1, 1), &[0]),
        ],
    );
}

/// Goes wrong with the fault `crossing-in-floats`.
#[test]
fn hunt_crossing_in_floats_1() {
    fits(
        &[
            &[&[(0, 0), (25, 2), (0, 2)]],
            &[&[(2, 3), (27, 1), (0, 0)]],
        ],
        3,
        LARGEST,
        &[
            &[&[(0, 0), (1, 2), (0, 2)]],
            &[&[(0, 0), (27, 1), (20, 2), (15, 2), (2, 3), (1, 2)]],
        ],
        &[
            problem("Overlap", &[0, 1], 38, (0, 0), &[1]),
        ],
    );
}

/// Goes wrong with the fault `surface-in-floats`.
#[test]
fn hunt_surface_in_floats_1() {
    fits(
        &[
            &[&[(108189817, 5812700), (117052409, 5850337), (108191987, 10973088)]],
            &[&[(0, 0), (132849662, 0), (132849662, 79938051), (0, 79938051)]],
            &[&[(115699322, 5812698), (248548984, 5812698), (248548984, 85750749), (115699322, 85750749)]],
        ],
        0,
        SMALLEST,
        &[
            &[&[(108189817, 5812700), (115699322, 5844591), (117052409, 5850337), (115699322, 6632639), (108191987, 10973088)]],
            &[&[(0, 0), (132849662, 0), (132849662, 5812698), (132849662, 79938051), (115699322, 79938051), (0, 79938051)], &[(108189817, 5812700), (108191987, 10973088), (115699322, 6632639), (117052409, 5850337), (115699322, 5844591)]],
            &[&[(115699322, 79938051), (132849662, 79938051), (132849662, 5812698), (248548984, 5812698), (248548984, 85750749), (115699322, 85750749)]],
        ],
        &[
            problem("Overlap", &[0, 1], 44668030616550, (108189817, 5812700), &[0]),
            problem("Overlap", &[1, 2], 2541483715635864, (115699322, 5812698), &[1]),
            problem("Overlap", &[0, 1, 2], 1066297504176, (115699322, 5844591), &[0]),
        ],
    );
}

/// Goes wrong with the fault `toward-zero`.
#[test]
fn hunt_toward_zero_1() {
    fits(
        &[
            &[&[(0, 0), (2, 2), (0, 4)]],
            &[&[(1, 1), (0, 0), (0, 7)]],
        ],
        2,
        SMALLEST,
        &[
            &[&[(1, 1), (2, 2), (1, 3)]],
            &[&[(0, 0), (1, 1), (1, 3), (0, 4)]],
        ],
        &[
            problem("Overlap", &[0, 1], 6, (0, 0), &[1]),
        ],
    );
}

/// Goes wrong with the fault `ring-starts-at-the-cut`.
#[test]
fn hunt_ring_starts_at_the_cut_1() {
    fits(
        &[
            &[&[(3, 0), (3, 3), (0, 0)], &[(0, 2), (3, 1), (0, 0)]],
            &[&[(0, 1), (3, 0), (0, 3)]],
        ],
        8,
        FIRST,
        &[
            &[&[(0, 0), (3, 0), (3, 1), (3, 3), (2, 2), (0, 2), (0, 1)], &[(1, 1), (2, 2), (2, 1)]],
            &[&[(0, 2), (2, 2), (0, 3)], &[(1, 1), (2, 1), (2, 2)]],
        ],
        &[
            problem("Gap", &[0, 1], 1, (0, 0), &[0]),
            problem("Overlap", &[0, 1], 3, (0, 1), &[0]),
            problem("Overlap", &[0, 1], 1, (2, 1), &[0]),
        ],
    );
}

/// Goes wrong with the fault `nearest-line-only`.
#[test]
fn hunt_nearest_line_only_1() {
    fits(
        &[
            &[&[(0, 0), (2, 2), (0, 0)]],
            &[&[(0, 0), (3, 2), (0, 1)]],
        ],
        0,
        SMALLEST,
        &[
            &[],
            &[&[(0, 0), (2, 2), (0, 1)]],
        ],
        &[
        ],
    );
}

/// Goes wrong with the fault `falling-is-flat`.
#[test]
fn hunt_falling_is_flat_1() {
    fits(
        &[
            &[&[(1, 0), (0, 1), (0, 2)]],
        ],
        0,
        SMALLEST,
        &[
            &[],
        ],
        &[
        ],
    );
}
