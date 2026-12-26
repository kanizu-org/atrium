//! Small cases, worked out by hand. `packages/marrow/cover_tests.blood` has the same ones.

use marrow_cover::OverlapRule::{First, Largest, Smallest};
use marrow_cover::ProblemKind::{Gap, Overlap};
use marrow_cover::{
    CleanCover, CoverError, CoverOptions, CoverProblem, GridPoint, MAX_GAP, MAX_GRID, OverlapRule, Point2,
    ProblemKind, cover_check, cover_clean, to_grid,
};

type Ring = Vec<(i32, i32)>;

fn rect(x0: i32, y0: i32, x1: i32, y1: i32) -> Ring {
    vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
}

/// Areas in the form that the functions take.
fn flat(areas: &[Vec<Ring>]) -> (Vec<GridPoint>, Vec<usize>, Vec<usize>) {
    let (mut points, mut ring_ends, mut area_ends) = (vec![], vec![], vec![]);
    for area in areas {
        for ring in area {
            points.extend(ring.iter().map(|&(x, y)| GridPoint { x, y }));
            ring_ends.push(points.len());
        }
        area_ends.push(ring_ends.len());
    }
    (points, ring_ends, area_ends)
}

fn nested(clean: &CleanCover) -> Vec<Vec<Ring>> {
    let (mut point, mut ring) = (0, 0);
    let mut areas = vec![];
    for &area_end in &clean.area_ends {
        let mut rings = vec![];
        while ring < area_end {
            let end = clean.ring_ends[ring];
            rings.push(clean.points[point..end].iter().map(|p| (p.x, p.y)).collect());
            point = end;
            ring += 1;
        }
        areas.push(rings);
    }
    assert_eq!((point, ring), (clean.points.len(), clean.ring_ends.len()));
    areas
}

/// Cleans the areas, and checks that `cover_check` finds the same.
fn clean_once(areas: &[Vec<Ring>], max_gap: i64, overlaps: OverlapRule) -> (Vec<Vec<Ring>>, Vec<CoverProblem>) {
    let options = CoverOptions { max_gap, overlaps };
    let (points, ring_ends, area_ends) = flat(areas);
    let result = cover_clean(&points, &ring_ends, &area_ends, options).unwrap();
    let mut found = result.problems.clone();
    found.iter_mut().for_each(|problem| problem.given_to.clear());
    assert_eq!(cover_check(&points, &ring_ends, &area_ends, max_gap).unwrap(), found);

    (nested(&result), result.problems)
}

/// Cleans the areas, and checks that cleaning once more changes nothing.
fn clean(areas: &[Vec<Ring>], max_gap: i64, overlaps: OverlapRule) -> (Vec<Vec<Ring>>, Vec<CoverProblem>) {
    let (after, problems) = clean_once(areas, max_gap, overlaps);
    let kept: Vec<Vec<Ring>> = after.iter().filter(|area| !area.is_empty()).cloned().collect();
    assert_eq!(clean_once(&kept, max_gap, overlaps), (kept, vec![]));
    (after, problems)
}

fn problem(kind: ProblemKind, double_area: i64, at: (i32, i32), areas: &[usize], given_to: &[usize]) -> CoverProblem {
    let at = GridPoint { x: at.0, y: at.1 };
    CoverProblem { kind, areas: areas.to_vec(), double_area, at, given_to: given_to.to_vec() }
}

#[test]
fn neighbours_get_each_others_corners() {
    let right = vec![(10, 0), (20, 0), (20, 10), (10, 10), (10, 5)];
    let (areas, problems) = clean(&[vec![rect(0, 0, 10, 10)], vec![right.clone()]], 5, First);
    let left = vec![(0, 0), (10, 0), (10, 5), (10, 10), (0, 10)];
    let right = vec![(10, 0), (20, 0), (20, 10), (10, 10), (10, 5)];
    assert_eq!(areas, [vec![left], vec![right]]);
    assert_eq!(problems, []);
}

#[test]
fn what_fits_comes_back_the_same() {
    let areas = [vec![rect(0, 0, 10, 10)], vec![rect(10, 0, 20, 10)], vec![rect(50, 50, 60, 60)]];
    assert_eq!(clean(&areas, 5, First), (areas.to_vec(), vec![]));
}

