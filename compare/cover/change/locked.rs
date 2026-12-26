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

/// On a small map. `wanted` is the one right answer.
fn locked_fits(areas: Areas, locked: &[usize], max_gap: i64, overlaps: OverlapRule, wanted: Areas, moved: &[usize], listed: &[String]) {
    let map = Map::from(areas);
    let options = CoverOptions { max_gap, overlaps };
    let result = match cover_clean_locked(&map.points, &map.ring_ends, &map.area_ends, locked, options) {
        Ok(result) => result,
        Err(error) => panic!("{}", name(error)),
    };
    if locked.is_empty() {
        assert_eq!(result.cover, clean(&map, max_gap, overlaps));
    }
    let LockedCover { cover, moved: found } = result;
    let came = Map { points: cover.points, ring_ends: cover.ring_ends, area_ends: cover.area_ends };
    let wanted = Map::from(wanted);
    assert_eq!(came.area_ends, wanted.area_ends, "area_ends");
    for area in 0..areas.len() {
        assert_eq!(came.sides(area), wanted.sides(area), "area {area}");
    }
    assert_eq!(came.ring_ends, wanted.ring_ends, "ring_ends");
    assert_eq!(problems(&cover.problems), listed);
    assert_eq!(found, moved, "moved");
}

fn locked_refused(points: &[(i32, i32)], ring_ends: &[usize], area_ends: &[usize], locked: &[usize], max_gap: i64, wanted: &str) {
    let points: Vec<GridPoint> = points.iter().map(|&(x, y)| GridPoint { x, y }).collect();
    let options = CoverOptions { max_gap, overlaps: FIRST };
    let found = cover_clean_locked(&points, ring_ends, area_ends, locked, options).err().map(name);
    assert_eq!(found, Some(wanted), "{points:?} {ring_ends:?} {area_ends:?} {locked:?} {max_gap}");
}

/// On a map where every `every`th area is locked, from `first` on: how many corners, rings, problems
/// and moved areas come out, and a digest of every number in the one right answer.
fn locked_fits_large(map: &Map, every: usize, first: usize, max_gap: i64, overlaps: OverlapRule, counts: [usize; 4], wanted: u64) {
    let locked: Vec<usize> = (first..map.area_ends.len()).step_by(every).collect();
    let options = CoverOptions { max_gap, overlaps };
    let result = match cover_clean_locked(&map.points, &map.ring_ends, &map.area_ends, &locked, options) {
        Ok(result) => result,
        Err(error) => panic!("{}", name(error)),
    };
    let LockedCover { cover, moved } = result;
    assert_eq!([cover.points.len(), cover.ring_ends.len(), cover.problems.len(), moved.len()], counts);
    let mut digest = 0;
    for p in &cover.points {
        add(&mut digest, p.x.into());
        add(&mut digest, p.y.into());
    }
    for &number in cover.ring_ends.iter().chain(&cover.area_ends).chain(&moved) {
        add(&mut digest, number as i64);
    }
    add_problems(&mut digest, &cover.problems);
    assert_eq!(digest, wanted);
}

/// The same as without the word, and nothing is moved, though edges are bent.
#[test]
fn no_locked_areas() {
    locked_fits(
        &[
            &[&[(0, 0), (40, 13), (40, 40), (0, 40)]],
            &[&[(0, -20), (30, -20), (10, 30)]],
        ],
        &[],
        5,
        FIRST,
        &[
            &[&[(0, 0), (4, 1), (19, 6), (40, 13), (40, 40), (0, 40)]],
            &[&[(0, -20), (30, -20), (19, 6), (4, 1)]],
        ],
        &[],
        &[
            problem("Overlap", &[0, 1], 405, (4, 1), &[0]),
        ],
    );
}

/// The rule would give it to area 0.
#[test]
fn a_locked_area_wins_from_a_lower_number() {
    locked_fits(
        &[
            &[&[(0, 0), (40, 0), (40, 30), (0, 30)]],
            &[&[(30, 10), (60, 10), (60, 20), (30, 20)]],
        ],
        &[1],
        0,
        FIRST,
        &[
            &[&[(0, 0), (40, 0), (40, 10), (30, 10), (30, 20), (40, 20), (40, 30), (0, 30)]],
            &[&[(30, 10), (40, 10), (60, 10), (60, 20), (40, 20), (30, 20)]],
        ],
        &[],
        &[
            problem("Overlap", &[0, 1], 200, (30, 10), &[1]),
        ],
    );
}

