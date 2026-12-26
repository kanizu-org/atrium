//! Times `triangulate` in Blood and plain Rust on the same made-up polygons.

use std::hint::black_box;
use std::time::Instant;

use fibrin_mesh::GridPoint;
use rust_mesh::{Polygons, cut_all};

const SEED: u64 = 0xA13_2026_1226;
const WARMUPS: usize = 2;
const RUNS: usize = 15;

// Match the generated atrium_mesh.h. The indices and output count are uint64_t.
const _: () = {
    assert!(size_of::<usize>() == 8);
    assert!(size_of::<GridPoint>() == 8 && align_of::<GridPoint>() == 4);
    assert!(std::mem::offset_of!(GridPoint, x) == 0);
    assert!(std::mem::offset_of!(GridPoint, y) == 4);
};

#[deny(improper_ctypes)]
unsafe extern "C" {
    fn blood_thread_enter() -> i32;
    fn blood_thread_leave();
    fn blood_last_trap_code() -> i32;
    fn atrium_mesh_triangulate(
        points: *const GridPoint,
        points_len: usize,
        ring_ends: *const usize,
        ring_ends_len: usize,
        polygon_points: *const usize,
        polygon_points_len: usize,
        polygon_rings: *const usize,
        polygon_rings_len: usize,
        out_count: *mut usize,
    ) -> i32;
}

/// SplitMix64.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// From `low` up to `high`, without `high`.
    fn between(&mut self, low: i32, high: i32) -> i32 {
        low + (self.next() % (high - low) as u64) as i32
    }

    fn part(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}

#[derive(Default)]
struct Shapes {
    points: Vec<GridPoint>,
    ring_ends: Vec<usize>,
    polygon_points: Vec<usize>,
    polygon_rings: Vec<usize>,
}

impl Shapes {
    fn ring(&mut self, corners: impl IntoIterator<Item = (i32, i32)>) {
        self.points.extend(corners.into_iter().map(|(x, y)| GridPoint { x, y }));
        self.ring_ends.push(self.points.len() - self.polygon_points.last().unwrap_or(&0));
    }

    fn end_polygon(&mut self) {
        self.polygon_points.push(self.points.len());
        self.polygon_rings.push(self.ring_ends.len());
    }

    fn all(&self) -> Polygons<'_> {
        Polygons {
            points: &self.points,
            ring_ends: &self.ring_ends,
            polygon_points: &self.polygon_points,
            polygon_rings: &self.polygon_rings,
        }
    }
}

/// An island whose shore gets more ragged the closer one looks: the distance to the middle is
/// halved between neighbours again and again, with some noise.
fn island(r: &mut Random, corners: usize) -> Shapes {
    let mut far = vec![1.0];
    let mut noise = 0.25;
    while far.len() < corners {
        let n = far.len();
        far = (0..2 * n)
            .map(|i| {
                let here: f64 = far[i / 2];
                if i % 2 == 0 { here } else { (here + far[(i / 2 + 1) % n]) / 2.0 + noise * (r.part() - 0.5) }
            })
            .collect();
        noise *= 0.55;
    }
    let step = std::f64::consts::TAU / far.len() as f64;
    let mut shapes = Shapes::default();
    shapes.ring(far.iter().enumerate().map(|(i, f)| {
        let (sin, cos) = (i as f64 * step).sin_cos();
        ((3e8 * f * cos) as i32, (3e8 * f * sin) as i32)
    }));
    shapes.end_polygon();
    shapes
}

/// Floor slabs of small buildings, in millimetres: an outline with straight corners, and shafts.
fn slabs(r: &mut Random, count: usize) -> Shapes {
    let mut shapes = Shapes::default();
    for _ in 0..count {
        // Bays from left to right, each as deep as it likes.
        let mut outline = vec![(0, 0)];
        let bays = r.between(2, 6);
        let mut x = 0;
        for _ in 0..bays {
            let depth = -500 * r.between(1, 12);
            outline.push((x + 10, depth));
            x += 1000 * r.between(5, 12);
            outline.push((x - 10, depth));
        }
        outline.extend([(x, 0), (x, 12_000), (0, 12_000)]);
        shapes.ring(outline);
        for shaft in 0..r.between(1, 3) {
            let (left, low) = (1000 + 4000 * shaft + r.between(0, 1000), 2000 + r.between(0, 5000));
            let (wide, high) = (r.between(300, 2500), r.between(300, 2500));
            shapes.ring([(left, low), (left + wide, low), (left + wide, low + high), (left, low + high)]);
        }
        shapes.end_polygon();
    }
    shapes
}