#[test]
fn rings_are_turned_and_start_at_their_lowest_corner() {
    let (areas, _) = clean(&[vec![vec![(10, 10), (10, 0), (0, 0), (0, 10)]]], 0, First);
    assert_eq!(areas, [vec![rect(0, 0, 10, 10)]]);
}

#[test]
fn an_overlap_goes_to_the_first() {
    let (areas, problems) = clean(&[vec![rect(0, 0, 10, 10)], vec![rect(5, 5, 15, 15)]], 0, First);
    let first = vec![(0, 0), (10, 0), (10, 5), (10, 10), (5, 10), (0, 10)];
    let second = vec![(5, 10), (10, 10), (10, 5), (15, 5), (15, 15), (5, 15)];
    assert_eq!(areas, [vec![first], vec![second]]);
    assert_eq!(problems, [problem(Overlap, 50, (5, 5), &[0, 1], &[0])]);
}

#[test]
fn an_overlap_goes_to_the_smallest_or_the_largest() {
    let input = [vec![rect(0, 0, 20, 10)], vec![rect(5, 5, 15, 15)]];
    let (areas, problems) = clean(&input, 0, Smallest);
    let around = vec![(0, 0), (20, 0), (20, 10), (15, 10), (15, 5), (5, 5), (5, 10), (0, 10)];
    let whole = vec![(5, 5), (15, 5), (15, 10), (15, 15), (5, 15), (5, 10)];
    assert_eq!(areas, [vec![around], vec![whole]]);
    assert_eq!(problems, [problem(Overlap, 100, (5, 5), &[0, 1], &[1])]);

    let (areas, problems) = clean(&input, 0, Largest);
    let whole = vec![(0, 0), (20, 0), (20, 10), (15, 10), (5, 10), (0, 10)];
    assert_eq!(areas, [vec![whole], vec![vec![(5, 10), (15, 10), (15, 15), (5, 15)]]]);
    assert_eq!(problems, [problem(Overlap, 100, (5, 5), &[0, 1], &[0])]);
}

#[test]
fn equal_surfaces_go_by_number() {
    for rule in [Smallest, Largest] {
        let (_, problems) = clean(&[vec![rect(0, 0, 10, 10)], vec![rect(5, 5, 15, 15)]], 0, rule);
        assert_eq!(problems[0].given_to, [0]);
    }
}

#[test]
fn shops_stay_on_top_of_a_hall() {
    let mut areas = vec![vec![rect(0, 0, 30, 30)]];
    for x in [0, 10, 20] {
        areas.extend([0, 10, 20].map(|y| vec![rect(x + 1, y + 1, x + 9, y + 9)]));
    }
    let (after, problems) = clean(&areas, 0, Smallest);
    assert_eq!(after[1..], areas[1..]);
    assert_eq!(after[0].len(), 10);
    assert_eq!(after[0][0], rect(0, 0, 30, 30));
    assert_eq!(after[0][1], [(1, 1), (1, 9), (9, 9), (9, 1)]);
    assert_eq!(problems.len(), 9);
    assert_eq!(problems[1], problem(Overlap, 128, (1, 11), &[0, 2], &[2]));
}

#[test]
fn an_area_can_be_lost() {
    let input = [vec![rect(0, 0, 10, 10)], vec![rect(0, 0, 20, 10)], vec![rect(10, 0, 20, 10)]];
    let (areas, problems) = clean(&input, 0, Smallest);
    assert_eq!(areas, [input[0].clone(), vec![], input[2].clone()]);
    let first = problem(Overlap, 200, (0, 0), &[0, 1], &[0]);
    assert_eq!(problems, [first, problem(Overlap, 200, (10, 0), &[1, 2], &[2])]);
}

/// Two parcels whose shared border was drawn twice, up to 4 apart.
fn drawn_twice() -> [Vec<Ring>; 2] {
    let left = vec![(0, 0), (100, 0), (98, 50), (100, 100), (0, 100)];
    let right = vec![(100, 0), (200, 0), (200, 100), (100, 100), (102, 50)];
    [vec![left], vec![right]]
}