/// Though the smallest should win, and one of the rooms lies half outside.
#[test]
fn a_locked_hall_wins_from_the_rooms_in_it() {
    locked_fits(
        &[
            &[&[(0, 0), (100, 0), (100, 100), (0, 100)]],
            &[&[(20, 20), (80, 20), (80, 80), (20, 80)]],
            &[&[(90, 40), (110, 40), (110, 60), (90, 60)]],
        ],
        &[0],
        0,
        SMALLEST,
        &[
            &[&[(0, 0), (100, 0), (100, 40), (100, 60), (100, 100), (0, 100)]],
            &[],
            &[&[(100, 40), (110, 40), (110, 60), (100, 60)]],
        ],
        &[],
        &[
            problem("Overlap", &[0, 1], 7200, (20, 20), &[0]),
            problem("Overlap", &[0, 2], 400, (90, 40), &[0]),
        ],
    );
}

/// The other two still share out their own overlap by the rule.
#[test]
fn one_locked_area_among_three() {
    locked_fits(
        &[
            &[&[(0, 0), (40, 0), (40, 30), (0, 30)]],
            &[&[(20, 10), (60, 10), (60, 20), (20, 20)]],
            &[&[(30, -5), (70, -5), (70, 45), (30, 45)]],
        ],
        &[1],
        0,
        LARGEST,
        &[
            &[&[(0, 0), (30, 0), (30, 10), (20, 10), (20, 20), (30, 20), (30, 30), (0, 30)]],
            &[&[(20, 10), (30, 10), (40, 10), (60, 10), (60, 20), (40, 20), (30, 20), (20, 20)]],
            &[&[(30, -5), (70, -5), (70, 45), (30, 45), (30, 30), (30, 20), (40, 20), (60, 20), (60, 10), (40, 10), (30, 10), (30, 0)]],
        ],
        &[],
        &[
            problem("Overlap", &[0, 1], 200, (20, 10), &[1]),
            problem("Overlap", &[0, 2], 200, (30, 0), &[2]),
            problem("Overlap", &[0, 1, 2], 200, (30, 10), &[1]),
            problem("Overlap", &[0, 2], 200, (30, 20), &[2]),
            problem("Overlap", &[1, 2], 400, (40, 10), &[1]),
        ],
    );
}

/// Area 0 is the larger one of the two only with what it loses.
#[test]
fn surfaces_are_those_before_the_locked_area_took_its_share() {
    locked_fits(
        &[
            &[&[(0, 0), (60, 0), (60, 20), (0, 20)]],
            &[&[(50, 0), (90, 0), (90, 25), (50, 25)]],
            &[&[(-10, -10), (30, -10), (30, 40), (-10, 40)]],
        ],
        &[2],
        0,
        LARGEST,
        &[
            &[&[(30, 0), (50, 0), (60, 0), (60, 20), (50, 20), (30, 20)]],
            &[&[(50, 20), (60, 20), (60, 0), (90, 0), (90, 25), (50, 25)]],
            &[&[(-10, -10), (30, -10), (30, 0), (30, 20), (30, 40), (-10, 40)]],
        ],
        &[],
        &[
            problem("Overlap", &[0, 2], 1200, (0, 0), &[2]),
            problem("Overlap", &[0, 1], 400, (50, 0), &[0]),
        ],
    );
}

/// Both keep the piece, and it is listed as not solved.
#[test]
fn two_locked_areas_that_overlap() {
    locked_fits(
        &[
            &[&[(0, 0), (40, 0), (40, 30), (0, 30)]],
            &[&[(30, 10), (60, 10), (60, 20), (30, 20)]],
        ],
        &[0, 1],
        0,
        FIRST,
        &[
            &[&[(0, 0), (40, 0), (40, 10), (40, 20), (40, 30), (0, 30)]],
            &[&[(30, 10), (40, 10), (60, 10), (60, 20), (40, 20), (30, 20)]],
        ],
        &[],
        &[
            problem("Overlap", &[0, 1], 200, (30, 10), &[]),
        ],
    );
}

