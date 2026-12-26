// Written by compare/mesh/cases.py. Change that file, not this one.
use std::collections::{HashMap, HashSet};

use fibrin_mesh::*;

fn at(x: i32, y: i32) -> GridPoint {
    GridPoint { x, y }
}

/// SplitMix64.
struct Random(u64);

impl Random {
    fn below(&mut self, n: u64) -> i64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) % n) as i64
    }
}

type Shape = (Vec<GridPoint>, Vec<usize>);

fn wide(x: i64, y: i64) -> GridPoint {
    at(x.try_into().unwrap(), y.try_into().unwrap())
}

/// Two ragged lines from left to right, one above and one below.
fn ragged_strip(seed: u64, teeth: i64, step: i64, high: u64) -> Shape {
    let mut r = Random(seed);
    let left = -(teeth * step) / 2;
    let mut points = Vec::new();
    for i in 0..teeth {
        let x = left + i * step + r.below(step as u64);
        points.push(wide(x, -1 - r.below(high)));
    }
    let mut top = Vec::new();
    for i in 0..teeth {
        let x = left + i * step + r.below(step as u64);
        top.push(wide(x, 1 + r.below(high)));
    }
    points.extend(top.iter().rev());
    let ends = vec![points.len()];
    (points, ends)
}

/// A square plate with side x side rectangular holes. `loose` = 1 puts them in a strict grid.
fn plate(seed: u64, side: i64, cell: i64, loose: i64) -> Shape {
    let mut r = Random(seed);
    let half = side * cell / 2;
    let far = half + 1;
    let mut points = vec![wide(-far, -far), wide(far, -far), wide(far, far), wide(-far, far)];
    let mut ends = vec![4];
    let mut some = || r.below(loose as u64);
    for j in 0..side {
        for i in 0..side {
            let x = i * cell - half + 1 + some();
            let y = j * cell - half + 1 + some();
            let w = cell - loose - 2 - some();
            let h = cell - loose - 2 - some();
            points.extend([wide(x, y), wide(x + w, y), wide(x + w, y + h), wide(x, y + h)]);
            ends.push(points.len());
        }
    }
    (points, ends)
}

/// One long corridor, rolled up. Many corners share a line or a circle.
fn spiral(turns: i64, gap: i64) -> Shape {
    let size = 4 * turns * gap;
    let (mut points, mut inner) = (Vec::new(), Vec::new());
    for k in 0..turns {
        let a = 2 * k * gap;
        let b = size + 2 * gap - a;
        points.extend([wide(if k == 0 { a } else { a - 2 * gap }, a), wide(b, a), wide(b, b), wide(a, b)]);
        inner.push(wide(if k == 0 { a + gap } else { a - gap }, a + gap));
        inner.extend([wide(b - gap, a + gap), wide(b - gap, b - gap), wide(a + gap, b - gap)]);
    }
    points.extend(inner.iter().rev());
    let ends = vec![points.len()];
    (points, ends)
}

fn twice_turn(a: GridPoint, b: GridPoint, c: GridPoint) -> i64 {
    let d = |p: GridPoint, q: GridPoint| (i64::from(p.x) - i64::from(q.x), i64::from(p.y) - i64::from(q.y));
    let ((ux, uy), (vx, vy)) = (d(b, a), d(c, a));
    ux * vy - uy * vx
}

fn lies_in_circle(a: GridPoint, b: GridPoint, c: GridPoint, d: GridPoint) -> bool {
    let from = |p: GridPoint| (i128::from(p.x) - i128::from(d.x), i128::from(p.y) - i128::from(d.y));
    let ((ax, ay), (bx, by), (cx, cy)) = (from(a), from(b), from(c));
    (ax * ax + ay * ay) * (bx * cy - by * cx)
        + (bx * bx + by * by) * (cx * ay - cy * ax)
        + (cx * cx + cy * cy) * (ax * by - ay * bx)
        > 0
}

/// Twice the area of the outline without its holes.
fn twice_area(points: &[GridPoint], ends: &[usize]) -> i64 {
    let (mut total, mut start) = (0, 0);
    for &end in ends {
        let ring = &points[start..end];
        let size = ring.windows(2).map(|pair| twice_turn(ring[0], pair[0], pair[1])).sum::<i64>().abs();
        total += if start == 0 { size } else { -size };
        start = end;
    }
    total
}