#[test]
fn a_thin_gap_is_given_away() {
    // It is cut from (98, 50) to (102, 50). All sides are as long, and the one from (98, 50) to
    // (100, 0) comes first. The left area has it. The next one is its own too.
    let (areas, problems) = clean(&drawn_twice(), 4, First);
    let left = vec![(0, 0), (100, 0), (102, 50), (100, 100), (0, 100)];
    assert_eq!(areas, [vec![left], drawn_twice()[1].clone()]);
    assert_eq!(problems, [problem(Gap, 400, (98, 50), &[0, 1], &[0])]);
}

#[test]
fn a_wider_gap_stays() {
    // The largest circle is 3.997 wide.
    assert_eq!(clean(&drawn_twice(), 3, First), (drawn_twice().to_vec(), vec![]));
}

#[test]
fn a_gap_may_be_just_as_wide_as_allowed() {
    let input = [vec![rect(0, 0, 200, 100), rect(50, 20, 60, 90)]];
    let (areas, problems) = clean(&input, 10, First);
    assert_eq!(areas, [vec![rect(0, 0, 200, 100)]]);
    assert_eq!(problems, [problem(Gap, 1400, (50, 20), &[0], &[0])]);
    let (areas, problems) = clean(&input, 9, First);
    assert_eq!(areas, [vec![rect(0, 0, 200, 100), vec![(50, 20), (50, 90), (60, 90), (60, 20)]]]);
    assert_eq!(problems, []);
}

#[test]
fn a_long_gap_goes_to_the_long_side_along_it() {
    let upper = |x: i32, from: i32, to: i32| vec![vec![(x, from), (x + 100, to), (x + 100, 100), (x, 100)]];
    let below = vec![rect(0, 0, 400, 50)];
    let input = [below, upper(0, 50, 52), upper(100, 52, 52), upper(200, 52, 52), upper(300, 52, 50)];
    let (areas, problems) = clean(&input, 5, First);
    let below = vec![(0, 0), (400, 0), (400, 50), (300, 52), (200, 52), (100, 52), (0, 50)];
    assert_eq!(areas[0], [below]);
    assert_eq!(areas[1..], input[1..]);
    assert_eq!(problems, [problem(Gap, 1200, (0, 50), &[0, 1, 2, 3, 4], &[0])]);
}

#[test]
fn a_long_gap_is_shared_out_along_it() {
    // Two parcels below, two above, and one at each end. Each half of the gap has its corners on
    // a circle, so it is cut from its lowest corner. No part of it is closer to one side than to
    // the other, and the lower one comes first.
    let input = [
        vec![rect(0, 0, 100, 50)],
        vec![rect(100, 0, 200, 50)],
        vec![rect(0, 52, 100, 102)],
        vec![rect(100, 52, 200, 102)],
        vec![rect(-10, 0, 0, 102)],
        vec![rect(200, 0, 210, 102)],
    ];
    let (areas, problems) = clean(&input, 5, First);
    assert_eq!(areas[0], [[(0, 0), (100, 0), (100, 50), (100, 52), (0, 52), (0, 50)]]);
    assert_eq!(areas[1], [[(100, 0), (200, 0), (200, 50), (200, 52), (100, 52), (100, 50)]]);
    assert_eq!(areas[2..4], input[2..4]);
    assert_eq!(areas[4], [[(-10, 0), (0, 0), (0, 50), (0, 52), (0, 102), (-10, 102)]]);
    assert_eq!(problems, [problem(Gap, 800, (0, 50), &[0, 1, 2, 3, 4, 5], &[0, 1])]);
}

#[test]
fn a_gap_may_touch_itself() {
    // The gap runs around the second area, except in the corner (30, 30).
    let inner = vec![(12, 12), (28, 12), (30, 30), (12, 28)];
    let input = [vec![rect(0, 0, 40, 40), rect(10, 10, 30, 30)], vec![inner.clone()]];
    let (areas, problems) = clean(&input, 10, First);
    let hole = vec![(12, 12), (12, 28), (30, 30), (28, 12)];
    assert_eq!(areas, [vec![rect(0, 0, 40, 40), hole], vec![inner]]);
    assert_eq!(problems, [problem(Gap, 224, (10, 10), &[0, 1], &[0])]);
}

