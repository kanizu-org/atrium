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

#[test]
fn a_square_with_a_hole() {
    expect(&[at(0.0, 0.0), at(10.0, 0.0), at(10.0, 10.0), at(0.0, 10.0), at(4.0, 4.0), at(6.0, 4.0), at(6.0, 6.0), at(4.0, 6.0)], &[4, 8], &[2],
        &[at(1.0, 1.0), at(5.0, 5.0), at(5.0, 3.0), at(5.0, 7.0), at(11.0, 5.0), at(-1.0, 5.0), at(5.0, 11.0), at(5.0, -1.0), at(3.0, 5.0), at(7.0, 5.0)],
        &[Some(0), None, Some(0), Some(0), None, None, None, None, Some(0), Some(0)]);
}

#[test]
fn corners_and_edges_follow_the_rule() {
    expect(&[at(0.0, 0.0), at(10.0, 0.0), at(10.0, 10.0), at(0.0, 10.0)], &[4], &[1],
        &[at(0.0, 0.0), at(10.0, 0.0), at(10.0, 10.0), at(0.0, 10.0), at(0.0, 5.0), at(10.0, 5.0), at(5.0, 0.0), at(5.0, 10.0)],
        &[Some(0), None, None, None, Some(0), None, Some(0), None]);
}

#[test]
fn which_way_a_ring_turns_doesnt_matter() {
    expect(&[at(0.0, 0.0), at(0.0, 10.0), at(10.0, 10.0), at(10.0, 0.0), at(4.0, 4.0), at(6.0, 4.0), at(6.0, 6.0), at(4.0, 6.0), at(20.0, 0.0), at(30.0, 0.0), at(30.0, 10.0), at(20.0, 10.0), at(24.0, 4.0), at(26.0, 4.0), at(26.0, 6.0), at(24.0, 6.0)], &[4, 8, 12, 16], &[2, 4],
        &[at(1.0, 1.0), at(5.0, 5.0), at(21.0, 1.0), at(25.0, 5.0)],
        &[Some(0), None, Some(1), None]);
}

#[test]
fn a_hole_may_come_before_its_outline() {
    expect(&[at(4.0, 4.0), at(6.0, 4.0), at(6.0, 6.0), at(4.0, 6.0), at(0.0, 0.0), at(10.0, 0.0), at(10.0, 10.0), at(0.0, 10.0)], &[4, 8], &[2],
        &[at(1.0, 1.0), at(5.0, 5.0), at(4.0, 4.0), at(6.0, 6.0)],
        &[Some(0), None, None, Some(0)]);
}

#[test]
fn one_area_with_two_outlines_and_an_island_in_a_hole() {
    expect(&[at(0.0, 0.0), at(10.0, 0.0), at(10.0, 10.0), at(0.0, 10.0), at(2.0, 2.0), at(8.0, 2.0), at(8.0, 8.0), at(2.0, 8.0), at(4.0, 4.0), at(6.0, 4.0), at(6.0, 6.0), at(4.0, 6.0), at(20.0, 0.0), at(22.0, 0.0), at(22.0, 10.0)], &[4, 8, 12, 15], &[4],
        &[at(1.0, 1.0), at(3.0, 3.0), at(5.0, 5.0), at(21.5, 1.0), at(20.5, 5.0), at(15.0, 5.0)],
        &[Some(0), None, Some(0), Some(0), None, None]);
}

#[test]
fn the_lowest_number_wins_where_areas_overlap() {
    expect(&[at(5.0, 0.0), at(15.0, 0.0), at(15.0, 10.0), at(5.0, 10.0), at(0.0, 0.0), at(20.0, 0.0), at(20.0, 20.0), at(0.0, 20.0), at(5.0, 0.0), at(15.0, 0.0), at(15.0, 10.0), at(5.0, 10.0), at(-5.0, -5.0), at(50.0, -5.0), at(50.0, 50.0), at(-5.0, 50.0)], &[4, 8, 12, 16], &[1, 2, 3, 4],
        &[at(6.0, 1.0), at(1.0, 1.0), at(6.0, 15.0), at(30.0, 30.0), at(60.0, 0.0)],
        &[Some(0), Some(1), Some(1), Some(3), None]);
}

