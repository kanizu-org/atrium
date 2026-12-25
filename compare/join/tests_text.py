"""The fixed parts of the two test files that cases.py writes. `<<name>>` stands for a value."""


def fill(text, values, grid, boxes, language):
    values = {**values, "grid_seed": grid[0], "grid_side": grid[1], "grid_asked": grid[2]}
    values |= {"boxes_seed": boxes[0], "boxes_count": boxes[1], "boxes_world": boxes[2], "boxes_asked": boxes[3]}
    for name, value in values.items():
        shown = f"{value:#x}" if name.endswith("digest") else str(value)
        text = text.replace(f"<<{name}>>", shown + ("u64" if language == "blood" else ""))
    assert "<<" not in text, text[text.index("<<") :][:40]
    return text


BLOOD_HEAD = '''namespace marrow

// Written by compare/join/cases.py. Change that file, not this one.

priv fn at(x: f64, y: f64) -> Point2 {
    Point2 { x, y }
}

// SplitMix64.
@derive(Copy)
priv struct TestRandom {
    state: u64
}

@overflow(wrap)
priv fn TestRandom.below(mut r: TestRandom, n: u64) -> u64 {
    r.state += 0x9E3779B97F4A7C15u64
    let z = r.state
    z = (z ^ (z >> 30u64)) * 0xBF58476D1CE4E5B9u64
    z = (z ^ (z >> 27u64)) * 0x94D049BB133111EBu64
    (z ^ (z >> 31u64)) % n
}

priv struct TestAreas {
    points: Vec<Point2>
    ring_ends: Vec<u64>
    area_ends: Vec<u64>
}

const TURNS: [Point2; 16] = [
    Point2 { x: 16.0, y: 0.0 }, Point2 { x: 15.0, y: 6.0 }, Point2 { x: 11.0, y: 11.0 }, Point2 { x: 6.0, y: 15.0 },
    Point2 { x: 0.0, y: 16.0 }, Point2 { x: -6.0, y: 15.0 }, Point2 { x: -11.0, y: 11.0 }, Point2 { x: -15.0, y: 6.0 },
    Point2 { x: -16.0, y: 0.0 }, Point2 { x: -15.0, y: -6.0 }, Point2 { x: -11.0, y: -11.0 }, Point2 { x: -6.0, y: -15.0 },
    Point2 { x: 0.0, y: -16.0 }, Point2 { x: 6.0, y: -15.0 }, Point2 { x: 11.0, y: -11.0 }, Point2 { x: 15.0, y: -6.0 },
]

priv fn star(mut areas: TestAreas, mut r: TestRandom, middle: Point2, low: u64, high: u64) {
    for turn in TURNS {
        let reach = (low + r.below(high - low)).to_f64()
        areas.points.push(at(middle.x + turn.x * reach / 64.0, middle.y + turn.y * reach / 64.0))
    }
    areas.ring_ends.push(areas.points.len())
}

// Stars with holes, second outlines and overlaps.
priv fn made_up_areas(seed: u64, count: u64, world: u64, size: u64) -> TestAreas {
    let r = TestRandom { state: seed }
    let areas = TestAreas { points: [], ring_ends: [], area_ends: [] }
    for i in 0u64..count {
        let x = r.below(world).to_f64() / 8.0
        let y = r.below(world).to_f64() / 8.0
        star(mut areas, mut r, at(x, y), size, 4u64 * size)
        if i % 2u64 == 0u64 {
            star(mut areas, mut r, at(x, y), 1u64, size)
        }
        if i % 3u64 == 0u64 {
            star(mut areas, mut r, at(x + size.to_f64(), y), size, 2u64 * size)
        }
        areas.area_ends.push(areas.ring_ends.len())
    }
    areas
}

// Every eighth point is exactly the corner of an area.
priv fn made_up_points(seed: u64, count: u64, world: u64, corners: [Point2]) -> Vec<Point2> {
    let r = TestRandom { state: seed }
    let points: Vec<Point2> = []
    for i in 0u64..count {
        if i % 8u64 == 0u64 {
            points.push(corners[r.below(corners.len())])
        } else {
            let x = r.below(world * 8u64).to_f64() / 64.0
            let y = r.below(world * 8u64).to_f64() / 64.0
            points.push(at(x, y))
        }
    }
    points
}

@overflow(wrap)
priv fn add_to_digest(mut digest: u64, number: u64) {
    for i in 0u64..8u64 {
        digest = (digest ^ ((number >> (i * 8u64)) & 255u64)) * 0x100000001B3u64
    }
}

priv fn expect(points: Vec<Point2>, ring_ends: Vec<u64>, area_ends: Vec<u64>, asked: Vec<Point2>, wanted: Vec<Option<u64>>)
    needs { std.tasks.Tasks }
    fails { IndexError }
{
    let index = AreaIndex.build(points, ring_ends, area_ends)?
    assert index.locate(asked, 1u64)? == wanted
    assert index.locate(asked, 3u64)? == wanted
}

priv fn expect_map(areas: TestAreas, seed: u64, asked: u64, world: u64, wanted_none: u64, wanted_digest: u64)
    needs { std.tasks.Tasks }
    fails { IndexError }
{
    let index = AreaIndex.build(areas.points, areas.ring_ends, areas.area_ends)?
    let points = made_up_points(seed, asked, world, areas.points)
    let one = index.locate(points, 1u64)?
    let none = 0u64
    let digest = 0xCBF29CE484222325u64
    for answer in one {
        none += if answer is .None { 1u64 } else { 0u64 }
        add_to_digest(mut digest, answer ?? u64.MAX)
    }
    assert one.len() == asked
    assert none == wanted_none
    assert digest == wanted_digest
    for workers in [2u64, 3u64, 4u64, 7u64, 64u64] {
        assert index.locate(points, workers)? == one
    }
}

priv fn area_error(points: Vec<Point2>, ring_ends: Vec<u64>, area_ends: Vec<u64>) -> Option<IndexError> {
    try {
        let _ = AreaIndex.build(points, ring_ends, area_ends)?
        .None
    } catch {
        error => .Some(error),
    }
}

priv fn box_error(box: Box2) -> Option<IndexError> {
    try {
        let _ = BoxIndex.build([box])?
        .None
    } catch {
        error => .Some(error),
    }
}

priv fn box(min_x: f64, min_y: f64, max_x: f64, max_y: f64) -> Box2 {
    Box2 { min_x, min_y, max_x, max_y }
}
'''

