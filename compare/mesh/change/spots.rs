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

/// Like `expect_mesh`, with loose points. `used` says which of those lie inside.
fn expect_spots(points: &[GridPoint], ends: &[usize], spots: &[GridPoint], used: &[bool]) {
    let mut all = points.to_vec();
    // Where each position is once the unused points are left out.
    let mut place: Vec<usize> = (0..points.len()).collect();
    for (&spot, &used) in spots.iter().zip(used) {
        place.push(if used { all.len() } else { usize::MAX });
        if used {
            all.push(spot);
        }
    }
    let triangles: Vec<Triangle> = triangulate_with(points, ends, spots)
        .unwrap()
        .iter()
        .map(|t| Triangle { a: place[t.a], b: place[t.b], c: place[t.c] })
        .collect();
    assert_eq!(broken_rule(&all, ends, &triangles), "");
}

fn expect_spots_error(points: &[GridPoint], ends: &[usize], spots: &[GridPoint], wanted: MeshError) {
    assert_eq!(triangulate_with(points, ends, spots).err(), Some(wanted), "{points:?} {ends:?} {spots:?}");
}

#[test]
fn no_loose_points_at_all() {
    expect_spots(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10)], &[4], &[], &[]);
    expect_spots(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(4, 4), at(6, 4), at(6, 6), at(4, 6)], &[4, 8], &[], &[]);
}

#[test]
fn loose_points_inside() {
    expect_spots(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10)], &[4], &[at(5, 5)], &[true]);
    expect_spots(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10)], &[4], &[at(1, 1), at(2, 2), at(3, 3), at(9, 9), at(1, 9)], &[true, true, true, true, true]);
    expect_spots(&[at(0, 0), at(1000, 0), at(0, 1000)], &[3], &[at(499, 500), at(1, 1), at(998, 1), at(1, 998), at(333, 333)], &[true, true, true, true, true]);
    expect_spots(&[at(-500000000, -500000000), at(500000000, -500000000), at(500000000, 500000000), at(-500000000, 500000000)], &[4], &[at(499999999, 499999999), at(0, -499999999), at(0, 0)], &[true, true, true]);
}

#[test]
fn loose_points_outside_are_left_out() {
    expect_spots(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10)], &[4], &[at(20, 5), at(5, 5), at(-1, -1), at(11, 10), at(10, 11)], &[false, true, false, false, false]);
    expect_spots(&[at(0, 0), at(30, 0), at(30, 40), at(20, 40), at(20, 10), at(10, 10), at(10, 40), at(0, 40)], &[8], &[at(15, 20), at(15, 5), at(15, 11)], &[false, true, false]);
    expect_spots(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10)], &[4], &[at(500000000, 500000000), at(-500000000, 500000000), at(500000000, -500000000), at(-500000000, -500000000)], &[false, false, false, false]);
}

#[test]
fn loose_points_in_a_hole_are_left_out() {
    expect_spots(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(4, 4), at(6, 4), at(6, 6), at(4, 6)], &[4, 8], &[at(5, 5), at(3, 3), at(7, 5)], &[false, true, true]);
    expect_spots(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(1, 1), at(9, 1), at(9, 9), at(1, 9)], &[4, 8], &[at(2, 2), at(5, 5), at(8, 7)], &[false, false, false]);
    expect_spots(&[at(0, 10), at(10, 10), at(10, 0), at(0, 0), at(1, 9), at(9, 9), at(9, 1), at(1, 1)], &[4, 8], &[at(2, 2), at(5, 5), at(8, 7)], &[false, false, false]);
}

#[test]
fn a_loose_point_in_line_with_an_edge() {
    expect_spots(&[at(0, 0), at(30, 0), at(30, 40), at(20, 40), at(20, 10), at(10, 10), at(10, 40), at(0, 40)], &[8], &[at(5, 10), at(25, 10), at(15, 40), at(10, 5)], &[true, true, false, true]);
}

#[test]
fn errors_that_only_a_loose_point_has() {
    expect_spots_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10)], &[4], &[at(500000001, 0)], MeshError::CoordinateOutOfRange);
    expect_spots_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10)], &[4], &[at(5, 5), at(0, -500000001)], MeshError::CoordinateOutOfRange);
    expect_spots_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10)], &[4], &[at(0, 0)], MeshError::DuplicatePoint);
    expect_spots_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10)], &[4], &[at(5, 5), at(6, 6), at(5, 5)], MeshError::DuplicatePoint);
    expect_spots_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10)], &[4], &[at(20, 5), at(20, 5)], MeshError::DuplicatePoint);
    expect_spots_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(4, 4), at(6, 4), at(6, 6), at(4, 6)], &[4, 8], &[at(6, 6)], MeshError::DuplicatePoint);
    expect_spots_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10)], &[4], &[at(5, 0)], MeshError::CrossingEdges);
    expect_spots_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(4, 4), at(6, 4), at(6, 6), at(4, 6)], &[4, 8], &[at(1, 1), at(4, 5)], MeshError::CrossingEdges);
    expect_spots_error(&[at(0, 0), at(100, 50), at(0, 100)], &[3], &[at(50, 25)], MeshError::CrossingEdges);
}

#[test]
fn the_order_of_errors_holds_for_loose_points_too() {
    expect_spots_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10)], &[3], &[at(500000001, 0)], MeshError::BadRings);
    expect_spots_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10)], &[5], &[at(5, 5)], MeshError::BadRings);
    expect_spots_error(&[], &[], &[at(5, 5), at(6, 6), at(7, 8)], MeshError::BadRings);
    expect_spots_error(&[at(0, 0), at(10, 0), at(10, 10)], &[4], &[at(5, 5)], MeshError::BadRings);
    expect_spots_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10)], &[4], &[at(5, 5), at(5, 5), at(500000001, 0)], MeshError::CoordinateOutOfRange);
    expect_spots_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10)], &[4], &[at(5, 0), at(5, 0)], MeshError::DuplicatePoint);
    expect_spots_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(20, 0), at(30, 0), at(30, 10)], &[4, 7], &[at(5, 0)], MeshError::CrossingEdges);
    expect_spots_error(&[at(0, 0), at(10, 0), at(10, 10), at(0, 10), at(20, 0), at(30, 0), at(30, 10)], &[4, 7], &[at(5, 5)], MeshError::HoleOutside);
}

#[test]
fn many_heights_in_a_plate_with_holes() {
    let (points, ends) = plate(7, 20, 1000, 200);
    let mut r = Random(8);
    let (mut spots, mut used) = (Vec::new(), Vec::new());
    // Each cell of the plate gets one point near its lower left corner, between the holes, and
    // one in the middle of its hole.
    for j in 0..20 {
        for i in 0..20 {
            spots.push(wide(i * 1000 - 10000, j * 1000 - 10000 + r.below(900)));
            used.push(true);
            spots.push(wide(i * 1000 - 9500 + r.below(100), j * 1000 - 9500));
            used.push(false);
        }
    }
    expect_spots(&points, &ends, &spots, &used);
}

#[test]
fn a_grid_of_40_000_heights() {
    let spots: Vec<GridPoint> = (0..200)
        .flat_map(|y| (0..200).map(move |x| wide(x * 1000 - 99500, y * 1000 - 99500)))
        .collect();
    let square = [at(-100000, -100000), at(100000, -100000), at(100000, 100000), at(-100000, 100000)];
    expect_spots(&square, &[4], &spots, &[true; 40000]);
}