#[test]
fn a_spike_with_level_edges_and_a_corner_on_the_ray() {
    expect(&[at(0.0, 0.0), at(4.0, 2.0), at(8.0, 0.0), at(8.0, 4.0), at(6.0, 4.0), at(6.0, 2.0), at(5.0, 4.0), at(0.0, 4.0)], &[8], &[1],
        &[at(1.0, 2.0), at(4.5, 2.0), at(5.9, 2.0), at(7.0, 2.0), at(5.0, 3.0), at(5.6, 3.0), at(3.0, 1.0), at(7.0, 4.0), at(2.0, 4.0), at(-1.0, 2.0), at(-1.0, 4.0), at(-1.0, 0.0)],
        &[Some(0), Some(0), Some(0), Some(0), Some(0), None, None, None, None, None, None, None]);
}

#[test]
fn a_ring_that_repeats_its_first_corner_and_one_without_any_surface() {
    expect(&[at(0.0, 0.0), at(10.0, 0.0), at(10.0, 10.0), at(0.0, 0.0), at(0.0, 20.0), at(10.0, 20.0), at(5.0, 20.0), at(7.0, 7.0), at(7.0, 7.0), at(7.0, 7.0)], &[4, 7, 10], &[1, 2, 3],
        &[at(9.0, 1.0), at(1.0, 9.0), at(5.0, 20.0), at(7.0, 7.0), at(8.0, 7.0)],
        &[Some(0), None, None, Some(0), Some(0)]);
}

#[test]
fn rounding_can_put_a_crossing_to_the_right_of_both_corners_of_its_edge() {
    expect(&[at(-3.0, -6.65), at(1.2, 2.35), at(-20.0, 0.0)], &[3], &[1],
        &[at(1.2, 2.3499999999999996), at(1.2, 2.35), at(0.0, 0.0)],
        &[Some(0), None, Some(0)]);
}

#[test]
fn rounding_can_put_a_crossing_to_the_left_of_both_corners_of_its_edge() {
    expect(&[at(8.58, -3.753), at(-2.2, 1.72), at(20.0, 0.0)], &[3], &[1],
        &[at(-2.200000000000001, 1.7199999999999998), at(-2.2, 1.72), at(8.0, 0.0)],
        &[Some(0), None, Some(0)]);
}

#[test]
fn coordinates_up_to_the_limit() {
    expect(&[at(-1e100, -1e100), at(1e100, -1e100), at(1e100, 1e100), at(-1e100, 1e100)], &[4], &[1],
        &[at(0.0, 0.0), at(9e99, 9e99), at(1.1e100, 0.0), at(0.0, -1.1e100), at(1e300, 1e300)],
        &[Some(0), Some(0), None, None, None]);
}

#[test]
fn many_small_areas() {
    expect_map(&made_up_areas(11, 3000, 60000, 60), 111, 100000, 60000, 73367, 0xa2e06f009bdd2632);
}

#[test]
fn few_areas_that_overlap_a_lot() {
    expect_map(&made_up_areas(12, 40, 4000, 400), 112, 20000, 4000, 101, 0x3e83db61de0e7de4);
}

#[test]
fn one_area() {
    expect_map(&made_up_areas(13, 1, 100, 200), 113, 5000, 100, 3538, 0xc4d16fc4df6ec495);
}

#[test]
fn on_a_map_without_gaps_exactly_one_area_holds_each_point() {
    let mut r = Random(21);
    let side = 24;
    let mut corners = Vec::new();
    for j in 0..=side {
        for i in 0..=side {
            let x = 100.0 * i as f64 + r.below(4096) as f64 / 64.0 + 0.1;
            let y = 100.0 * j as f64 + r.below(4096) as f64 / 64.0 + 0.7;
            corners.push(at(x, y));
        }
    }
    // The same areas in both orders. They must agree on who holds what.
    let (mut areas, mut back) = (Areas::default(), Areas::default());
    for j in 0..side {
        for i in 0..side {
            let a = j * (side + 1) + i;
            let [a, b, c, d] = [a, a + 1, a + side + 2, a + side + 1].map(|k| corners[k]);
            areas.triangle([a, b, c]);
            areas.triangle([a, c, d]);
        }
    }
    for triangle in areas.points.chunks(3).rev() {
        back.triangle([triangle[2], triangle[1], triangle[0]]);
    }
    let world = side as u64 * 800;
    expect_map(&areas, 21 + 100, 20000, world, 646, 0x3e2683f29f15d1af);
    let asked = made_up_points(21 + 100, 20000, world, &areas.points);
    let found = back.index().locate(&asked, 2).unwrap();
    assert_eq!(found.iter().filter(|answer| answer.is_none()).count(), 646);
}

