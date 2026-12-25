// Written by compare/join/cases.py. Change that file, not this one.
use marrow_join::*;

fn at(x: f64, y: f64) -> Point2 {
    Point2 { x, y }
}

/// SplitMix64.
struct Random(u64);

impl Random {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        (z ^ (z >> 31)) % n
    }
}

#[derive(Default)]
struct Areas {
    points: Vec<Point2>,
    ring_ends: Vec<usize>,
    area_ends: Vec<usize>,
}

const TURNS: [(f64, f64); 16] = [
    (16.0, 0.0), (15.0, 6.0), (11.0, 11.0), (6.0, 15.0), (0.0, 16.0), (-6.0, 15.0), (-11.0, 11.0), (-15.0, 6.0),
    (-16.0, 0.0), (-15.0, -6.0), (-11.0, -11.0), (-6.0, -15.0), (0.0, -16.0), (6.0, -15.0), (11.0, -11.0), (15.0, -6.0),
];

impl Areas {
    fn star(&mut self, r: &mut Random, x: f64, y: f64, low: u64, high: u64) {
        for (tx, ty) in TURNS {
            let reach = (low + r.below(high - low)) as f64;
            self.points.push(at(x + tx * reach / 64.0, y + ty * reach / 64.0));
        }
        self.ring_ends.push(self.points.len());
    }

    fn triangle(&mut self, corners: [Point2; 3]) {
        self.points.extend(corners);
        self.ring_ends.push(self.points.len());
        self.area_ends.push(self.ring_ends.len());
    }

    fn index(&self) -> AreaIndex {
        AreaIndex::build(&self.points, &self.ring_ends, &self.area_ends).unwrap()
    }
}

/// Stars with holes, second outlines and overlaps.
fn made_up_areas(seed: u64, count: u64, world: u64, size: u64) -> Areas {
    let mut r = Random(seed);
    let mut areas = Areas::default();
    for i in 0..count {
        let x = r.below(world) as f64 / 8.0;
        let y = r.below(world) as f64 / 8.0;
        areas.star(&mut r, x, y, size, 4 * size);
        if i % 2 == 0 {
            areas.star(&mut r, x, y, 1, size);
        }
        if i % 3 == 0 {
            areas.star(&mut r, x + size as f64, y, size, 2 * size);
        }
        areas.area_ends.push(areas.ring_ends.len());
    }
    areas
}

/// Every eighth point is exactly the corner of an area.
fn made_up_points(seed: u64, count: u64, world: u64, corners: &[Point2]) -> Vec<Point2> {
    let mut r = Random(seed);
    (0..count)
        .map(|i| {
            if i % 8 == 0 {
                corners[r.below(corners.len() as u64) as usize]
            } else {
                let x = r.below(world * 8) as f64 / 64.0;
                at(x, r.below(world * 8) as f64 / 64.0)
            }
        })
        .collect()
}

fn add_to_digest(digest: &mut u64, number: u64) {
    for b in number.to_le_bytes() {
        *digest = (*digest ^ u64::from(b)).wrapping_mul(0x100000001B3);
    }
}

fn expect(points: &[Point2], ring_ends: &[usize], area_ends: &[usize], asked: &[Point2], wanted: &[Option<usize>]) {
    let index = AreaIndex::build(points, ring_ends, area_ends).unwrap();
    assert_eq!(index.locate(asked, 1).unwrap(), wanted);
    assert_eq!(index.locate(asked, 3).unwrap(), wanted);
}

fn expect_map(areas: &Areas, seed: u64, asked: u64, world: u64, wanted_none: usize, wanted_digest: u64) {
    let index = areas.index();
    let points = made_up_points(seed, asked, world, &areas.points);
    let one = index.locate(&points, 1).unwrap();
    assert_eq!(one.len() as u64, asked);
    assert_eq!(one.iter().filter(|answer| answer.is_none()).count(), wanted_none);
    let mut digest = 0xCBF29CE484222325;
    for answer in &one {
        add_to_digest(&mut digest, answer.map_or(u64::MAX, |area| area as u64));
    }
    assert_eq!(digest, wanted_digest);
    for workers in [2, 3, 4, 7, 64] {
        assert!(index.locate(&points, workers).unwrap() == one, "{workers} workers");
    }
}