#[test]
fn a_lake_keeps_its_island() {
    let hole = vec![(20, 20), (20, 80), (80, 80), (80, 20)];
    let input = [vec![rect(0, 0, 100, 100), hole], vec![rect(40, 40, 60, 60)]];
    assert_eq!(clean(&input, 10, First), (input.to_vec(), vec![]));
    let (_, problems) = clean(&input, 100, First);
    assert_eq!(problems[0].double_area, 6400);
    assert_eq!(problems[0].areas, [0, 1]);
}

#[test]
fn a_ring_may_cross_itself() {
    let (areas, problems) = clean(&[vec![vec![(0, 0), (10, 10), (10, 0), (0, 10)]]], 0, First);
    assert_eq!(areas, [[[(0, 0), (5, 5), (0, 10)], [(5, 5), (10, 0), (10, 10)]]]);
    assert_eq!(problems, []);
}

#[test]
fn rings_touch_in_corners_only() {
    let (areas, _) = clean(&[vec![rect(0, 0, 10, 10), rect(10, 10, 20, 20)]], 0, First);
    assert_eq!(areas, [vec![rect(0, 0, 10, 10), rect(10, 10, 20, 20)]]);
    // A hole in a corner of its outline comes before it, going by their second corners.
    let hole = vec![(0, 0), (2, 6), (6, 2)];
    let (areas, _) = clean(&[vec![rect(0, 0, 10, 10), hole.clone()]], 0, First);
    assert_eq!(areas, [vec![hole, rect(0, 0, 10, 10)]]);
}

#[test]
fn doubled_borders_are_none() {
    // The same ring twice, a flat ring, and a square with a spike.
    let spiked = vec![(0, 0), (10, 0), (15, 0), (10, 0), (10, 10), (0, 10)];
    let input = [
        vec![rect(0, 0, 10, 10), rect(0, 0, 10, 10)],
        vec![vec![(3, 3), (7, 3), (5, 3)]],
        vec![spiked],
        vec![vec![(4, 4); 3]],
    ];
    let (areas, problems) = clean(&input, 5, First);
    assert_eq!(areas, [vec![], vec![], vec![rect(0, 0, 10, 10)], vec![]]);
    assert_eq!(problems, []);
}

#[test]
fn crossings_move_to_the_nearest_node() {
    // Halves go up: the crossing at (0.5, 0.5) goes to (1, 1), and takes both edges along.
    let (areas, _) = clean(&[vec![vec![(0, 0), (1, 1), (1, 0), (0, 1)]]], 0, First);
    assert_eq!(areas, [[[(0, 0), (1, 1), (0, 1)]]]);
}

#[test]
fn a_part_of_an_edge_stays_beside_a_node() {
    // The long edge passes the pixels of (0, 1) and (1, 0), but not that of (1, 1). The part
    // between those two does, and stays. The same edge of the small area goes there and gets flat.
    let input = [vec![vec![(-3, 2), (3, -1), (3, 5)]], vec![vec![(0, 1), (1, 0), (1, 1)]]];
    let (areas, problems) = clean_once(&input, 0, First);
    assert_eq!(areas, [vec![vec![(-3, 2), (0, 1), (1, 0), (3, -1), (3, 5)]], vec![]]);
    assert_eq!(problems, []);
}

#[test]
fn coordinates_may_reach_the_limits() {
    let m = MAX_GRID;
    let input = [vec![rect(-m, -m, m, m)], vec![vec![(-m, -m), (m, -m), (m, m)]]];
    let (areas, problems) = clean(&input, MAX_GAP, Smallest);
    assert_eq!(areas, [[[(-m, -m), (m, m), (-m, m)]], [[(-m, -m), (m, -m), (m, m)]]]);
    assert_eq!(problems, [problem(Overlap, 1_000_000_000_000_000_000, (-m, -m), &[0, 1], &[1])]);
}