/// The first rule of SPEC.md that the triangles break, or an empty text.
fn broken_rule(points: &[GridPoint], ends: &[usize], triangles: &[Triangle]) -> String {
    // Each point beyond the rings lies inside and adds two triangles.
    let corners = ends[ends.len() - 1];
    if triangles.len() + 2 != corners + 2 * (points.len() - corners + ends.len() - 1) {
        return format!("there are {} triangles", triangles.len());
    }
    // The far corner of each side.
    let mut sides = HashMap::with_capacity(3 * triangles.len());
    let mut area = 0;
    for t in triangles {
        if [t.a, t.b, t.c].iter().any(|&k| k >= points.len()) {
            return "a corner that isn't there".into();
        }
        let twice = twice_turn(points[t.a], points[t.b], points[t.c]);
        if twice <= 0 {
            return format!("a triangle that is flat or turns right: {t:?}");
        }
        area += twice;
        for (a, b, c) in [(t.a, t.b, t.c), (t.b, t.c, t.a), (t.c, t.a, t.b)] {
            if sides.insert((a, b), c).is_some() {
                return format!("two triangles on the same side of {a} {b}");
            }
        }
    }
    if area != twice_area(points, ends) {
        return "the area is wrong".into();
    }
    let mut kept = HashSet::with_capacity(points.len());
    let mut start = 0;
    for &end in ends {
        for i in start..end {
            let next = if i + 1 == end { start } else { i + 1 };
            if sides.contains_key(&(i, next)) == sides.contains_key(&(next, i)) {
                return format!("the edge {i} {next} isn't kept");
            }
            kept.extend([(i, next), (next, i)]);
        }
        start = end;
    }
    for (&(a, b), &c) in &sides {
        if kept.contains(&(a, b)) {
            continue;
        }
        let Some(&d) = sides.get(&(b, a)) else {
            return format!("nothing beyond {a} {b}");
        };
        if lies_in_circle(points[a], points[b], points[c], points[d]) {
            return format!("corner {d} is in the circle of {a} {b} {c}");
        }
    }
    String::new()
}

fn expect_mesh(points: &[GridPoint], ends: &[usize]) {
    let triangles = triangulate(points, ends).unwrap();
    assert_eq!(broken_rule(points, ends, &triangles), "");
}

fn expect_error(points: &[GridPoint], ends: &[usize], wanted: MeshError) {
    assert_eq!(triangulate(points, ends).err(), Some(wanted), "{points:?} {ends:?}");
}

#[test]
fn one_triangle() {
    expect_mesh(&[at(0, 0), at(4, 0), at(0, 3)], &[3]);
    expect_mesh(&[at(0, 0), at(0, 3), at(4, 0)], &[3]);
}

#[test]
fn a_square_and_a_long_rectangle() {
    expect_mesh(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10)], &[4]);
    expect_mesh(&[at(0, 0), at(1000, 0), at(1000, 1), at(0, 1)], &[4]);
}

#[test]
fn an_l_and_a_u_that_turn_either_way() {
    expect_mesh(&[at(0, 0), at(20, 0), at(20, 10), at(10, 10), at(10, 30), at(0, 30)], &[6]);
    expect_mesh(&[at(0, 30), at(10, 30), at(10, 10), at(20, 10), at(20, 0), at(0, 0)], &[6]);
    expect_mesh(&[at(0, 0), at(30, 0), at(30, 40), at(20, 40), at(20, 10), at(10, 10), at(10, 40), at(0, 40)], &[8]);
}

#[test]
fn corners_in_a_row_on_straight_edges() {
    expect_mesh(&[at(0, 0), at(1, 0), at(2, 0), at(5, 0), at(9, 0), at(10, 0), at(10, 5), at(10, 10), at(3, 10), at(0, 10), at(0, 1)], &[11]);
    expect_mesh(&[at(0, 0), at(1, 0), at(2, 0), at(3, 0), at(2, 1)], &[5]);
    expect_mesh(&[at(0, 0), at(1, 1), at(2, 2), at(3, 3), at(3, 0)], &[5]);
}

#[test]
fn the_edges_win_over_the_delaunay_rule() {
    expect_mesh(&[at(0, 0), at(100, 0), at(100, 1), at(50, 2), at(0, 1)], &[5]);
    expect_mesh(&[at(0, 0), at(50, 10), at(100, 0), at(50, 11)], &[4]);
    expect_mesh(&[at(-100, 0), at(0, -1), at(100, 0), at(0, 100), at(0, 1)], &[5]);
}