BLOOD_TAIL = '''test "on a map without gaps exactly one area holds each point" {
    let r = TestRandom { state: <<grid_seed>> }
    let side = <<grid_side>>
    let corners: Vec<Point2> = []
    for j in 0u64..(side + 1u64) {
        for i in 0u64..(side + 1u64) {
            let x = 100.0 * i.to_f64() + r.below(4096u64).to_f64() / 64.0 + 0.1
            let y = 100.0 * j.to_f64() + r.below(4096u64).to_f64() / 64.0 + 0.7
            corners.push(at(x, y))
        }
    }
    let areas = TestAreas { points: [], ring_ends: [], area_ends: [] }
    for j in 0u64..side {
        for i in 0u64..side {
            let a = j * (side + 1u64) + i
            for k in [a, a + 1u64, a + side + 2u64, a, a + side + 2u64, a + side + 1u64] {
                areas.points.push(corners[k])
                if areas.points.len() % 3u64 == 0u64 {
                    areas.ring_ends.push(areas.points.len())
                    areas.area_ends.push(areas.ring_ends.len())
                }
            }
        }
    }
    let asked = made_up_points(<<grid_seed>> + 100u64, <<grid_asked>>, side * 800u64, areas.points)
    provide { std.tasks.PoolTasks } {
        expect_map(areas, <<grid_seed>> + 100u64, <<grid_asked>>, side * 800u64, <<grid_none>>, <<grid_digest>>)?
    }
    // The same areas in the opposite order still agree on who holds what.
    let back = TestAreas { points: [], ring_ends: [], area_ends: [] }
    for j in 0u64..side {
        for i in 0u64..side {
            let a = (side - 1u64 - j) * (side + 1u64) + (side - 1u64 - i)
            for k in [a + side + 1u64, a + side + 2u64, a, a + side + 2u64, a + 1u64, a] {
                back.points.push(corners[k])
                if back.points.len() % 3u64 == 0u64 {
                    back.ring_ends.push(back.points.len())
                    back.area_ends.push(back.ring_ends.len())
                }
            }
        }
    }
    let index = AreaIndex.build(back.points, back.ring_ends, back.area_ends)?
    provide { std.tasks.PoolTasks } {
        let none = index.locate(asked, 2u64)?.fold(0u64, { n, answer => n + if answer is .None { 1u64 } else { 0u64 } })
        assert none == <<grid_none>>
    }
}

test "queries that aren't finite are in no area" {
    let index = AreaIndex.build([at(-5.0, -5.0), at(5.0, -5.0), at(5.0, 5.0), at(-5.0, 5.0)], [4u64], [1u64])?
    let nan = std.f64.NAN
    let far = std.f64.INFINITY
    provide { std.tasks.PoolTasks } {
        let asked = [at(nan, 0.0), at(0.0, nan), at(far, 0.0), at(-far, 0.0), at(0.0, far), at(0.0, -far), at(0.0, 0.0)]
        assert index.locate(asked, 1u64)? == [.None, .None, .None, .None, .None, .None, .Some(0u64)]
    }
}

test "nothing in, nothing out" {
    let empty = AreaIndex.build([], [], [])?
    let one = AreaIndex.build([at(0.0, 0.0), at(1.0, 0.0), at(0.0, 1.0)], [3u64], [1u64])?
    provide { std.tasks.PoolTasks } {
        assert empty.locate([], 1u64)?.is_empty()
        assert empty.locate([at(0.0, 0.0), at(1.0, 1.0)], 4u64)? == [.None, .None]
        assert one.locate([], 4u64)?.is_empty()
        assert one.locate([at(0.25, 0.25)], 64u64)? == [.Some(0u64)]
    }
    assert BoxIndex.build([])?.search(box(0.0, 0.0, 1.0, 1.0)).is_empty()
}

test "a wrong number of workers" {
    let index = AreaIndex.build([at(0.0, 0.0), at(1.0, 0.0), at(0.0, 1.0)], [3u64], [1u64])?
    for workers in [0u64, 65u64, u64.MAX] {
        let error: Option<IndexError> = .None
        provide { std.tasks.PoolTasks } {
            try {
                let _ = index.locate([], workers)?
            } catch {
                found => error = .Some(found),
            }
        }
        assert error == .Some(IndexError.InvalidWorkers)
    }
}

test "lists of rings and areas that don't fit" {
    let four = [at(0.0, 0.0), at(1.0, 0.0), at(1.0, 1.0), at(0.0, 1.0)]
    let six = [at(0.0, 0.0), at(1.0, 0.0), at(1.0, 1.0), at(0.0, 1.0), at(2.0, 2.0), at(3.0, 2.0)]
    let wrong: Option<IndexError> = .Some(.InvalidRings)
    assert area_error(four.to_vec(), [3u64], [1u64]) == wrong
    assert area_error(four.to_vec(), [5u64], [1u64]) == wrong
    assert area_error(four.to_vec(), [], []) == wrong
    assert area_error(four.to_vec(), [4u64], []) == wrong
    assert area_error(four.to_vec(), [4u64], [2u64]) == wrong
    assert area_error(four.to_vec(), [4u64], [0u64, 1u64]) == wrong
    assert area_error(four.to_vec(), [4u64], [1u64, 1u64]) == wrong
    assert area_error(four.to_vec(), [2u64, 4u64], [1u64]) == wrong
    assert area_error(four.to_vec(), [2u64, 4u64], [2u64]) == wrong
    assert area_error(four.to_vec(), [0u64, 4u64], [2u64]) == wrong
    assert area_error(six.to_vec(), [6u64, 3u64], [2u64]) == wrong
    assert area_error(six.to_vec(), [3u64, 6u64], [2u64, 1u64]) == wrong
    assert area_error(six.to_vec(), [u64.MAX, 6u64], [2u64]) == wrong
    assert area_error([], [], [1u64]) == wrong
    assert area_error([], [0u64], [1u64]) == wrong
    assert area_error([at(std.f64.NAN, 0.0)], [1u64], [1u64]) == wrong
    assert area_error(six.to_vec(), [3u64, 6u64], [2u64]) == .None
}

test "corners that are too far away or not a number" {
    for bad in [std.f64.NAN, std.f64.INFINITY, -std.f64.INFINITY, 1.1e100, -1.1e100] {
        for where in 0u64..3u64 {
            for upright in [false, true] {
                let points: Vec<Point2> = [at(0.0, 0.0), at(1.0, 0.0), at(0.0, 1.0)]
                points[where] = if upright { at(0.0, bad) } else { at(bad, 0.0) }
                assert area_error(points, [3u64], [1u64]) == .Some(IndexError.InvalidCoordinate)
            }
        }
    }
    assert area_error([at(1e100, 0.0), at(-1e100, 0.0), at(0.0, -1e100)], [3u64], [1u64]) == .None
}

test "boxes that aren't right" {
    let nan = std.f64.NAN
    let far = std.f64.INFINITY
    let wrong: Option<IndexError> = .Some(.InvalidBox)
    for bad in [nan, far, -far] {
        assert box_error(box(bad, 0.0, 1.0, 1.0)) == wrong
        assert box_error(box(0.0, bad, 1.0, 1.0)) == wrong
        assert box_error(box(0.0, 0.0, bad, 1.0)) == wrong
        assert box_error(box(0.0, 0.0, 1.0, bad)) == wrong
    }
    assert box_error(box(1.0, 0.0, 0.5, 1.0)) == wrong
    assert box_error(box(0.0, 1.0, 1.0, 0.5)) == wrong
    assert box_error(box(1.0, 1.0, 1.0, 1.0)) == .None
    // Searching with one finds nothing.
    let index = BoxIndex.build([box(0.0, 0.0, 10.0, 10.0)])?
    assert index.search(box(nan, 0.0, 1.0, 1.0)).is_empty()
    assert index.search(box(0.0, 0.0, far, 1.0)).is_empty()
    assert index.search(box(2.0, 1.0, 1.0, 2.0)).is_empty()
    assert index.search(box(1.0, 2.0, 2.0, 1.0)).is_empty()
}

test "boxes that touch count" {
    let index = BoxIndex.build([box(0.0, 0.0, 1.0, 1.0), box(1.0, 1.0, 2.0, 2.0), box(3.0, 0.0, 3.0, 5.0), box(1.0, 1.0, 1.0, 1.0)])?
    assert index.search(box(1.0, 1.0, 1.0, 1.0)) == [0u64, 1u64, 3u64]
    assert index.search(box(2.0, 2.0, 3.0, 2.0)) == [1u64, 2u64]
    assert index.search(box(2.5, 0.0, 2.9, 9.0)).is_empty()
    assert index.search(box(-9.0, -9.0, 9.0, 9.0)) == [0u64, 1u64, 2u64, 3u64]
    assert index.search(box(0.2, 0.2, 0.3, 0.3)) == [0u64]
    assert index.search(box(0.0, 5.0, 9.0, 6.0)) == [2u64]
    assert index.search(box(0.0, 5.1, 9.0, 6.0)).is_empty()
}

test "a great many equal boxes, and the largest there are" {
    let same: Vec<Box2> = Vec.filled(100000u64, box(3.0, 4.0, 5.0, 6.0))
    let index = BoxIndex.build(same)?
    assert index.search(box(5.0, 6.0, 7.0, 7.0)).len() == 100000u64
    assert index.search(box(5.5, 6.0, 7.0, 7.0)).is_empty()
    let most = std.f64.MAX
    let huge = BoxIndex.build([box(-most, -most, most, most), box(most, most, most, most), box(-most, 0.0, -most, 0.0)])?
    assert huge.search(box(0.0, 0.0, 0.0, 0.0)) == [0u64]
    assert huge.search(box(0.0, 0.0, most, most)) == [0u64, 1u64]
}

priv fn made_up_boxes(seed: u64, count: u64, world: u64) -> Vec<Box2> {
    let r = TestRandom { state: seed }
    let boxes: Vec<Box2> = []
    for i in 0u64..count {
        let x = r.below(world).to_f64() / 4.0
        let y = r.below(world).to_f64() / 4.0
        let w = if i % 5u64 == 0u64 { 0.0 } else { r.below(200u64).to_f64() / 4.0 }
        let h = if i % 97u64 == 0u64 {
            r.below(world).to_f64() / 8.0
        } else if i % 7u64 == 0u64 {
            0.0
        } else {
            r.below(200u64).to_f64() / 4.0
        }
        if i % 11u64 == 10u64 {
            let before = boxes[i - 10u64]
            boxes.push(before)
        } else {
            boxes.push(box(x, y, x + w, y + h))
        }
    }
    boxes
}

test "searches among thousands of boxes" {
    let index = BoxIndex.build(made_up_boxes(<<boxes_seed>>, <<boxes_count>>, <<boxes_world>>))?
    let total = 0u64
    let digest = 0xCBF29CE484222325u64
    for window in made_up_boxes(<<boxes_seed>> + 100u64, <<boxes_asked>>, <<boxes_world>>) {
        let found = index.search(window)
        total += found.len()
        add_to_digest(mut digest, found.len())
        for id in found {
            add_to_digest(mut digest, id)
        }
    }
    assert total == <<boxes_total>>
    assert digest == <<boxes_digest>>
}

test "a large map answers in reasonable time" {
    // Looking at every area for every point would take 5 billion tries.
    let areas = made_up_areas(77u64, 20000u64, 400000u64, 20u64)
    let index = AreaIndex.build(areas.points, areas.ring_ends, areas.area_ends)?
    let points = made_up_points(78u64, 250000u64, 400000u64, areas.points)
    provide { std.tasks.PoolTasks } {
        assert index.locate(points, 4u64)?.len() == 250000u64
    }
}
'''

