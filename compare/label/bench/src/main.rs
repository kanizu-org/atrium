//! Times `label_point` in Blood, plain Rust and Kanizu on the same made-up shapes.

// Kanizu's file names its neighbours as `crate::geometry` and `super`.
mod kanizu;
pub use kanizu::geometry;

use std::hint::black_box;
use std::time::Instant;

use kanizu::editing::{Mercator, polylabel::polygon_pole_with};
use marrow_label::{LabelOptions, LabelPoint, Point2, label_point};

const SEED: u64 = 0xA8_2026_1225;
const WARMUPS: usize = 2;
const RUNS: usize = 15;
const MAX_CELLS: u64 = 100_000;

unsafe extern "C" {
    fn blood_thread_enter() -> i32;
    fn blood_thread_leave();
    fn blood_last_trap_code() -> i32;
    fn atrium_label_point(
        points: *const Point2,
        points_len: usize,
        ring_ends: *const u64,
        ring_ends_len: usize,
        tolerance: f64,
        max_cells: u64,
        out: *mut LabelPoint,
    ) -> i32;
}

/// SplitMix64.
struct Random(u64);

impl Random {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }

    fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.unit()
    }
}

struct Polygon {
    points: Vec<Point2>,
    ring_ends: Vec<usize>,
    ring_ends_u64: Vec<u64>,
    /// The same rings the way Kanizu takes them: closed, one vector each.
    kanizu: Vec<Vec<Mercator>>,
}

impl Polygon {
    /// Turns the rings by `angle` and moves them, as real outlines are rarely square to the map.
    fn new(rings: Vec<Vec<(f64, f64)>>, angle: f64, at: (f64, f64)) -> Self {
        let (s, c) = angle.sin_cos();
        let (mut points, mut ring_ends, mut kanizu) = (Vec::new(), Vec::new(), Vec::new());
        for ring in rings {
            let start = points.len();
            points.extend(ring.iter().map(|&(x, y)| Point2 {
                x: x * c - y * s + at.0,
                y: x * s + y * c + at.1,
            }));
            ring_ends.push(points.len());
            let mut closed: Vec<Mercator> = points[start..]
                .iter()
                .map(|p| Mercator { x: p.x, y: p.y })
                .collect();
            closed.push(closed[0]);
            kanizu.push(closed);
        }
        let ring_ends_u64 = ring_ends.iter().map(|&e| e as u64).collect();
        Polygon {
            points,
            ring_ends,
            ring_ends_u64,
            kanizu,
        }
    }

    /// Signed distance from `p` to the nearest edge, worked out apart from all three versions.
    fn distance(&self, p: Point2) -> f64 {
        let (mut nearest, mut inside) = (f64::INFINITY, false);
        for ring in &self.kanizu {
            for pair in ring.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                let (ex, ey, px, py) = (b.x - a.x, b.y - a.y, p.x - a.x, p.y - a.y);
                inside ^= (a.y > p.y) != (b.y > p.y) && px < ex * py / ey;
                let t = ((px * ex + py * ey) / (ex * ex + ey * ey)).clamp(0.0, 1.0);
                nearest = nearest.min((px - t * ex).hypot(py - t * ey));
            }
        }
        if inside { nearest } else { -nearest }
    }
}

fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Vec<(f64, f64)> {
    vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
}

fn rough_circle(r: &mut Random, vertices: usize, low: f64, high: f64) -> Vec<(f64, f64)> {
    // A slow wander between `low` and `high`, with a little noise on top.
    let waves: Vec<(f64, f64, f64)> = (1..=6)
        .map(|k| {
            (
                k as f64,
                r.between(0.0, 6.28),
                r.between(0.2, 1.0) / k as f64,
            )
        })
        .collect();
    let most: f64 = waves.iter().map(|w| w.2).sum();
    (0..vertices)
        .map(|i| {
            let a = std::f64::consts::TAU * i as f64 / vertices as f64;
            let wander: f64 = waves
                .iter()
                .map(|&(k, phase, size)| size * (k * a + phase).sin())
                .sum::<f64>()
                / most;
            let radius = low + (high - low) * (0.5 + 0.45 * wander + 0.05 * r.unit());
            (radius * a.cos(), radius * a.sin())
        })
        .collect()
}