/// It loses its ground to both, and where both of them lie it is named but nobody wins.
#[test]
fn two_locked_areas_over_a_third_one() {
    locked_fits(
        &[
            &[&[(0, 0), (100, 0), (100, 60), (0, 60)]],
            &[&[(20, 10), (60, 10), (60, 40), (20, 40)]],
            &[&[(50, 20), (80, 20), (80, 50), (50, 50)]],
        ],
        &[2, 1],
        0,
        FIRST,
        &[
            &[&[(0, 0), (100, 0), (100, 60), (0, 60)], &[(20, 10), (20, 40), (50, 40), (50, 50), (80, 50), (80, 20), (60, 20), (60, 10)]],
            &[&[(20, 10), (60, 10), (60, 20), (60, 40), (50, 40), (20, 40)]],
            &[&[(50, 20), (60, 20), (80, 20), (80, 50), (50, 50), (50, 40)]],
        ],
        &[],
        &[
            problem("Overlap", &[0, 1], 2000, (20, 10), &[1]),
            problem("Overlap", &[0, 1, 2], 400, (50, 20), &[]),
            problem("Overlap", &[0, 2], 1400, (50, 40), &[2]),
        ],
    );
}

/// The hall comes out whole, without a hole.
#[test]
fn a_locked_room_in_a_locked_hall() {
    locked_fits(
        &[
            &[&[(0, 0), (100, 0), (100, 100), (0, 100)]],
            &[&[(20, 20), (80, 20), (80, 80), (20, 80)]],
            &[&[(40, 40), (60, 40), (60, 60), (40, 60)]],
        ],
        &[0, 1],
        0,
        SMALLEST,
        &[
            &[&[(0, 0), (100, 0), (100, 100), (0, 100)]],
            &[&[(20, 20), (80, 20), (80, 80), (20, 80)]],
            &[],
        ],
        &[],
        &[
            problem("Overlap", &[0, 1], 6400, (20, 20), &[]),
            problem("Overlap", &[0, 1, 2], 800, (40, 40), &[]),
        ],
    );
}

/// They have all their sides in common, and a neighbour shares some.
#[test]
fn the_same_locked_area_twice() {
    locked_fits(
        &[
            &[&[(0, 0), (50, 0), (50, 50), (0, 50)]],
            &[&[(50, 10), (70, 10), (70, 30), (50, 30)]],
            &[&[(0, 0), (50, 0), (50, 50), (0, 50)]],
        ],
        &[0, 2],
        5,
        FIRST,
        &[
            &[&[(0, 0), (50, 0), (50, 10), (50, 30), (50, 50), (0, 50)]],
            &[&[(50, 10), (70, 10), (70, 30), (50, 30)]],
            &[&[(0, 0), (50, 0), (50, 10), (50, 30), (50, 50), (0, 50)]],
        ],
        &[],
        &[
            problem("Overlap", &[0, 2], 5000, (0, 0), &[]),
        ],
    );
}