#[test]
fn holes_that_turn_either_way() {
    expect_mesh(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(4, 4), at(6, 4), at(6, 6), at(4, 6)], &[4, 8]);
    expect_mesh(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(4, 6), at(6, 6), at(6, 4), at(4, 4)], &[4, 8]);
    expect_mesh(&[at(0, 10), at(10, 10), at(10, 0), at(0, 0), at(1, 1), at(2, 1), at(1, 2), at(8, 8), at(9, 9), at(9, 8), at(4, 4), at(5, 6), at(6, 4)], &[4, 7, 10, 13]);
    expect_mesh(&[at(0, 0), at(100, 0), at(0, 100), at(1, 1), at(97, 1), at(1, 97)], &[3, 6]);
}

#[test]
fn two_holes_that_nearly_touch() {
    expect_mesh(&[at(0, 0), at(30, 0), at(30, 20), at(0, 20), at(5, 5), at(14, 5), at(14, 15), at(5, 15), at(15, 5), at(25, 5), at(25, 15), at(15, 15)], &[4, 8, 12]);
}

#[test]
fn corners_on_a_circle() {
    expect_mesh(&[at(5, 0), at(4, 3), at(3, 4), at(0, 5), at(-3, 4), at(-4, 3), at(-5, 0), at(-4, -3), at(-3, -4), at(0, -5), at(3, -4), at(4, -3)], &[12]);
    expect_mesh(&[at(65, 0), at(63, 16), at(60, 25), at(56, 33), at(52, 39), at(39, 52), at(33, 56), at(25, 60), at(16, 63), at(0, 65), at(0, 0)], &[11]);
}

#[test]
fn as_large_as_it_gets() {
    expect_mesh(&[at(-500000000, -500000000), at(500000000, -500000000), at(500000000, 500000000), at(-500000000, 500000000)], &[4]);
    expect_mesh(&[at(-500000000, -500000000), at(500000000, -500000000), at(500000000, 500000000), at(-500000000, 500000000), at(-499999999, -499999999), at(499999999, -499999998), at(499999998, 499999999)], &[4, 7]);
    expect_mesh(&[at(-500000000, -500000000), at(500000000, 499999999), at(500000000, 500000000), at(-500000000, -499999999)], &[4]);
    expect_mesh(&[at(-499999999, -499999998), at(0, 1), at(499999999, 500000000), at(-500000000, -500000000)], &[4]);
}

#[test]
fn four_corners_near_one_large_circle() {
    expect_mesh(&[at(300000000, 400000000), at(-400000000, 300000000), at(-300000000, -400000000), at(400000000, -300000001)], &[4]);
    expect_mesh(&[at(300000000, 400000000), at(-400000000, 300000000), at(-300000000, -400000000), at(400000000, -300000000)], &[4]);
    expect_mesh(&[at(300000000, 400000000), at(-400000000, 300000000), at(-300000000, -400000000), at(400000000, -299999999)], &[4]);
    expect_mesh(&[at(479999999, 140000000), at(-140000000, 480000000), at(-480000000, -140000000), at(140000000, -480000000)], &[4]);
    expect_mesh(&[at(480000000, 140000000), at(-140000000, 480000000), at(-480000000, -140000000), at(140000000, -480000000)], &[4]);
    expect_mesh(&[at(480000001, 140000000), at(-140000000, 480000000), at(-480000000, -140000000), at(140000000, -480000000)], &[4]);
}

#[test]
fn four_corners_almost_on_one_large_circle() {
    expect_mesh(&[at(140000000, 480000000), at(-376096000, 329472000), at(-300000000, -400000000), at(500000000, -1)], &[4]);
    expect_mesh(&[at(103193600, 489235200), at(-453304320, 210986240), at(-329472000, -376096000), at(466407551, -180177680)], &[4]);
    expect_mesh(&[at(329472000, 376096000), at(-500000000, 0), at(-268800000, -421600000), at(497367440, -51240898)], &[4]);
    expect_mesh(&[at(176000000, 468000000), at(-400000000, 300000000), at(-140000000, -480000000), at(500000000, -3)], &[4]);
    expect_mesh(&[at(140000000, 480000000), at(-421600000, 268800000), at(-300000000, -400000000), at(493640700, -79491253)], &[4]);
    expect_mesh(&[at(300000000, 400000000), at(-440771584, 236051712), at(0, -500000000), at(499992063, -2817257)], &[4]);
    expect_mesh(&[at(37920000, 498560000), at(-489235200, 103193600), at(-329472000, -376096000), at(499479423, -22810217)], &[4]);
}

#[test]
fn a_small_ragged_strip() {
    let (points, ends) = ragged_strip(1, 40, 10, 60);
    expect_mesh(&points, &ends);
}