#[test]
fn the_order_does_not_matter_by_surface() {
    let input = [vec![rect(0, 0, 10, 10)], vec![rect(5, 5, 12, 12)], vec![rect(8, 0, 20, 9)]];
    let (areas, _) = clean(&input, 3, Smallest);
    let [a, b, c] = input;
    let (turned, _) = clean(&[c, a, b], 3, Smallest);
    assert_eq!(turned, [areas[2].clone(), areas[0].clone(), areas[1].clone()]);
}

#[test]
fn problems_come_from_left_to_right() {
    let input = [
        vec![rect(0, 0, 100, 10)],
        vec![rect(50, 5, 60, 8)],
        vec![rect(20, 2, 30, 6), rect(20, 7, 30, 9)],
    ];
    let at: Vec<_> = clean(&input, 0, First).1.iter().map(|p| (p.at.x, p.at.y)).collect();
    assert_eq!(at, [(20, 2), (20, 7), (50, 5)]);
}

#[test]
fn nothing_gives_nothing() {
    assert_eq!(clean(&[], 0, First), (vec![], vec![]));
}

fn check(points: &[(i32, i32)], ring_ends: &[usize], area_ends: &[usize], max_gap: i64) -> Option<CoverError> {
    let points: Vec<GridPoint> = points.iter().map(|&(x, y)| GridPoint { x, y }).collect();
    let options = CoverOptions { max_gap, overlaps: First };
    let error = cover_check(&points, ring_ends, area_ends, max_gap).err();
    assert_eq!(cover_clean(&points, ring_ends, area_ends, options).err(), error);
    error
}

#[test]
fn bad_input_is_an_error() {
    use CoverError::{CoordinateOutOfRange, InvalidOption, InvalidRings};
    let three = [(0, 0), (5, 0), (0, 5)];
    assert_eq!(check(&three, &[3], &[1], MAX_GAP), None);
    for (ring_ends, area_ends) in [
        (&[2][..], &[1][..]),
        (&[4], &[1]),
        (&[], &[]),
        (&[3], &[]),
        (&[3], &[2]),
        (&[3], &[1, 1]),
        (&[3, 3], &[2]),
        (&[3, 2], &[2]),
    ] {
        assert_eq!(check(&three, ring_ends, area_ends, 0), Some(InvalidRings));
    }
    assert_eq!(check(&three, &[3], &[1], -1), Some(InvalidOption));
    assert_eq!(check(&three, &[3], &[1], MAX_GAP + 1), Some(InvalidOption));
    // The first one in the list of errors is the answer.
    let far = [(0, 0), (MAX_GRID + 1, 0), (0, i32::MIN)];
    assert_eq!(check(&far, &[3], &[1], -1), Some(CoordinateOutOfRange));
    assert_eq!(check(&far, &[2], &[1], -1), Some(InvalidRings));
}

#[test]
fn floats_go_to_the_nearest_step() {
    use CoverError::{CoordinateOutOfRange, InvalidOption};
    let grid = |x: f64, y: f64, cell: f64| {
        to_grid(&[Point2 { x, y }], Point2 { x: 100.0, y: -4.0 }, cell).map(|p| (p[0].x, p[0].y))
    };
    assert_eq!(grid(101.0, -4.75, 0.5), Ok((2, -1)));
    assert_eq!(grid(100.25, -3.0, 0.5), Ok((1, 2)));
    assert_eq!(grid(500_000_100.0, 0.0, 1.0), Ok((MAX_GRID, 4)));
    assert_eq!(grid(500_000_101.0, 0.0, 1.0), Err(CoordinateOutOfRange));
    assert_eq!(grid(0.0, f64::NAN, 1.0), Err(CoordinateOutOfRange));
    assert_eq!(grid(0.0, f64::NAN, 0.0), Err(CoordinateOutOfRange));
    for cell in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert_eq!(grid(100.0, 0.0, cell), Err(InvalidOption));
    }
    let nowhere = Point2 { x: f64::INFINITY, y: 0.0 };
    assert_eq!(to_grid(&[], nowhere, 1.0), Err(InvalidOption));
}