/// With holes, one of them just around the end of another area.
#[test]
fn locked_areas_in_a_row_that_each_overlap_the_next() {
    locked_fits(
        &[
            &[&[(0, 0), (40, 0), (40, 40), (0, 40)], &[(10, 10), (30, 10), (30, 30), (10, 30)]],
            &[&[(30, 5), (70, 5), (70, 35), (30, 35)]],
            &[&[(60, 0), (100, 0), (100, 40), (60, 40)], &[(65, 5), (95, 5), (95, 35), (65, 35)]],
            &[&[(10, 15), (95, 15), (95, 20), (10, 20)]],
        ],
        &[0, 1, 2, 3],
        3,
        LARGEST,
        &[
            &[&[(0, 0), (40, 0), (40, 5), (40, 15), (40, 20), (40, 35), (40, 40), (0, 40)], &[(10, 10), (10, 15), (10, 20), (10, 30), (30, 30), (30, 20), (30, 15), (30, 10)]],
            &[&[(30, 5), (40, 5), (60, 5), (65, 5), (70, 5), (70, 15), (70, 20), (70, 35), (65, 35), (60, 35), (40, 35), (30, 35), (30, 30), (30, 20), (30, 15), (30, 10)]],
            &[&[(60, 0), (100, 0), (100, 40), (60, 40), (60, 35), (60, 20), (60, 15), (60, 5)], &[(65, 5), (65, 15), (65, 20), (65, 35), (70, 35), (95, 35), (95, 20), (95, 15), (95, 5), (70, 5)]],
            &[&[(10, 15), (30, 15), (40, 15), (60, 15), (65, 15), (70, 15), (95, 15), (95, 20), (70, 20), (65, 20), (60, 20), (40, 20), (30, 20), (10, 20)]],
        ],
        &[],
        &[
            problem("Overlap", &[0, 1], 200, (30, 5), &[]),
            problem("Overlap", &[0, 1, 3], 100, (30, 15), &[]),
            problem("Overlap", &[0, 1], 300, (30, 20), &[]),
            problem("Overlap", &[1, 3], 200, (40, 15), &[]),
            problem("Overlap", &[1, 2], 100, (60, 5), &[]),
            problem("Overlap", &[1, 2, 3], 50, (60, 15), &[]),
            problem("Overlap", &[1, 2], 150, (60, 20), &[]),
            problem("Overlap", &[1, 3], 50, (65, 15), &[]),
        ],
    );
}

/// It has the longest side along it.
#[test]
fn a_locked_area_doesn_t_get_the_gap_beside_it() {
    locked_fits(
        &[
            &[&[(0, 0), (200, 0), (200, 50), (0, 50)]],
            &[&[(0, 54), (90, 54), (90, 94), (0, 94)]],
            &[&[(90, 54), (200, 54), (200, 94), (90, 94)]],
            &[&[(-10, 0), (0, 0), (0, 94), (-10, 94)]],
            &[&[(200, 0), (210, 0), (210, 94), (200, 94)]],
        ],
        &[0],
        5,
        FIRST,
        &[
            &[&[(0, 0), (200, 0), (200, 50), (0, 50)]],
            &[&[(0, 50), (90, 54), (90, 94), (0, 94), (0, 54)]],
            &[&[(0, 50), (200, 50), (200, 54), (200, 94), (90, 94), (90, 54)]],
            &[&[(-10, 0), (0, 0), (0, 50), (0, 54), (0, 94), (-10, 94)]],
            &[&[(200, 0), (210, 0), (210, 94), (200, 94), (200, 54), (200, 50)]],
        ],
        &[],
        &[
            problem("Gap", &[0, 1, 2, 3, 4], 1600, (0, 50), &[1, 2]),
        ],
    );
}

/// Two areas below it get their part, and the locked one above gets none.
#[test]
fn a_gap_beside_a_locked_area_is_shared_out() {
    locked_fits(
        &[
            &[&[(0, 0), (100, 0), (100, 50), (0, 50)]],
            &[&[(100, 0), (200, 0), (200, 50), (100, 50)]],
            &[&[(0, 54), (200, 54), (200, 94), (0, 94)]],
            &[&[(-10, 0), (0, 0), (0, 94), (-10, 94)]],
            &[&[(200, 0), (210, 0), (210, 94), (200, 94)]],
        ],
        &[2],
        5,
        FIRST,
        &[
            &[&[(0, 0), (100, 0), (100, 50), (200, 54), (0, 54), (0, 50)]],
            &[&[(100, 0), (200, 0), (200, 50), (200, 54), (100, 50)]],
            &[&[(0, 54), (200, 54), (200, 94), (0, 94)]],
            &[&[(-10, 0), (0, 0), (0, 50), (0, 54), (0, 94), (-10, 94)]],
            &[&[(200, 0), (210, 0), (210, 94), (200, 94), (200, 54), (200, 50)]],
        ],
        &[],
        &[
            problem("Gap", &[0, 1, 2, 3, 4], 1600, (0, 50), &[0, 1]),
        ],
    );
}