RUST_HEAD = '''// Written by compare/join/cases.py. Change that file, not this one.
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
'''

RUST_TAIL = '''#[test]
fn on_a_map_without_gaps_exactly_one_area_holds_each_point() {
    let mut r = Random(<<grid_seed>>);
    let side = <<grid_side>>;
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
    expect_map(&areas, <<grid_seed>> + 100, <<grid_asked>>, world, <<grid_none>>, <<grid_digest>>);
    let asked = made_up_points(<<grid_seed>> + 100, <<grid_asked>>, world, &areas.points);
    let found = back.index().locate(&asked, 2).unwrap();
    assert_eq!(found.iter().filter(|answer| answer.is_none()).count(), <<grid_none>>);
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
    let index = BoxIndex::build(&made_up_boxes(<<boxes_seed>>, <<boxes_count>>, <<boxes_world>>)).unwrap();
    let (mut total, mut digest) = (0, 0xCBF29CE484222325);
    for window in made_up_boxes(<<boxes_seed>> + 100, <<boxes_asked>>, <<boxes_world>>) {
        let found = index.search(window);
        total += found.len();
        add_to_digest(&mut digest, found.len() as u64);
        for id in found {
            add_to_digest(&mut digest, id as u64);
        }
    }
    assert_eq!(total, <<boxes_total>>);
    assert_eq!(digest, <<boxes_digest>>);
}

#[test]
fn a_large_map_answers_in_reasonable_time() {
    // Looking at every area for every point would take 5 billion tries.
    let areas = made_up_areas(77, 20_000, 400_000, 20);
    let points = made_up_points(78, 250_000, 400_000, &areas.points);
    assert_eq!(areas.index().locate(&points, 4).unwrap().len(), 250_000);
}
'''