fn area_error(points: &[Point2], ring_ends: &[usize], area_ends: &[usize]) -> Option<IndexError> {
    AreaIndex::build(points, ring_ends, area_ends).err()
}

fn bx(min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> Box2 {
    Box2 { min_x, min_y, max_x, max_y }
}

fn box_error(b: Box2) -> Option<IndexError> {
    BoxIndex::build(&[b]).err()
}

fn expect_near(
    points: &[Point2],
    ring_ends: &[usize],
    area_ends: &[usize],
    reach: f64,
    asked: &[Point2],
    wanted: &[Option<usize>],
) {
    let index = AreaIndex::build(points, ring_ends, area_ends).unwrap();
    assert_eq!(index.locate_near(asked, reach, 1).unwrap(), wanted);
    assert_eq!(index.locate_near(asked, reach, 3).unwrap(), wanted);
}

fn expect_near_map(areas: &Areas, reach: f64, seed: u64, asked: u64, world: u64, wanted_none: usize, wanted_digest: u64) {
    let index = areas.index();
    let points = made_up_points(seed, asked, world, &areas.points);
    let one = index.locate_near(&points, reach, 1).unwrap();
    assert_eq!(one.len() as u64, asked);
    assert_eq!(one.iter().filter(|answer| answer.is_none()).count(), wanted_none);
    let mut digest = 0xCBF29CE484222325;
    for answer in &one {
        add_to_digest(&mut digest, answer.map_or(u64::MAX, |area| area as u64));
    }
    assert_eq!(digest, wanted_digest);
    assert!(index.locate_near(&points, reach, 4).unwrap() == one);
}

#[test]
fn near_a_square_with_a_hole() {
    expect_near(&[at(0.0, 0.0), at(10.0, 0.0), at(10.0, 10.0), at(0.0, 10.0), at(4.0, 4.0), at(6.0, 4.0), at(6.0, 6.0), at(4.0, 6.0)], &[4, 8], &[2],
        2.0, &[at(1.0, 1.0), at(5.0, 5.0), at(12.0, 5.0), at(12.1, 5.0), at(5.0, 12.0), at(5.0, -2.0), at(5.0, -2.1), at(-2.0, 5.0), at(11.0, 11.0), at(11.5, 11.5), at(10.0, 5.0), at(3.0, 12.0), at(-1.0, 0.0)],
        &[Some(0), Some(0), Some(0), None, Some(0), Some(0), None, Some(0), Some(0), None, Some(0), Some(0), Some(0)]);
}

#[test]
fn near_takes_the_nearest_and_then_the_lowest() {
    expect_near(&[at(0.0, 0.0), at(1.0, 0.0), at(1.0, 1.0), at(0.0, 1.0), at(4.0, 0.0), at(5.0, 0.0), at(5.0, 1.0), at(4.0, 1.0), at(4.0, 0.0), at(5.0, 0.0), at(5.0, 1.0), at(4.0, 1.0), at(0.0, 5.0), at(1.0, 5.0), at(1.0, 6.0), at(0.0, 6.0)], &[4, 8, 12, 16], &[1, 2, 3, 4],
        10.0, &[at(2.0, 0.5), at(2.5, 0.5), at(2.6, 0.5), at(3.9, 0.5), at(0.5, 3.0), at(0.5, 2.9), at(0.5, 3.1), at(5.0, 1.0), at(30.0, 30.0)],
        &[Some(0), Some(0), Some(1), Some(1), Some(0), Some(0), Some(3), Some(1), None]);
}

#[test]
fn near_counts_level_edges_points_and_lines() {
    expect_near(&[at(0.0, 0.0), at(4.0, 0.0), at(2.0, 0.0), at(9.0, 9.0), at(9.0, 9.0), at(9.0, 9.0), at(0.0, 20.0), at(0.0, 24.0), at(0.0, 22.0)], &[3, 6, 9], &[1, 2, 3],
        1.0, &[at(2.0, 0.5), at(2.0, -1.0), at(2.0, 1.01), at(5.0, 0.0), at(5.1, 0.0), at(9.0, 9.0), at(9.5, 9.5), at(10.0, 10.0), at(1.0, 23.0), at(0.0, 25.0), at(0.0, 22.0)],
        &[Some(0), Some(0), None, Some(0), None, Some(1), Some(1), None, Some(2), Some(2), Some(2)]);
}

#[test]
fn near_with_no_reach_finds_what_lies_on_an_edge() {
    expect_near(&[at(0.0, 0.0), at(10.0, 0.0), at(10.0, 10.0), at(0.0, 10.0)], &[4], &[1],
        0.0, &[at(10.0, 5.0), at(5.0, 10.0), at(10.0, 10.0), at(10.001, 5.0), at(5.0, 5.0)],
        &[Some(0), Some(0), Some(0), None, Some(0)]);
}

#[test]
fn near_with_a_great_reach() {
    expect_near(&[at(0.0, 0.0), at(10.0, 0.0), at(10.0, 10.0), at(0.0, 10.0), at(20.0, 0.0), at(30.0, 0.0), at(30.0, 10.0), at(20.0, 10.0)], &[4, 8], &[1, 2],
        1e100, &[at(1e50, 0.0), at(-1e50, 5.0), at(16.0, 5.0), at(14.0, 5.0), at(15.0, 5.0)],
        &[Some(0), Some(0), Some(1), Some(0), Some(0)]);
}

#[test]
fn near_on_a_made_up_map_reach_0() {
    expect_near_map(&made_up_areas(41, 60, 4000, 60), 0.0, 141, 20000, 4000, 6470, 0xb637077ac0108e58);
}

#[test]
fn near_on_a_made_up_map_reach_3() {
    expect_near_map(&made_up_areas(41, 60, 4000, 60), 3.0, 141, 20000, 4000, 5080, 0xf7861bfec383352d);
}

#[test]
fn near_on_a_made_up_map_reach_40() {
    expect_near_map(&made_up_areas(41, 60, 4000, 60), 40.0, 141, 20000, 4000, 60, 0x3f19bde44206499d);
}

#[test]
fn near_on_a_made_up_map_reach_1000() {
    expect_near_map(&made_up_areas(41, 60, 4000, 60), 1000.0, 141, 2000, 4000, 0, 0x212da675261e0261);
}

#[test]
fn near_is_no_help_to_points_that_arent_finite() {
    let index = AreaIndex::build(&[at(-5.0, -5.0), at(5.0, -5.0), at(5.0, 5.0), at(-5.0, 5.0)], &[4], &[1]).unwrap();
    let (nan, far) = (f64::NAN, f64::INFINITY);
    let asked = [at(nan, 0.0), at(0.0, nan), at(far, 0.0), at(0.0, -far), at(6.0, 0.0)];
    assert_eq!(index.locate_near(&asked, 1e100, 1).unwrap(), [None, None, None, None, Some(0)]);
    assert_eq!(index.locate(&asked, 1).unwrap(), [None; 5]);
}

#[test]
fn near_with_a_wrong_reach_or_number_of_workers() {
    let index = AreaIndex::build(&[at(0.0, 0.0), at(1.0, 0.0), at(0.0, 1.0)], &[3], &[1]).unwrap();
    for (reach, workers, wanted) in [
        (f64::NAN, 1, IndexError::InvalidReach),
        (-1.0, 1, IndexError::InvalidReach),
        (f64::INFINITY, 1, IndexError::InvalidReach),
        (1.1e100, 1, IndexError::InvalidReach),
        (-1.0, 0, IndexError::InvalidWorkers),
        (1.0, 65, IndexError::InvalidWorkers),
    ] {
        assert_eq!(index.locate_near(&[], reach, workers).err(), Some(wanted));
    }
}

#[test]
fn near_with_nothing_around() {
    let empty = AreaIndex::build(&[], &[], &[]).unwrap();
    assert_eq!(empty.locate_near(&[at(0.0, 0.0)], 1e100, 2).unwrap(), [None]);
    assert!(empty.locate_near(&[], 1.0, 2).unwrap().is_empty());
}

#[test]
fn near_answers_for_a_large_map_in_reasonable_time() {
    let areas = made_up_areas(77, 20_000, 400_000, 20);
    let points = made_up_points(78, 250_000, 400_000, &areas.points);
    assert_eq!(areas.index().locate_near(&points, 50.0, 4).unwrap().len(), 250_000);
}