#[test]
fn queries_that_arent_finite_are_in_no_area() {
    let index = AreaIndex::build(&[at(-5.0, -5.0), at(5.0, -5.0), at(5.0, 5.0), at(-5.0, 5.0)], &[4], &[1]).unwrap();
    let (nan, far) = (f64::NAN, f64::INFINITY);
    let asked = [at(nan, 0.0), at(0.0, nan), at(far, 0.0), at(-far, 0.0), at(0.0, far), at(0.0, -far), at(0.0, 0.0)];
    assert_eq!(index.locate(&asked, 1).unwrap(), [None, None, None, None, None, None, Some(0)]);
}

#[test]
fn nothing_in_nothing_out() {
    let empty = AreaIndex::build(&[], &[], &[]).unwrap();
    let one = AreaIndex::build(&[at(0.0, 0.0), at(1.0, 0.0), at(0.0, 1.0)], &[3], &[1]).unwrap();
    assert!(empty.locate(&[], 1).unwrap().is_empty());
    assert_eq!(empty.locate(&[at(0.0, 0.0), at(1.0, 1.0)], 4).unwrap(), [None, None]);
    assert!(one.locate(&[], 4).unwrap().is_empty());
    assert_eq!(one.locate(&[at(0.25, 0.25)], 64).unwrap(), [Some(0)]);
    assert!(BoxIndex::build(&[]).unwrap().search(bx(0.0, 0.0, 1.0, 1.0)).is_empty());
}

#[test]
fn a_wrong_number_of_workers() {
    let index = AreaIndex::build(&[at(0.0, 0.0), at(1.0, 0.0), at(0.0, 1.0)], &[3], &[1]).unwrap();
    for workers in [0, 65, usize::MAX] {
        assert_eq!(index.locate(&[], workers).err(), Some(IndexError::InvalidWorkers));
    }
}

#[test]
fn lists_of_rings_and_areas_that_dont_fit() {
    let four = &[at(0.0, 0.0), at(1.0, 0.0), at(1.0, 1.0), at(0.0, 1.0)];
    let six = &[at(0.0, 0.0), at(1.0, 0.0), at(1.0, 1.0), at(0.0, 1.0), at(2.0, 2.0), at(3.0, 2.0)];
    let wrong = Some(IndexError::InvalidRings);
    assert_eq!(area_error(four, &[3], &[1]), wrong);
    assert_eq!(area_error(four, &[5], &[1]), wrong);
    assert_eq!(area_error(four, &[], &[]), wrong);
    assert_eq!(area_error(four, &[4], &[]), wrong);
    assert_eq!(area_error(four, &[4], &[2]), wrong);
    assert_eq!(area_error(four, &[4], &[0, 1]), wrong);
    assert_eq!(area_error(four, &[4], &[1, 1]), wrong);
    assert_eq!(area_error(four, &[2, 4], &[1]), wrong);
    assert_eq!(area_error(four, &[2, 4], &[2]), wrong);
    assert_eq!(area_error(four, &[0, 4], &[2]), wrong);
    assert_eq!(area_error(six, &[6, 3], &[2]), wrong);
    assert_eq!(area_error(six, &[3, 6], &[2, 1]), wrong);
    assert_eq!(area_error(six, &[usize::MAX, 6], &[2]), wrong);
    assert_eq!(area_error(&[], &[], &[1]), wrong);
    assert_eq!(area_error(&[], &[0], &[1]), wrong);
    assert_eq!(area_error(&[at(f64::NAN, 0.0)], &[1], &[1]), wrong);
    assert_eq!(area_error(six, &[3, 6], &[2]), None);
}

#[test]
fn corners_that_are_too_far_away_or_not_a_number() {
    for bad in [f64::NAN, f64::INFINITY, -f64::INFINITY, 1.1e100, -1.1e100] {
        for place in 0..3 {
            for spot in [at(0.0, bad), at(bad, 0.0)] {
                let mut points = [at(0.0, 0.0), at(1.0, 0.0), at(0.0, 1.0)];
                points[place] = spot;
                assert_eq!(area_error(&points, &[3], &[1]), Some(IndexError::InvalidCoordinate));
            }
        }
    }
    assert_eq!(area_error(&[at(1e100, 0.0), at(-1e100, 0.0), at(0.0, -1e100)], &[3], &[1]), None);
}