BLOOD_NEAR_HEAD = '''
priv fn expect_near(
    points: Vec<Point2>,
    ring_ends: Vec<u64>,
    area_ends: Vec<u64>,
    reach: f64,
    asked: Vec<Point2>,
    wanted: Vec<Option<u64>>,
)
    needs { std.tasks.Tasks }
    fails { IndexError }
{
    let index = AreaIndex.build(points, ring_ends, area_ends)?
    assert index.locate_near(asked, reach, 1u64)? == wanted
    assert index.locate_near(asked, reach, 3u64)? == wanted
}

priv fn expect_near_map(
    areas: TestAreas,
    reach: f64,
    seed: u64,
    asked: u64,
    world: u64,
    wanted_none: u64,
    wanted_digest: u64,
)
    needs { std.tasks.Tasks }
    fails { IndexError }
{
    let index = AreaIndex.build(areas.points, areas.ring_ends, areas.area_ends)?
    let points = made_up_points(seed, asked, world, areas.points)
    let one = index.locate_near(points, reach, 1u64)?
    let none = 0u64
    let digest = 0xCBF29CE484222325u64
    for answer in one {
        none += if answer is .None { 1u64 } else { 0u64 }
        add_to_digest(mut digest, answer ?? u64.MAX)
    }
    assert one.len() == asked
    assert none == wanted_none
    assert digest == wanted_digest
    assert index.locate_near(points, reach, 4u64)? == one
}
'''