fn room(r: &mut Random) -> Vec<Vec<(f64, f64)>> {
    let (w, h) = (r.between(3.0, 20.0), r.between(3.0, 12.0));
    let (a, b) = (w * r.between(0.3, 0.7), h * r.between(0.3, 0.7));
    let outline = match (r.unit() * 4.0) as u32 {
        0 => rect(0.0, 0.0, w, h),
        1 => vec![(0.0, 0.0), (w, 0.0), (w, b), (a, b), (a, h), (0.0, h)],
        2 => vec![
            (0.0, 0.0),
            (w, 0.0),
            (w, h),
            (a + w * 0.15, h),
            (a + w * 0.15, b),
            (a, b),
            (a, h),
            (0.0, h),
        ],
        _ => {
            let c = a + w * 0.2;
            vec![
                (0.0, b),
                (a, b),
                (a, 0.0),
                (c, 0.0),
                (c, b),
                (w, b),
                (w, h),
                (0.0, h),
            ]
        }
    };
    vec![outline]
}

fn floor(r: &mut Random) -> Vec<Vec<(f64, f64)>> {
    let mut rings = vec![rect(0.0, 0.0, 60.0, 36.0)];
    rings[0].splice(
        2..2,
        (0..18).map(|i| {
            (
                60.0 - 0.5 - 3.0 * i as f64,
                if i % 2 == 0 { 36.0 } else { 34.0 },
            )
        }),
    );
    for i in 0..5 {
        for j in 0..3 {
            let (x, y, s) = (
                8.0 + 11.0 * i as f64,
                7.0 + 10.0 * j as f64,
                r.between(0.3, 0.6),
            );
            rings.push(rect(x - s, y - s, x + s, y + s));
        }
    }
    let (x, y) = (r.between(12.0, 38.0), r.between(9.0, 16.0));
    rings.push(rect(x, y, x + 6.0, y + 4.5));
    rings
}

struct Group {
    name: &'static str,
    tolerance: f64,
    polygons: Vec<Polygon>,
}

fn groups() -> Vec<Group> {
    let mut r = Random(SEED);
    let mut make = |name,
                    count: usize,
                    tolerance,
                    shape: &dyn Fn(&mut Random) -> Vec<Vec<(f64, f64)>>| Group {
        name,
        tolerance,
        polygons: (0..count)
            .map(|_| {
                let rings = shape(&mut r);
                Polygon::new(
                    rings,
                    r.between(0.0, 6.28),
                    (
                        r.between(-400_000.0, 400_000.0),
                        r.between(0.0, 5_000_000.0),
                    ),
                )
            })
            .collect(),
    };
    vec![
        make("rooms", 1000, 0.01, &room),
        make("floors with columns", 100, 0.01, &floor),
        make("parcels and lakes", 50, 0.1, &|r| {
            let mut rings = vec![rough_circle(r, 500, 150.0, 400.0)];
            rings.push(rough_circle(r, 40, 10.0, 60.0));
            rings
        }),
        make("coastlines", 2, 10.0, &|r| {
            vec![rough_circle(r, 20_000, 8_000.0, 20_000.0)]
        }),
        make("corridors", 50, 0.05, &|r| {
            vec![rect(0.0, 0.0, r.between(30.0, 80.0), r.between(1.5, 3.0))]
        }),
    ]
}