/// A short side is enough for all of it.
#[test]
fn a_gap_with_one_area_that_may_grow() {
    locked_fits(
        &[
            &[&[(0, 0), (200, 0), (200, 50), (0, 50)]],
            &[&[(0, 54), (90, 54), (90, 94), (0, 94)]],
            &[&[(90, 54), (200, 54), (200, 94), (90, 94)]],
            &[&[(-10, 0), (0, 0), (0, 94), (-10, 94)]],
            &[&[(200, 0), (210, 0), (210, 94), (200, 94)]],
        ],
        &[4, 0, 1, 2],
        5,
        FIRST,
        &[
            &[&[(0, 0), (200, 0), (200, 50), (0, 50)]],
            &[&[(0, 54), (90, 54), (90, 94), (0, 94)]],
            &[&[(90, 54), (200, 54), (200, 94), (90, 94)]],
            &[&[(-10, 0), (0, 0), (0, 50), (200, 50), (200, 54), (90, 54), (0, 54), (0, 94), (-10, 94)]],
            &[&[(200, 0), (210, 0), (210, 94), (200, 94), (200, 54), (200, 50)]],
        ],
        &[],
        &[
            problem("Gap", &[0, 1, 2, 3, 4], 1600, (0, 50), &[3]),
        ],
    );
}

/// It is listed all the same.
#[test]
fn a_gap_between_locked_areas_only_stays() {
    locked_fits(
        &[
            &[&[(0, 0), (200, 0), (200, 50), (0, 50)]],
            &[&[(0, 54), (90, 54), (90, 94), (0, 94)]],
            &[&[(90, 54), (200, 54), (200, 94), (90, 94)]],
            &[&[(-10, 0), (0, 0), (0, 94), (-10, 94)]],
            &[&[(200, 0), (210, 0), (210, 94), (200, 94)]],
        ],
        &[0, 1, 2, 3, 4],
        5,
        FIRST,
        &[
            &[&[(0, 0), (200, 0), (200, 50), (0, 50)]],
            &[&[(0, 54), (90, 54), (90, 94), (0, 94)]],
            &[&[(90, 54), (200, 54), (200, 94), (90, 94)]],
            &[&[(-10, 0), (0, 0), (0, 50), (0, 54), (0, 94), (-10, 94)]],
            &[&[(200, 0), (210, 0), (210, 94), (200, 94), (200, 54), (200, 50)]],
        ],
        &[],
        &[
            problem("Gap", &[0, 1, 2, 3, 4], 1600, (0, 50), &[]),
        ],
    );
}

/// And one in its neighbour is filled.
#[test]
fn a_narrow_hole_in_a_locked_area_stays() {
    locked_fits(
        &[
            &[&[(0, 0), (50, 0), (50, 50), (0, 50)], &[(10, 10), (13, 10), (13, 40), (10, 40)]],
            &[&[(50, 0), (100, 0), (100, 50), (50, 50)], &[(60, 10), (63, 10), (63, 40), (60, 40)]],
        ],
        &[0],
        5,
        FIRST,
        &[
            &[&[(0, 0), (50, 0), (50, 50), (0, 50)], &[(10, 10), (10, 40), (13, 40), (13, 10)]],
            &[&[(50, 0), (100, 0), (100, 50), (50, 50)]],
        ],
        &[],
        &[
            problem("Gap", &[0], 180, (10, 10), &[]),
            problem("Gap", &[1], 180, (60, 10), &[1]),
        ],
    );
}

/// Area 1 is named beside the gap, but the ground there belongs to area 0.
#[test]
fn a_side_that_was_lost_to_a_locked_area_doesn_t_count() {
    locked_fits(
        &[
            &[&[(0, 0), (30, 0), (30, 30), (0, 30)]],
            &[&[(10, 5), (30, 5), (30, 25), (10, 25)]],
            &[&[(33, 0), (63, 0), (63, 30), (33, 30)]],
            &[&[(0, 30), (63, 30), (63, 40), (0, 40)]],
            &[&[(0, -10), (63, -10), (63, 0), (0, 0)]],
        ],
        &[0, 2, 3, 4],
        5,
        SMALLEST,
        &[
            &[&[(0, 0), (30, 0), (30, 5), (30, 25), (30, 30), (0, 30)]],
            &[],
            &[&[(33, 0), (63, 0), (63, 30), (33, 30)]],
            &[&[(0, 30), (30, 30), (33, 30), (63, 30), (63, 40), (0, 40)]],
            &[&[(0, -10), (63, -10), (63, 0), (33, 0), (30, 0), (0, 0)]],
        ],
        &[],
        &[
            problem("Overlap", &[0, 1], 800, (10, 5), &[0]),
            problem("Gap", &[0, 1, 2, 3, 4], 180, (30, 0), &[]),
        ],
    );
}