BLOOD_NEAR_TAIL = '''test "near is no help to points that aren't finite" {
    let index = AreaIndex.build([at(-5.0, -5.0), at(5.0, -5.0), at(5.0, 5.0), at(-5.0, 5.0)], [4u64], [1u64])?
    let nan = std.f64.NAN
    let far = std.f64.INFINITY
    provide { std.tasks.PoolTasks } {
        let asked = [at(nan, 0.0), at(0.0, nan), at(far, 0.0), at(0.0, -far), at(6.0, 0.0)]
        assert index.locate_near(asked, 1e100, 1u64)? == [.None, .None, .None, .None, .Some(0u64)]
        assert index.locate(asked, 1u64)? == [.None, .None, .None, .None, .None]
    }
}

test "near with a wrong reach or number of workers" {
    let index = AreaIndex.build([at(0.0, 0.0), at(1.0, 0.0), at(0.0, 1.0)], [3u64], [1u64])?
    provide { std.tasks.PoolTasks } {
        for (reach, workers, wanted) in [
            (std.f64.NAN, 1u64, IndexError.InvalidReach),
            (-1.0, 1u64, IndexError.InvalidReach),
            (std.f64.INFINITY, 1u64, IndexError.InvalidReach),
            (1.1e100, 1u64, IndexError.InvalidReach),
            (-1.0, 0u64, IndexError.InvalidWorkers),
            (1.0, 65u64, IndexError.InvalidWorkers),
        ] {
            let error: Option<IndexError> = .None
            try {
                let _ = index.locate_near([], reach, workers)?
            } catch {
                found => error = .Some(found),
            }
            assert error == .Some(wanted)
        }
    }
}

test "near with nothing around" {
    let empty = AreaIndex.build([], [], [])?
    provide { std.tasks.PoolTasks } {
        assert empty.locate_near([at(0.0, 0.0)], 1e100, 2u64)? == [.None]
        assert empty.locate_near([], 1.0, 2u64)?.is_empty()
    }
}

test "near answers for a large map in reasonable time" {
    let areas = made_up_areas(77u64, 20000u64, 400000u64, 20u64)
    let index = AreaIndex.build(areas.points, areas.ring_ends, areas.area_ends)?
    let points = made_up_points(78u64, 250000u64, 400000u64, areas.points)
    provide { std.tasks.PoolTasks } {
        assert index.locate_near(points, 50.0, 4u64)?.len() == 250000u64
    }
}
'''

RUST_NEAR_HEAD = '''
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
'''

RUST_NEAR_TAIL = '''#[test]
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
'''
