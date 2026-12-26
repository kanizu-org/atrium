"""The fixed parts of the two test files that cases.py writes."""

BLOOD_HEAD = '''namespace fibrin

// Written by compare/mesh/cases.py. Change that file, not this one.

priv fn at(x: i32, y: i32) -> GridPoint {
    GridPoint { x, y }
}

// SplitMix64.
@derive(Copy)
priv struct TestRandom {
    state: u64
}

@overflow(wrap)
priv fn TestRandom.below(mut r: TestRandom, n: u64) -> i64 {
    r.state += 0x9E3779B97F4A7C15u64
    let z = r.state
    z = (z ^ (z >> 30u64)) * 0xBF58476D1CE4E5B9u64
    z = (z ^ (z >> 27u64)) * 0x94D049BB133111EBu64
    ((z ^ (z >> 31u64)) % n).to_i64()
}

priv struct TestShape {
    points: Vec<GridPoint>
    ends: Vec<u64>
}

priv fn TestShape.add(mut shape: TestShape, x: i64, y: i64) {
    shape.points.push(at(x.to_i32(), y.to_i32()))
}

// Two ragged lines from left to right, one above and one below.
priv fn ragged_strip(seed: u64, teeth: u64, step: u64, high: u64) -> TestShape {
    let r = TestRandom { state: seed }
    let shape = TestShape { points: [], ends: [] }
    let left = -(teeth * step).to_i64() / 2i64
    for i in 0u64..teeth {
        let x = left + (i * step).to_i64() + r.below(step)
        shape.add(x, -1i64 - r.below(high))
    }
    let top: Vec<GridPoint> = []
    for i in 0u64..teeth {
        let x = left + (i * step).to_i64() + r.below(step)
        top.push(at(x.to_i32(), (1i64 + r.below(high)).to_i32()))
    }
    for i in 0u64..teeth {
        shape.points.push(top[teeth - 1u64 - i])
    }
    shape.ends.push(2u64 * teeth)
    shape
}

// A square plate with side x side rectangular holes. `loose` = 1 puts them in a strict grid.
priv fn plate(seed: u64, side: u64, cell: u64, loose: u64) -> TestShape {
    let r = TestRandom { state: seed }
    let half = (side * cell / 2u64).to_i64()
    let shape = TestShape { points: [], ends: [] }
    shape.add(-half - 1i64, -half - 1i64)
    shape.add(half + 1i64, -half - 1i64)
    shape.add(half + 1i64, half + 1i64)
    shape.add(-half - 1i64, half + 1i64)
    shape.ends.push(4u64)
    let most = (cell - loose - 2u64).to_i64()
    for j in 0u64..side {
        for i in 0u64..side {
            let x = (i * cell).to_i64() - half + 1i64 + r.below(loose)
            let y = (j * cell).to_i64() - half + 1i64 + r.below(loose)
            let w = most - r.below(loose)
            let h = most - r.below(loose)
            shape.add(x, y)
            shape.add(x + w, y)
            shape.add(x + w, y + h)
            shape.add(x, y + h)
            shape.ends.push(shape.points.len())
        }
    }
    shape
}

// One long corridor, rolled up. Many corners share a line or a circle.
priv fn spiral(turns: u64, gap: u64) -> TestShape {
    let g = gap.to_i64()
    let size = 4i64 * turns.to_i64() * g
    let shape = TestShape { points: [], ends: [] }
    let inner = TestShape { points: [], ends: [] }
    for k in 0u64..turns {
        let a = 2i64 * k.to_i64() * g
        let b = size + 2i64 * g - a
        let first = k == 0u64
        shape.add(a - if first { 0i64 } else { 2i64 * g }, a)
        shape.add(b, a)
        shape.add(b, b)
        shape.add(a, b)
        inner.add(if first { a + g } else { a - g }, a + g)
        inner.add(b - g, a + g)
        inner.add(b - g, b - g)
        inner.add(a + g, b - g)
    }
    let count = inner.points.len()
    for i in 0u64..count {
        shape.points.push(inner.points[count - 1u64 - i])
    }
    shape.ends.push(2u64 * count)
    shape
}

priv fn twice_turn(a: GridPoint, b: GridPoint, c: GridPoint) -> i64 {
    let abx = b.x.to_i64() - a.x.to_i64()
    let aby = b.y.to_i64() - a.y.to_i64()
    let acx = c.x.to_i64() - a.x.to_i64()
    let acy = c.y.to_i64() - a.y.to_i64()
    abx * acy - aby * acx
}

// Adds x * y to a number in three parts of 31 bits, the highest one with the sign. `x` isn't
// below 0, and both are below 2^61 or so.
priv fn add_product(mut sum: [i64; 3], x: i64, y: i64) {
    let mask = (1i64 << 31) - 1i64
    let (x1, x0) = (x >> 31, x & mask)
    let (y1, y0) = (y >> 31, y & mask)
    let low = x0 * y0
    let middle = x1 * y0 + x0 * y1 + (low >> 31)
    sum[0u64] += low & mask
    sum[1u64] += middle & mask
    sum[2u64] += x1 * y1 + (middle >> 31)
}

priv fn lies_in_circle(a: GridPoint, b: GridPoint, c: GridPoint, d: GridPoint) -> bool {
    let dx = d.x.to_i64()
    let dy = d.y.to_i64()
    let (ax, ay) = (a.x.to_i64() - dx, a.y.to_i64() - dy)
    let (bx, by) = (b.x.to_i64() - dx, b.y.to_i64() - dy)
    let (cx, cy) = (c.x.to_i64() - dx, c.y.to_i64() - dy)
    let sum: [i64; 3] = [0i64, 0i64, 0i64]
    add_product(mut sum, ax * ax + ay * ay, bx * cy - by * cx)
    add_product(mut sum, bx * bx + by * by, cx * ay - cy * ax)
    add_product(mut sum, cx * cx + cy * cy, ax * by - ay * bx)
    let middle = sum[1u64] + (sum[0u64] >> 31)
    let high = sum[2u64] + (middle >> 31)
    let mask = (1i64 << 31) - 1i64
    high > 0i64 || (high == 0i64 && (middle & mask) + (sum[0u64] & mask) > 0i64)
}

// Twice the area of the outline without its holes.
priv fn twice_area(points: [GridPoint], ends: [u64]) -> i64 {
    let total = 0i64
    let start = 0u64
    for end in ends {
        // Seen from the ring's first corner, so that nothing gets too large.
        let ring = 0i64
        for i in (start + 1u64)..(end - 1u64) {
            ring += twice_turn(points[start], points[i], points[i + 1u64])
        }
        let size = if ring < 0i64 { -ring } else { ring }
        total += if start == 0u64 { size } else { -size }
        start = end
    }
    total
}

priv fn side_key(a: u64, b: u64) -> u64 {
    (a << 32) | b
}

// The first rule of SPEC.md that the triangles break, or an empty text.
priv fn broken_rule(points: [GridPoint], ends: [u64], triangles: [Triangle]) -> str {
    // Each point beyond the rings lies inside and adds two triangles.
    let corners = ends[ends.len() - 1u64]
    if triangles.len() + 2u64 != corners + 2u64 * (points.len() - corners + ends.len() - 1u64) {
        return "there are ${triangles.len()} triangles"
    }
    // The far corner of each side.
    let sides = Map.with_capacity<u64, u64>(3u64 * triangles.len())
    let area = 0i64
    for t in triangles {
        if t.a >= points.len() || t.b >= points.len() || t.c >= points.len() {
            return "a corner that isn't there"
        }
        let twice = twice_turn(points[t.a], points[t.b], points[t.c])
        if twice <= 0i64 {
            return "a triangle that is flat or turns right: ${t.a} ${t.b} ${t.c}"
        }
        area += twice
        for (a, b, c) in [(t.a, t.b, t.c), (t.b, t.c, t.a), (t.c, t.a, t.b)] {
            if sides.contains(side_key(a, b)) {
                return "two triangles on the same side of ${a} ${b}"
            }
            sides.insert(side_key(a, b), c)
        }
    }
    if area != twice_area(points, ends) {
        return "the area is wrong"
    }
    let kept = Map.with_capacity<u64, bool>(points.len())
    let start = 0u64
    for end in ends {
        for i in start..end {
            let next = if i + 1u64 == end { start } else { i + 1u64 }
            if sides.contains(side_key(i, next)) == sides.contains(side_key(next, i)) {
                return "the edge ${i} ${next} isn't kept"
            }
            kept.insert(side_key(i, next), true)
            kept.insert(side_key(next, i), true)
        }
        start = end
    }
    for t in triangles {
        for (a, b, c) in [(t.a, t.b, t.c), (t.b, t.c, t.a), (t.c, t.a, t.b)] {
            if kept.contains(side_key(a, b)) {
                continue
            }
            let Some(d) = sides.get_cloned(side_key(b, a)) else { return "nothing beyond ${a} ${b}" }
            if lies_in_circle(points[a], points[b], points[c], points[d]) {
                return "corner ${d} is in the circle of ${a} ${b} ${c}"
            }
        }
    }
    ""
}

priv fn expect_mesh(points: Vec<GridPoint>, ends: Vec<u64>) {
    try {
        assert broken_rule(points, ends, triangulate(points, ends)?) == ""
    } catch {
        error => assert "${error}" == "",
    }
}

priv fn expect_error(points: Vec<GridPoint>, ends: Vec<u64>, wanted: MeshError) {
    let found: Option<MeshError> = .None
    try {
        let _ = triangulate(points, ends)?
    } catch {
        error => found = .Some(error),
    }
    assert found == .Some(wanted)
}
'''