/// Area 1 lost most of its side to area 0, and what is left wins the whole gap.
#[test]
fn a_side_that_is_left_over_counts() {
    locked_fits(
        &[
            &[&[(0, 0), (30, 0), (30, 30), (0, 30)]],
            &[&[(10, 5), (30, 5), (30, 45), (10, 45)]],
            &[&[(33, 0), (63, 0), (63, 45), (33, 45)]],
            &[&[(0, 45), (63, 45), (63, 55), (0, 55)]],
            &[&[(0, -10), (63, -10), (63, 0), (0, 0)]],
        ],
        &[0, 2, 3, 4],
        5,
        SMALLEST,
        &[
            &[&[(0, 0), (30, 0), (30, 5), (30, 30), (10, 30), (0, 30)]],
            &[&[(10, 30), (30, 30), (30, 5), (30, 0), (33, 0), (33, 45), (30, 45), (10, 45)]],
            &[&[(33, 0), (63, 0), (63, 45), (33, 45)]],
            &[&[(0, 45), (10, 45), (30, 45), (33, 45), (63, 45), (63, 55), (0, 55)]],
            &[&[(0, -10), (63, -10), (63, 0), (33, 0), (30, 0), (0, 0)]],
        ],
        &[],
        &[
            problem("Overlap", &[0, 1], 1000, (10, 5), &[0]),
            problem("Gap", &[0, 1, 2, 3, 4], 270, (30, 0), &[1]),
        ],
    );
}

/// A hall is locked, and the other two share the gap.
#[test]
fn a_gap_that_touches_itself_beside_a_locked_area() {
    locked_fits(
        &[
            &[&[(0, 0), (30, 0), (30, 10), (20, 10), (20, 30), (30, 30), (30, 40), (0, 40)]],
            &[&[(30, 0), (60, 0), (60, 40), (30, 40), (30, 30), (40, 30), (40, 10), (30, 10)]],
            &[&[(30, 10), (36, 20), (24, 20)]],
        ],
        &[0],
        14,
        FIRST,
        &[
            &[&[(0, 0), (30, 0), (30, 10), (20, 10), (20, 30), (30, 30), (30, 40), (0, 40)]],
            &[&[(30, 0), (60, 0), (60, 40), (30, 40), (30, 30), (36, 20), (40, 10), (30, 10)]],
            &[&[(20, 10), (30, 10), (40, 10), (36, 20), (30, 30), (20, 30)]],
        ],
        &[],
        &[
            problem("Gap", &[0, 1, 2], 680, (20, 10), &[1, 2]),
        ],
    );
}

/// Nobody gets it.
#[test]
fn a_gap_that_touches_itself_between_locked_areas() {
    locked_fits(
        &[
            &[&[(0, 0), (30, 0), (30, 10), (20, 10), (20, 30), (30, 30), (30, 40), (0, 40)]],
            &[&[(30, 0), (60, 0), (60, 40), (30, 40), (30, 30), (40, 30), (40, 10), (30, 10)]],
            &[&[(30, 10), (36, 20), (24, 20)]],
        ],
        &[1, 2, 0],
        14,
        FIRST,
        &[
            &[&[(0, 0), (30, 0), (30, 10), (20, 10), (20, 30), (30, 30), (30, 40), (0, 40)]],
            &[&[(30, 0), (60, 0), (60, 40), (30, 40), (30, 30), (40, 30), (40, 10), (30, 10)]],
            &[&[(24, 20), (30, 10), (36, 20)]],
        ],
        &[],
        &[
            problem("Gap", &[0, 1, 2], 680, (20, 10), &[]),
        ],
    );
}