fn blood(p: &Polygon, tolerance: f64) -> LabelPoint {
    let mut out = LabelPoint {
        point: Point2 { x: 0.0, y: 0.0 },
        distance: 0.0,
        gap: 0.0,
    };
    let code = unsafe {
        atrium_label_point(
            p.points.as_ptr(),
            p.points.len(),
            p.ring_ends_u64.as_ptr(),
            p.ring_ends_u64.len(),
            tolerance,
            MAX_CELLS,
            &mut out,
        )
    };
    assert_eq!((code, unsafe { blood_last_trap_code() }), (0, 0));
    out
}

fn rust(p: &Polygon, tolerance: f64) -> LabelPoint {
    label_point(
        &p.points,
        &p.ring_ends,
        LabelOptions {
            tolerance,
            max_cells: MAX_CELLS,
        },
    )
    .unwrap()
}

/// Kanizu with the same tolerance and a cap as good as ours: each probe examines four cells.
fn kanizu(p: &Polygon, tolerance: f64) -> Point2 {
    let at = polygon_pole_with(&p.kanizu, Some(tolerance), MAX_CELLS as usize / 4).unwrap();
    Point2 { x: at.x, y: at.y }
}

fn main() {
    assert_eq!(unsafe { blood_thread_enter() }, 0);
    println!(
        "seed {SEED:#x}, fastest of {RUNS} timed runs after {WARMUPS} warm-ups, one thread, versions take turns"
    );
    println!(
        "{:<20} {:>5} {:>8} {:>10} {:>10} {:>10} {:>11} {:>12} {:>10} {:>12} {:>12}",
        "shapes",
        "count",
        "vertices",
        "Blood us",
        "Rust us",
        "Kanizu us",
        "Blood/Rust",
        "Kanizu/Rust",
        "tolerance",
        "Blood-Rust",
        "Kanizu short"
    );
    for group in groups() {
        // Accuracy first. `apart` is the largest difference in distance between Blood and Rust,
        // and `short` the most that Kanizu's answer falls behind the best one found.
        let (mut apart, mut short) = (0.0f64, 0.0f64);
        for p in &group.polygons {
            let (b, r, k) = (
                blood(p, group.tolerance),
                rust(p, group.tolerance),
                kanizu(p, group.tolerance),
            );
            for found in [b, r] {
                assert!((p.distance(found.point) - found.distance).abs() < 1e-6);
            }
            assert!(
                b.gap <= group.tolerance && r.gap <= group.tolerance,
                "{} hit the cell limit",
                group.name
            );
            let kanizu_distance = p.distance(k);
            assert!(
                kanizu_distance <= r.distance + r.gap + 1e-6
                    && r.distance <= kanizu_distance + group.tolerance + 1e-6
            );
            apart = apart.max((b.distance - r.distance).abs());
            short = short.max(b.distance.max(r.distance) - kanizu_distance);
        }

        let mut times = [const { Vec::new() }; 3];
        for run in 0..WARMUPS + RUNS {
            for turn in 0..3 {
                let which = (run + turn) % 3;
                let start = Instant::now();
                for p in &group.polygons {
                    let p = black_box(p);
                    match which {
                        0 => drop(black_box(blood(p, group.tolerance))),
                        1 => drop(black_box(rust(p, group.tolerance))),
                        _ => drop(black_box(kanizu(p, group.tolerance))),
                    }
                }
                if run >= WARMUPS {
                    times[which]
                        .push(start.elapsed().as_secs_f64() * 1e6 / group.polygons.len() as f64);
                }
            }
        }
        let [b, r, k] = times.map(|mut t| {
            t.sort_by(f64::total_cmp);
            t[0]
        });
        let vertices =
            group.polygons.iter().map(|p| p.points.len()).sum::<usize>() / group.polygons.len();
        println!(
            "{:<20} {:>5} {:>8} {:>10.2} {:>10.2} {:>10.2} {:>11.2} {:>12.2} {:>10} {:>12.1e} {:>12.1e}",
            group.name,
            group.polygons.len(),
            vertices,
            b,
            r,
            k,
            b / r,
            k / r,
            group.tolerance,
            apart,
            short
        );
    }
    unsafe { blood_thread_leave() };
}