/// A metal sheet with square holes in a strict grid, so that many corners share a circle.
fn sheet(side: i32) -> Shapes {
    let mut shapes = Shapes::default();
    let end = 100 * side;
    shapes.ring([(0, 0), (end, 0), (end, end), (0, end)]);
    for j in 0..side {
        for i in 0..side {
            let (x, y) = (100 * i + 25, 100 * j + 25);
            shapes.ring([(x, y), (x + 50, y), (x + 50, y + 50), (x, y + 50)]);
        }
    }
    shapes.end_polygon();
    shapes
}

fn blood(all: &Polygons) -> Option<usize> {
    let mut count = 0;
    let code = unsafe {
        atrium_mesh_triangulate(
            all.points.as_ptr(), all.points.len(),
            all.ring_ends.as_ptr(), all.ring_ends.len(),
            all.polygon_points.as_ptr(), all.polygon_points.len(),
            all.polygon_rings.as_ptr(), all.polygon_rings.len(),
            &mut count,
        )
    };
    assert_eq!(unsafe { blood_last_trap_code() }, 0);
    (code == 0).then_some(count)
}

#[test]
fn a_batch_with_a_hole_across_the_c_interface() {
    let mut shapes = Shapes::default();
    shapes.ring([(0, 0), (3, 0), (0, 2)]);
    shapes.end_polygon();
    shapes.ring([(-7, 0), (20, 0), (20, 10), (-7, 10)]);
    shapes.ring([(1, 2), (5, 2), (5, 9), (1, 9)]);
    shapes.end_polygon();

    assert_eq!(unsafe { blood_thread_enter() }, 0);
    assert_eq!(blood(&shapes.all()), Some(1 + 8));
    assert_eq!(cut_all(&shapes.all()), Ok(1 + 8));
    // Move the hole outside the second polygon.
    for point in &mut shapes.points[7..] {
        point.x += 30;
    }
    assert_eq!(blood(&shapes.all()), None);
    assert_eq!(cut_all(&shapes.all()), Err(fibrin_mesh::MeshError::HoleOutside));
    unsafe { blood_thread_leave() };
}

fn main() {
    assert_eq!(unsafe { blood_thread_enter() }, 0);
    println!("seed {SEED:#x}, fastest of {RUNS} timed runs after {WARMUPS} warm-ups, one thread, versions take turns");
    println!(
        "{:<20} {:>9} {:>9} {:>10} {:>14} {:>14} {:>11}",
        "shapes", "polygons", "corners", "triangles", "Blood ns/corner", "Rust ns/corner", "Blood/Rust"
    );
    let mut r = Random(SEED);
    let all = [
        ("an island", island(&mut r, 65_536)),
        ("floor slabs", slabs(&mut r, 5_000)),
        ("a sheet with holes", sheet(100)),
    ];
    for (name, shapes) in &all {
        let all = shapes.all();
        let answer = cut_all(&all).expect("polygons that can be cut");
        assert_eq!(blood(&all), Some(answer), "{name}");
        let mut best = [f64::INFINITY; 2];
        for run in 0..WARMUPS + RUNS {
            for turn in 0..2 {
                let which = (run + turn) % 2;
                let all = black_box(&all);
                let start = Instant::now();
                let found = black_box(if which == 0 { blood(all) } else { cut_all(all).ok() });
                let time = start.elapsed().as_nanos() as f64;
                assert_eq!(found, Some(answer));
                if run >= WARMUPS {
                    best[which] = best[which].min(time);
                }
            }
        }
        let [b, k] = best.map(|ns| ns / shapes.points.len() as f64);
        println!(
            "{:<20} {:>9} {:>9} {:>10} {:>15.1} {:>14.1} {:>11.2}",
            name, shapes.polygon_points.len(), shapes.points.len(), answer, b, k, b / k
        );
    }
    unsafe { blood_thread_leave() };
}