BLOOD_TAIL = '''// A quick look at whether the tests themselves can see a mistake.
test "the rules refuse what is wrong" {
    let points = [at(0, 0), at(10, 0), at(11, 10), at(0, 9)]
    let good = [Triangle { a: 0u64, b: 1u64, c: 3u64 }, Triangle { a: 1u64, b: 2u64, c: 3u64 }]
    assert broken_rule(points, [4u64], good) == ""
    assert broken_rule(points, [4u64], good[..1u64]) != ""
    assert broken_rule(points, [4u64], [good[0u64], Triangle { a: 2u64, b: 1u64, c: 3u64 }]) != ""
    assert broken_rule(points, [4u64], [good[0u64], good[0u64]]) != ""
    assert broken_rule(points, [4u64], [Triangle { a: 0u64, b: 1u64, c: 2u64 }, Triangle { a: 0u64, b: 2u64, c: 3u64 }]) != ""
}
'''

RUST_HEAD = '''// Written by compare/mesh/cases.py. Change that file, not this one.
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
'''

RUST_TAIL = '''/// A quick look at whether the tests themselves can see a mistake.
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
'''


# The tests for change/CHANGE.md.

BLOOD_SPOTS_HEAD = '''
// Like `expect_mesh`, with loose points. `used` says which of those lie inside.
priv fn expect_spots(points: Vec<GridPoint>, ends: Vec<u64>, spots: Vec<GridPoint>, used: Vec<bool>) {
    let all = points.clone()
    // Where each position is once the unused points are left out.
    let place: Vec<u64> = []
    for i in 0u64..points.len() {
        place.push(i)
    }
    for i in 0u64..spots.len() {
        place.push(if used[i] { all.len() } else { u64.MAX })
        if used[i] {
            all.push(spots[i])
        }
    }
    try {
        let triangles: Vec<Triangle> = []
        for t in triangulate_with(points, ends, spots)? {
            assert t.a < place.len() && t.b < place.len() && t.c < place.len()
            triangles.push(Triangle { a: place[t.a], b: place[t.b], c: place[t.c] })
        }
        assert broken_rule(all, ends, triangles) == ""
    } catch {
        error => assert "${error}" == "",
    }
}

priv fn expect_spots_error(points: Vec<GridPoint>, ends: Vec<u64>, spots: Vec<GridPoint>, wanted: MeshError) {
    let found: Option<MeshError> = .None
    try {
        let _ = triangulate_with(points, ends, spots)?
    } catch {
        error => found = .Some(error),
    }
    assert found == .Some(wanted)
}
'''