#[test]
fn boxes_that_arent_right() {
    let (nan, far) = (f64::NAN, f64::INFINITY);
    let wrong = Some(IndexError::InvalidBox);
    for bad in [nan, far, -far] {
        assert_eq!(box_error(bx(bad, 0.0, 1.0, 1.0)), wrong);
        assert_eq!(box_error(bx(0.0, bad, 1.0, 1.0)), wrong);
        assert_eq!(box_error(bx(0.0, 0.0, bad, 1.0)), wrong);
        assert_eq!(box_error(bx(0.0, 0.0, 1.0, bad)), wrong);
    }
    assert_eq!(box_error(bx(1.0, 0.0, 0.5, 1.0)), wrong);
    assert_eq!(box_error(bx(0.0, 1.0, 1.0, 0.5)), wrong);
    assert_eq!(box_error(bx(1.0, 1.0, 1.0, 1.0)), None);
    // Searching with one finds nothing.
    let index = BoxIndex::build(&[bx(0.0, 0.0, 10.0, 10.0)]).unwrap();
    assert!(index.search(bx(nan, 0.0, 1.0, 1.0)).is_empty());
    assert!(index.search(bx(0.0, 0.0, far, 1.0)).is_empty());
    assert!(index.search(bx(2.0, 1.0, 1.0, 2.0)).is_empty());
    assert!(index.search(bx(1.0, 2.0, 2.0, 1.0)).is_empty());
}

#[test]
fn boxes_that_touch_count() {
    let boxes = [bx(0.0, 0.0, 1.0, 1.0), bx(1.0, 1.0, 2.0, 2.0), bx(3.0, 0.0, 3.0, 5.0), bx(1.0, 1.0, 1.0, 1.0)];
    let index = BoxIndex::build(&boxes).unwrap();
    assert_eq!(index.search(bx(1.0, 1.0, 1.0, 1.0)), [0, 1, 3]);
    assert_eq!(index.search(bx(2.0, 2.0, 3.0, 2.0)), [1, 2]);
    assert!(index.search(bx(2.5, 0.0, 2.9, 9.0)).is_empty());
    assert_eq!(index.search(bx(-9.0, -9.0, 9.0, 9.0)), [0, 1, 2, 3]);
    assert_eq!(index.search(bx(0.2, 0.2, 0.3, 0.3)), [0]);
    assert_eq!(index.search(bx(0.0, 5.0, 9.0, 6.0)), [2]);
    assert!(index.search(bx(0.0, 5.1, 9.0, 6.0)).is_empty());
}

#[test]
fn a_great_many_equal_boxes_and_the_largest_there_are() {
    let index = BoxIndex::build(&vec![bx(3.0, 4.0, 5.0, 6.0); 100_000]).unwrap();
    assert_eq!(index.search(bx(5.0, 6.0, 7.0, 7.0)).len(), 100_000);
    assert!(index.search(bx(5.5, 6.0, 7.0, 7.0)).is_empty());
    let most = f64::MAX;
    let huge = [bx(-most, -most, most, most), bx(most, most, most, most), bx(-most, 0.0, -most, 0.0)];
    let huge = BoxIndex::build(&huge).unwrap();
    assert_eq!(huge.search(bx(0.0, 0.0, 0.0, 0.0)), [0]);
    assert_eq!(huge.search(bx(0.0, 0.0, most, most)), [0, 1]);
}

fn made_up_boxes(seed: u64, count: usize, world: u64) -> Vec<Box2> {
    let mut r = Random(seed);
    let mut boxes: Vec<Box2> = Vec::new();
    for i in 0..count {
        let x = r.below(world) as f64 / 4.0;
        let y = r.below(world) as f64 / 4.0;
        let w = if i % 5 == 0 { 0.0 } else { r.below(200) as f64 / 4.0 };
        let h = if i % 97 == 0 {
            r.below(world) as f64 / 8.0
        } else if i % 7 == 0 {
            0.0
        } else {
            r.below(200) as f64 / 4.0
        };
        boxes.push(if i % 11 == 10 { boxes[i - 10] } else { bx(x, y, x + w, y + h) });
    }
    boxes
}

#[test]
fn searches_among_thousands_of_boxes() {
    let index = BoxIndex::build(&made_up_boxes(31, 5000, 20000)).unwrap();
    let (mut total, mut digest) = (0, 0xCBF29CE484222325);
    for window in made_up_boxes(31 + 100, 400, 20000) {
        let found = index.search(window);
        total += found.len();
        add_to_digest(&mut digest, found.len() as u64);
        for id in found {
            add_to_digest(&mut digest, id as u64);
        }
    }
    assert_eq!(total, 236);
    assert_eq!(digest, 0x9906294293c33029);
}

#[test]
fn a_large_map_answers_in_reasonable_time() {
    // Looking at every area for every point would take 5 billion tries.
    let areas = made_up_areas(77, 20_000, 400_000, 20);
    let points = made_up_points(78, 250_000, 400_000, &areas.points);
    assert_eq!(areas.index().locate(&points, 4).unwrap().len(), 250_000);
}