#[test]
fn a_ragged_strip_as_wide_as_the_grid() {
    let (points, ends) = ragged_strip(2, 1000, 1000000, 400000000);
    expect_mesh(&points, &ends);
}

#[test]
fn a_nearly_flat_strip() {
    let (points, ends) = ragged_strip(3, 2000, 400, 2);
    expect_mesh(&points, &ends);
}

#[test]
fn a_coastline_with_100_000_corners() {
    let (points, ends) = ragged_strip(4, 50000, 2000, 3000000);
    expect_mesh(&points, &ends);
}

#[test]
fn a_plate_with_holes_here_and_there() {
    let (points, ends) = plate(5, 30, 1000, 200);
    expect_mesh(&points, &ends);
}

#[test]
fn a_plate_with_holes_in_a_strict_grid() {
    let (points, ends) = plate(6, 40, 20, 1);
    expect_mesh(&points, &ends);
}

#[test]
fn a_small_spiral() {
    let (points, ends) = spiral(3, 5);
    expect_mesh(&points, &ends);
}

#[test]
fn a_long_spiral() {
    let (points, ends) = spiral(300, 7);
    expect_mesh(&points, &ends);
}

#[test]
fn rings_that_don_t_fit() {
    expect_error(&[], &[], MeshError::BadRings);
    expect_error(&[], &[0], MeshError::BadRings);
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10)], &[], MeshError::BadRings);
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10)], &[3], MeshError::BadRings);
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10)], &[5], MeshError::BadRings);
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10)], &[2, 4], MeshError::BadRings);
    expect_error(&[at(0, 0), at(10, 0)], &[2], MeshError::BadRings);
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(4, 4), at(6, 4), at(6, 6), at(4, 6)], &[4, 4, 8], MeshError::BadRings);
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(4, 4), at(6, 4), at(6, 6), at(4, 6)], &[8, 4], MeshError::BadRings);
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(4, 4), at(6, 4), at(6, 6), at(4, 6)], &[4], MeshError::BadRings);
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(4, 4), at(6, 4), at(6, 6), at(4, 6)], &[0, 4, 8], MeshError::BadRings);
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(4, 4), at(6, 4), at(6, 6), at(4, 6)], &[usize::MAX, 8], MeshError::BadRings);
    expect_error(&[at(0, 0), at(0, 0)], &[2], MeshError::BadRings);
    expect_error(&[at(500000001, 0), at(0, 0), at(5, 5)], &[2], MeshError::BadRings);
}

#[test]
fn corners_off_the_grid() {
    expect_error(&[at(500000001, 0), at(0, 5), at(0, 0)], &[3], MeshError::CoordinateOutOfRange);
    expect_error(&[at(0, 0), at(-500000001, 0), at(0, 5)], &[3], MeshError::CoordinateOutOfRange);
    expect_error(&[at(0, 0), at(5, 0), at(0, 500000001)], &[3], MeshError::CoordinateOutOfRange);
    expect_error(&[at(0, 0), at(5, 0), at(0, -500000001)], &[3], MeshError::CoordinateOutOfRange);
    expect_error(&[at(2147483647, 2147483647), at(-2147483648, -2147483648), at(0, 5)], &[3], MeshError::CoordinateOutOfRange);
    expect_error(&[at(500000001, 0), at(500000001, 0), at(0, 0)], &[3], MeshError::CoordinateOutOfRange);
}

#[test]
fn two_corners_in_one_place() {
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 0)], &[4], MeshError::DuplicatePoint);
    expect_error(&[at(0, 0), at(0, 0), at(0, 0)], &[3], MeshError::DuplicatePoint);
    expect_error(&[at(0, 0), at(10, 0), at(5, 5), at(10, 10), at(0, 10), at(5, 5)], &[6], MeshError::DuplicatePoint);
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(0, 0), at(5, 1), at(5, 5)], &[4, 7], MeshError::DuplicatePoint);
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(4, 4), at(6, 4), at(6, 6), at(4, 6), at(6, 6), at(8, 7), at(7, 8)], &[4, 8, 11], MeshError::DuplicatePoint);
    expect_error(&[at(0, 0), at(10, 10), at(10, 0), at(0, 10), at(0, 0)], &[5], MeshError::DuplicatePoint);
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(0, 0), at(10, 0), at(10, 10), at(0, 10)], &[4, 8], MeshError::DuplicatePoint);
}