BLOOD_SPOTS_TAIL = '''test "many heights in a plate with holes" {
    let shape = plate(7u64, 20u64, 1000u64, 200u64)
    let r = TestRandom { state: 8u64 }
    let spots: Vec<GridPoint> = []
    let used: Vec<bool> = []
    // Each cell of the plate gets one point near its lower left corner, between the holes, and
    // one in the middle of its hole.
    for j in 0i64..20i64 {
        for i in 0i64..20i64 {
            spots.push(at((i * 1000i64 - 10000i64).to_i32(), (j * 1000i64 - 10000i64 + r.below(900u64)).to_i32()))
            used.push(true)
            spots.push(at((i * 1000i64 - 9500i64 + r.below(100u64)).to_i32(), (j * 1000i64 - 9500i64).to_i32()))
            used.push(false)
        }
    }
    expect_spots(shape.points, shape.ends, spots, used)
}

test "a grid of 40,000 heights" {
    let spots: Vec<GridPoint> = []
    for y in 0i64..200i64 {
        for x in 0i64..200i64 {
            spots.push(at((x * 1000i64 - 99500i64).to_i32(), (y * 1000i64 - 99500i64).to_i32()))
        }
    }
    let square: Vec<GridPoint> = [at(-100000, -100000), at(100000, -100000), at(100000, 100000), at(-100000, 100000)]
    expect_spots(square, [4u64], spots, Vec.filled(40000u64, true))
}
'''

RUST_SPOTS_HEAD = '''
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
'''

RUST_SPOTS_TAIL = '''#[test]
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
'''
