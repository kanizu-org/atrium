//! Times the index in Blood and plain Rust on the same made-up areas and boxes.

use std::hint::black_box;

use marrow_join::{Box2, Point2};

const SEED: u64 = 0xA12_2026_1226;
const WARMUPS: usize = 2;
const RUNS: usize = 15;

unsafe extern "C" {
    fn blood_thread_enter() -> i32;
    fn blood_thread_leave();
    fn blood_last_trap_code() -> i32;
    fn atrium_join_locate(
        points: *const Point2,
        points_len: usize,
        ring_ends: *const usize,
        ring_ends_len: usize,
        area_ends: *const usize,
        area_ends_len: usize,
        asked: *const Point2,
        asked_len: usize,
        workers: u64,
        found: *mut u64,
        found_len: usize,
        ns: *mut u64,
        ns_len: usize,
    ) -> i32;
    fn atrium_join_boxes(
        boxes: *const Box2,
        boxes_len: usize,
        windows: *const Box2,
        windows_len: usize,
        sums: *mut u64,
        sums_len: usize,
        ns: *mut u64,
        ns_len: usize,
    ) -> i32;
}

/// SplitMix64.
struct Random(u64);

impl Random {
    fn between(&mut self, low: f64, high: f64) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        low + (high - low) * (((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64)
    }
}

/// A square map without gaps: `side` by `side` cells of 100 m, the edges between them bent into
/// `bends` pieces each. Every tenth cell has a hole.
struct Map {
    name: &'static str,
    points: Vec<Point2>,
    ring_ends: Vec<usize>,
    area_ends: Vec<usize>,
    asked: Vec<Point2>,
}

impl Map {
    fn new(name: &'static str, side: usize, bends: usize, asked: usize, r: &mut Random) -> Map {
        let wide = side + 1;
        let mut near = |x: usize, y: usize, by: f64| Point2 {
            x: 400_000.0 + 100.0 * x as f64 + r.between(-by, by),
            y: 5_000_000.0 + 100.0 * y as f64 + r.between(-by, by),
        };
        let corners: Vec<Point2> =
            (0..wide * wide).map(|i| near(i % wide, i / wide, 20.0)).collect();
        // The bent edge to the right of each corner, and the one above it.
        let mut bent = |a: Point2, b: Point2| -> Vec<Point2> {
            (0..bends)
                .map(|k| {
                    let t = k as f64 / bends as f64;
                    let off = if k == 0 { 0.0 } else { 10.0 };
                    Point2 {
                        x: a.x + (b.x - a.x) * t + r.between(-off, off) / bends as f64,
                        y: a.y + (b.y - a.y) * t + r.between(-off, off) / bends as f64,
                    }
                })
                .collect()
        };
        let mut right = Vec::new();
        let mut up = Vec::new();
        for i in 0..wide * wide {
            right.push(if i % wide < side { bent(corners[i], corners[i + 1]) } else { Vec::new() });
            up.push(if i / wide < side { bent(corners[i], corners[i + wide]) } else { Vec::new() });
        }
        let mut map = Map { name, points: Vec::new(), ring_ends: Vec::new(), area_ends: Vec::new(), asked: Vec::new() };
        // Backwards along an edge: its bends in the other order, starting from the far corner.
        let back = |edge: &[Point2], from: Point2| -> Vec<Point2> {
            std::iter::once(from).chain(edge[1..].iter().rev().copied()).collect()
        };
        for j in 0..side {
            for i in 0..side {
                let at = j * wide + i;
                map.points.extend(&right[at]);
                map.points.extend(&up[at + 1]);
                map.points.extend(back(&right[at + wide], corners[at + wide + 1]));
                map.points.extend(back(&up[at], corners[at + wide]));
                map.ring_ends.push(map.points.len());
                if at % 10 == 0 {
                    let (x, y) = (400_050.0 + 100.0 * i as f64, 5_000_050.0 + 100.0 * j as f64);
                    map.points.extend([(-5.0, -5.0), (5.0, -5.0), (5.0, 5.0), (-5.0, 5.0)].map(|(dx, dy)| Point2 { x: x + dx, y: y + dy }));
                    map.ring_ends.push(map.points.len());
                }
                map.area_ends.push(map.ring_ends.len());
            }
        }
        let size = 100.0 * side as f64;
        map.asked = (0..asked)
            .map(|_| Point2 { x: 400_000.0 + r.between(0.0, size), y: 5_000_000.0 + r.between(0.0, size) })
            .collect();
        map
    }