/// The corner of area 1 lies half a unit beside it, so area 0 is moved and area 2 isn't.
#[test]
fn a_corner_that_pulls_a_locked_side() {
    locked_fits(
        &[
            &[&[(0, 0), (11, 1), (0, 20)]],
            &[&[(5, 0), (11, -9), (9, 0)]],
            &[&[(30, 0), (39, 0), (39, 9), (30, 9)]],
        ],
        &[2, 0],
        0,
        FIRST,
        &[
            &[&[(0, 0), (5, 0), (11, 1), (0, 20)]],
            &[&[(5, 0), (11, -9), (9, 0)]],
            &[&[(30, 0), (39, 0), (39, 9), (30, 9)]],
        ],
        &[0],
        &[
        ],
    );
}

/// Both are moved by their crossings, and the one with straight sides isn't.
#[test]
fn locked_areas_that_cross_between_the_steps() {
    locked_fits(
        &[
            &[&[(0, 0), (50, 21), (0, 40)]],
            &[&[(20, -10), (33, 50), (60, 50)]],
            &[&[(-20, -20), (80, -20), (80, 60), (-20, 60)]],
        ],
        &[0, 1, 2],
        0,
        LARGEST,
        &[
            &[&[(0, 0), (24, 10), (37, 16), (50, 21), (43, 24), (28, 29), (0, 40)]],
            &[&[(20, -10), (37, 16), (43, 24), (60, 50), (33, 50), (28, 29), (24, 10)]],
            &[&[(-20, -20), (80, -20), (80, 60), (-20, 60)]],
        ],
        &[0, 1],
        &[
            problem("Overlap", &[0, 2], 1536, (0, 0), &[]),
            problem("Overlap", &[1, 2], 236, (20, -10), &[]),
            problem("Overlap", &[0, 1, 2], 373, (24, 10), &[]),
            problem("Overlap", &[1, 2], 1042, (28, 29), &[]),
            problem("Overlap", &[0, 2], 74, (37, 16), &[]),
        ],
    );
}

/// On an upright side, a level one and a slanted one.
#[test]
fn new_corners_on_a_straight_line_move_nothing() {
    locked_fits(
        &[
            &[&[(0, 0), (30, 0), (30, 30)]],
            &[&[(10, 10), (20, 20), (0, 20)]],
            &[&[(10, 0), (20, 0), (15, -9)]],
            &[&[(30, 7), (40, 7), (40, 9)]],
        ],
        &[0],
        0,
        FIRST,
        &[
            &[&[(0, 0), (10, 0), (20, 0), (30, 0), (30, 7), (30, 30), (20, 20), (10, 10)]],
            &[&[(0, 20), (10, 10), (20, 20)]],
            &[&[(10, 0), (15, -9), (20, 0)]],
            &[&[(30, 7), (40, 7), (40, 9)]],
        ],
        &[],
        &[
        ],
    );
}

/// Area 0 has a spike that folds back on itself, and area 1 has a corner beside it.
#[test]
fn a_bent_edge_that_is_there_twice_moves_nothing() {
    locked_fits(
        &[
            &[&[(0, 0), (11, 1), (0, 0), (0, 20), (-20, 20), (-20, 0)]],
            &[&[(5, 0), (11, -9), (9, 0)]],
        ],
        &[0],
        0,
        FIRST,
        &[
            &[&[(-20, 0), (0, 0), (0, 20), (-20, 20)]],
            &[&[(5, 0), (11, -9), (9, 0)]],
        ],
        &[],
        &[
        ],
    );
}

/// It is moved and has no rings left.
#[test]
fn a_locked_area_that_rounding_flattens() {
    locked_fits(
        &[
            &[&[(0, 0), (10, 1), (5, 0)]],
            &[&[(0, 5), (9, 5), (9, 14), (0, 14)]],
        ],
        &[0, 1],
        0,
        FIRST,
        &[
            &[],
            &[&[(0, 5), (9, 5), (9, 14), (0, 14)]],
        ],
        &[0],
        &[
        ],
    );
}