#[test]
fn edges_that_cross_touch_or_fold_back() {
    expect_error(&[at(0, 0), at(10, 10), at(10, 0), at(0, 10)], &[4], MeshError::CrossingEdges);
    expect_error(&[at(0, 0), at(10, 0), at(5, 0)], &[3], MeshError::CrossingEdges);
    expect_error(&[at(0, 0), at(5, 5), at(9, 9), at(2, 2)], &[4], MeshError::CrossingEdges);
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(5, 0), at(0, 10)], &[5], MeshError::CrossingEdges);
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(5, -1), at(0, 10)], &[5], MeshError::CrossingEdges);
    expect_error(&[at(0, 0), at(10, 0), at(15, 0), at(12, 0), at(12, 8)], &[5], MeshError::CrossingEdges);
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(5, 5), at(15, 5), at(5, 8)], &[4, 7], MeshError::CrossingEdges);
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(5, 0), at(6, 3), at(4, 3)], &[4, 7], MeshError::CrossingEdges);
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(5, 5), at(10, 6), at(5, 8)], &[4, 7], MeshError::CrossingEdges);
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(4, 4), at(6, 4), at(6, 6), at(4, 6), at(5, 5), at(8, 5), at(8, 8)], &[4, 8, 11], MeshError::CrossingEdges);
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(4, 4), at(6, 4), at(6, 6), at(4, 6), at(5, 6), at(7, 8), at(3, 8)], &[4, 8, 11], MeshError::CrossingEdges);
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(-5, 3), at(15, 3), at(15, 6), at(-5, 6)], &[4, 8], MeshError::CrossingEdges);
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(2, 0), at(8, 0), at(5, 5)], &[4, 7], MeshError::CrossingEdges);
    expect_error(&[at(-500000000, -500000000), at(500000000, 499999999), at(500000000, 500000000), at(0, -1)], &[4], MeshError::CrossingEdges);
    expect_error(&[at(-500000000, -500000000), at(500000000, 500000000), at(500000000, -500000000), at(-500000000, 500000000)], &[4], MeshError::CrossingEdges);
    expect_error(&[at(0, 0), at(100, 0), at(100, 40), at(50, 0), at(10, 1), at(-20, 30), at(-20, -30), at(10, -1)], &[8], MeshError::CrossingEdges);
    expect_error(&[at(100, 0), at(0, 0), at(10, 1), at(50, 0), at(100, 40), at(140, 40), at(140, -30), at(10, -1)], &[8], MeshError::CrossingEdges);
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(20, 20), at(30, 30), at(30, 20), at(20, 30)], &[4, 8], MeshError::CrossingEdges);
}

#[test]
fn holes_that_aren_t_inside() {
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(20, 0), at(30, 0), at(30, 10)], &[4, 7], MeshError::HoleOutside);
    expect_error(&[at(4, 4), at(6, 4), at(6, 6), at(4, 6), at(0, 0), at(10, 0), at(10, 10), at(0, 10)], &[4, 8], MeshError::HoleOutside);
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(1, 1), at(9, 1), at(9, 9), at(1, 9), at(4, 4), at(6, 4), at(6, 6), at(4, 6)], &[4, 8, 12], MeshError::HoleOutside);
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(4, 4), at(6, 4), at(6, 6), at(4, 6), at(1, 1), at(9, 1), at(9, 9), at(1, 9)], &[4, 8, 12], MeshError::HoleOutside);
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(-1, -1), at(11, -1), at(11, 11), at(-1, 11)], &[4, 8], MeshError::HoleOutside);
    expect_error(&[at(0, 0), at(30, 0), at(30, 40), at(20, 40), at(20, 10), at(10, 10), at(10, 40), at(0, 40), at(12, 20), at(18, 20), at(15, 30)], &[8, 11], MeshError::HoleOutside);
    expect_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(4, 4), at(6, 4), at(6, 6), at(4, 6), at(20, 0), at(30, 0), at(30, 10)], &[4, 8, 11], MeshError::HoleOutside);
}

/// A quick look at whether the tests themselves can see a mistake.
#[test]
fn the_rules_refuse_what_is_wrong() {
    let points = [at(0, 0), at(10, 0), at(11, 10), at(0, 9)];
    let good = [Triangle { a: 0, b: 1, c: 3 }, Triangle { a: 1, b: 2, c: 3 }];
    let broken = |triangles: &[Triangle]| !broken_rule(&points, &[4], triangles).is_empty();
    assert!(!broken(&good));
    assert!(broken(&good[..1]));
    assert!(broken(&[good[0], Triangle { a: 2, b: 1, c: 3 }]));
    assert!(broken(&[good[0], good[0]]));
    assert!(broken(&[Triangle { a: 0, b: 1, c: 2 }, Triangle { a: 0, b: 2, c: 3 }]));
}