    fn blood(&self, workers: usize, found: &mut [u64]) -> [u64; 2] {
        let mut ns = [0; 2];
        let code = unsafe {
            atrium_join_locate(
                self.points.as_ptr(), self.points.len(),
                self.ring_ends.as_ptr(), self.ring_ends.len(),
                self.area_ends.as_ptr(), self.area_ends.len(),
                self.asked.as_ptr(), self.asked.len(),
                workers as u64,
                found.as_mut_ptr(), found.len(),
                ns.as_mut_ptr(), 2,
            )
        };
        assert_eq!((code, unsafe { blood_last_trap_code() }), (0, 0));
        ns
    }

    fn rust(&self, workers: usize, found: &mut [u64]) -> [u64; 2] {
        let mut ns = [0; 2];
        rust_join::locate(&self.points, &self.ring_ends, &self.area_ends, &self.asked, workers, found, &mut ns).unwrap();
        ns
    }
}

/// Fastest of `RUNS` for the two steps, Blood and Rust taking turns.
fn race(mut blood: impl FnMut() -> [u64; 2], mut rust: impl FnMut() -> [u64; 2]) -> [[f64; 2]; 2] {
    let mut best = [[f64::INFINITY; 2]; 2];
    for run in 0..WARMUPS + RUNS {
        for turn in 0..2 {
            let which = (run + turn) % 2;
            let ns = black_box(if which == 0 { blood() } else { rust() });
            if run >= WARMUPS {
                for step in 0..2 {
                    best[which][step] = best[which][step].min(ns[step] as f64);
                }
            }
        }
    }
    best
}

fn row(name: &str, step: &str, threads: usize, items: usize, unit: &str, blood: f64, rust: f64) {
    let each = items as f64;
    println!(
        "{name:<18} {step:<8} {threads:>7} {items:>9} {:>11.1} {:>11.1} {unit:<13} {:>10.2}",
        blood / each, rust / each, blood / rust
    );
}

fn main() {
    assert_eq!(unsafe { blood_thread_enter() }, 0);
    println!("seed {SEED:#x}, fastest of {RUNS} timed runs after {WARMUPS} warm-ups, versions take turns");
    println!("{:<18} {:<8} {:>7} {:>9} {:>11} {:>11} {:<13} {:>10}", "map", "step", "threads", "items", "Blood", "Rust", "unit", "Blood/Rust");
    let mut r = Random(SEED);
    let maps = [
        Map::new("40,000 parcels", 200, 2, 400_000, &mut r),
        Map::new("400 districts", 20, 100, 100_000, &mut r),
    ];
    for map in &maps {
        let (mut b, mut k) = (vec![0; map.asked.len()], vec![0; map.asked.len()]);
        for threads in [1, 2, 4] {
            let [blood, rust] = race(|| map.blood(threads, &mut b), || map.rust(threads, &mut k));
            assert_eq!(b, k, "{}", map.name);
            if threads == 1 {
                row(map.name, "build", 1, map.points.len(), "ns per corner", blood[0], rust[0]);
            }
            row(map.name, "locate", threads, map.asked.len(), "ns per point", blood[1], rust[1]);
        }
    }
    let boxes: Vec<Box2> = (0..200_000)
        .map(|_| {
            let (x, y) = (r.between(0.0, 1e5), r.between(0.0, 1e5));
            Box2 { min_x: x, min_y: y, max_x: x + r.between(0.0, 100.0), max_y: y + r.between(0.0, 100.0) }
        })
        .collect();
    let windows: Vec<Box2> = (0..20_000)
        .map(|_| {
            let (x, y) = (r.between(0.0, 1e5), r.between(0.0, 1e5));
            Box2 { min_x: x, min_y: y, max_x: x + 1000.0, max_y: y + 1000.0 }
        })
        .collect();
    let (mut b, mut k) = ([0; 2], [0; 2]);
    let [blood, rust] = race(
        || {
            let mut ns = [0; 2];
            let code = unsafe {
                atrium_join_boxes(
                    boxes.as_ptr(), boxes.len(), windows.as_ptr(), windows.len(),
                    b.as_mut_ptr(), 2, ns.as_mut_ptr(), 2,
                )
            };
            assert_eq!((code, unsafe { blood_last_trap_code() }), (0, 0));
            ns
        },
        || {
            let mut ns = [0; 2];
            rust_join::boxes(&boxes, &windows, &mut k, &mut ns).unwrap();
            ns
        },
    );
    assert_eq!(b, k);
    row("200,000 boxes", "build", 1, boxes.len(), "ns per box", blood[0], rust[0]);
    row("200,000 boxes", "search", 1, windows.len(), "ns per search", blood[1], rust[1]);
    println!("(each search finds {:.0} boxes)", b[0] as f64 / windows.len() as f64);
    unsafe { blood_thread_leave() };
}