/// Two gaps that are equal in all else, but area 0 lost its side along the upper one.
#[test]
fn a_problem_that_stays_comes_before_one_that_is_solved() {
    locked_fits(
        &[
            &[&[(0, 0), (20, -4), (20, 4)]],
            &[&[(-20, -30), (40, -30), (40, 30), (-20, 30)], &[(0, 0), (20, -10), (20, 4), (10, 8)]],
            &[&[(0, 0), (15, 0), (20, 4)], &[(0, 0), (10, -20), (20, -10)]],
        ],
        &[1, 2],
        9,
        FIRST,
        &[
            &[&[(0, 0), (20, -10), (20, -4), (20, 4), (15, 0)]],
            &[&[(-20, -30), (40, -30), (40, 30), (-20, 30)], &[(0, 0), (10, 8), (20, 4), (20, -4), (20, -10)]],
            &[&[(0, 0), (10, -20), (20, -10)], &[(0, 0), (15, 0), (20, 4)]],
        ],
        &[],
        &[
            problem("Overlap", &[0, 2], 60, (0, 0), &[2]),
            problem("Gap", &[0, 1, 2], 120, (0, 0), &[]),
            problem("Gap", &[0, 1, 2], 120, (0, 0), &[0]),
            problem("Overlap", &[1, 2], 300, (0, 0), &[]),
        ],
    );
}

/// All three are moved, and listed once each.
#[test]
fn locked_numbers_in_any_order_and_more_than_once() {
    locked_fits(
        &[
            &[&[(0, 0), (50, 21), (0, 40)]],
            &[&[(20, -10), (33, 50), (60, 50)]],
            &[&[(-3, 7), (70, 12), (70, 30)]],
        ],
        &[2, 0, 2, 1, 0],
        4,
        FIRST,
        &[
            &[&[(0, 0), (20, 9), (24, 10), (37, 16), (50, 21), (46, 22), (43, 24), (28, 29), (0, 40), (0, 8), (0, 7)]],
            &[&[(20, -10), (33, 9), (37, 16), (40, 21), (43, 24), (60, 50), (33, 50), (28, 29), (26, 16), (24, 10), (24, 9)]],
            &[&[(-3, 7), (0, 7), (20, 9), (24, 9), (33, 9), (70, 12), (70, 30), (46, 22), (40, 21), (26, 16), (0, 8)]],
        ],
        &[0, 1, 2],
        &[
            problem("Overlap", &[0, 2], 176, (0, 7), &[]),
            problem("Overlap", &[1, 2], 76, (24, 9), &[]),
            problem("Overlap", &[0, 1, 2], 121, (24, 10), &[]),
            problem("Overlap", &[0, 1], 232, (26, 16), &[]),
            problem("Overlap", &[0, 2], 60, (37, 16), &[]),
        ],
    );
}

/// Corners off by up to 20 units.
#[test]
fn a_2000_plots_with_every_third_one_locked() {
    let map = plots(2000, 2500, 20);
    locked_fits_large(&map, 3, 1, 100, FIRST, [27581, 2035, 5555, 665], 18353870952370880820);
}

/// Errors as large as half a plot, so many locked ones overlap.
#[test]
fn a_400_plots_on_single_units_with_every_second_one_locked() {
    let map = plots(400, 12, 6);
    locked_fits_large(&map, 2, 0, 30, SMALLEST, [5269, 448, 989, 200], 2533000472392492912);
}

/// It must not take the time of the whole map for each of them.
#[test]
fn a_30000_locked_plots_that_all_overlap_their_neighbours() {
    let map = plots(30000, 2500, 20);
    locked_fits_large(&map, 1, 0, 100, LARGEST, [358817, 30000, 85064, 29930], 6391075341436042365);
}

/// A number that no area has is the last of the errors.
#[test]
fn locked_areas_that_aren_t_there() {
    locked_refused(&[(0, 0), (10, 0), (10, 10)], &[3], &[1], &[1], 5, "InvalidOption");
    locked_refused(&[(0, 0), (10, 0), (10, 10)], &[3], &[1], &[0, usize::MAX], 5, "InvalidOption");
    locked_refused(&[], &[], &[], &[0], 5, "InvalidOption");
    locked_refused(&[(0, 0), (10, 0), (10, 10)], &[3], &[1], &[0], -1, "InvalidOption");
    locked_refused(&[(500000001, 0), (0, 5), (0, 0)], &[3], &[1], &[7], 5, "CoordinateOutOfRange");
    locked_refused(&[(0, 0), (10, 0), (10, 10)], &[3], &[2], &[7], 5, "InvalidRings");
}
