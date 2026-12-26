//! Times great-circle polyline lengths in Blood and plain Rust, each plain and tuned, on the same
//! seeded synthetic links and tracks. Each version gets one batched call per group.

use std::hint::black_box;
use std::time::Instant;

use sphere_length::{GeoCoord, great_circle_lengths, plain};

const SEED: u64 = 0xD15_2026_1226;
const WARMUPS: usize = 2;
const RUNS: usize = 15;
const RADIUS_M: f64 = 6371008.8;

unsafe extern "C" {
    fn blood_thread_enter() -> i32;
    fn blood_thread_leave();
    fn blood_last_trap_code() -> i32;
    fn atrium_great_circle_lengths(
        points: *const GeoCoord,
        points_len: usize,
        ends: *const u64,
        ends_len: usize,
        radius_m: f64,
        lengths: *mut f64,
        lengths_len: usize,
        bad_index: *mut u64,
    ) -> i32;
    fn atrium_great_circle_lengths_plain(
        points: *const GeoCoord,
        points_len: usize,
        ends: *const u64,
        ends_len: usize,
        radius_m: f64,
        lengths: *mut f64,
        lengths_len: usize,
        bad_index: *mut u64,
    ) -> i32;
}

/// Both Blood exports: points, ends, radius, lengths, and where the index of a bad point goes.
type BloodLengths = unsafe extern "C" fn(
    *const GeoCoord,
    usize,
    *const u64,
    usize,
    f64,
    *mut f64,
    usize,
    *mut u64,
) -> i32;

/// Points, ends, radius, number of lengths, and the Blood error code and bad index expected.
type ErrorCase = (Vec<GeoCoord>, Vec<u64>, f64, usize, i32, u64);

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

struct Group {
    name: &'static str,
    points: Vec<GeoCoord>,
    ends: Vec<usize>,
    ends_u64: Vec<u64>,
}

/// Follow a great circle and return the bearing at the new point, clockwise from north.
/// Use the starting meridian as longitude zero. The horizontal components give both the
/// longitude change and the distance from the polar axis, even when crossing a pole.
fn advance(p: GeoCoord, heading: f64, metres: f64) -> (GeoCoord, f64) {
    let (s, c) = p.lat_deg.to_radians().sin_cos();
    let (east, north) = heading.sin_cos();
    let (sd, cd) = (metres / RADIUS_M).sin_cos();
    let x = c * cd - s * north * sd;
    let y = east * sd;
    let z = s * cd + c * north * sd;
    let point = GeoCoord {
        lat_deg: z.atan2(x.hypot(y)).to_degrees(),
        lon_deg: (p.lon_deg + y.atan2(x).to_degrees() + 180.0).rem_euclid(360.0) - 180.0,
        height_m: 0.0,
    };
    (point, (c * east).atan2(c * north * cd - s * sd))
}

struct Steps {
    min: f64,
    max: f64,
    max_error: f64,
}

impl Steps {
    // Check each stored pair independently by the haversine before timing.
    fn check(&mut self, a: GeoCoord, b: GeoCoord, requested: f64) {
        let half_lat = (b.lat_deg - a.lat_deg).to_radians() / 2.0;
        let half_lon = (b.lon_deg - a.lon_deg).to_radians() / 2.0;
        let h = half_lat.sin().powi(2)
            + a.lat_deg.to_radians().cos() * b.lat_deg.to_radians().cos() * half_lon.sin().powi(2);
        let actual = 2.0 * RADIUS_M * h.sqrt().asin();
        let error = (actual - requested).abs();
        assert!(
            error <= 1e-7,
            "requested {requested} m, measured {actual} m"
        );
        self.min = self.min.min(actual);
        self.max = self.max.max(actual);
        self.max_error = self.max_error.max(error);
    }
}

/// A wander of `n` vertices from a random place, each step `low..high` metres, with the heading
/// drifting by up to `turn` radians a step.
fn wander(
    r: &mut Random,
    out: &mut Vec<GeoCoord>,
    n: usize,
    low: f64,
    high: f64,
    turn: f64,
    steps: &mut Steps,
) {
    // Uniform in area between about 85 degrees south and north.
    let mut point = GeoCoord {
        lat_deg: r.between(-0.996, 0.996).asin().to_degrees(),
        lon_deg: r.between(-180.0, 180.0),
        height_m: 0.0,
    };
    let mut heading = r.between(0.0, std::f64::consts::TAU);
    for i in 0..n {
        out.push(point);
        // Keep the same draws per vertex, including the last, across fixture revisions.
        let metres = r.between(low, high);
        heading += r.between(-turn, turn);
        if i + 1 < n {
            let previous = point;
            (point, heading) = advance(previous, heading, metres);
            steps.check(previous, point, metres);
        }
    }
}

fn group(
    name: &'static str,
    r: &mut Random,
    count: usize,
    vertices: (usize, usize),
    step_m: (f64, f64),
    turn: f64,
) -> Group {
    let (mut points, mut ends) = (Vec::new(), Vec::new());
    let mut steps = Steps {
        min: f64::INFINITY,
        max: 0.0,
        max_error: 0.0,
    };
    for _ in 0..count {
        let n = vertices.0 + (r.unit() * (vertices.1 - vertices.0 + 1) as f64) as usize;
        wander(r, &mut points, n, step_m.0, step_m.1, turn, &mut steps);
        ends.push(points.len());
    }
    let polar = points.iter().filter(|p| p.lat_deg.abs() > 80.0).count();
    println!(
        "{name}: {polar}/{} vertices above 80° absolute latitude, steps {:.6}–{:.6} m, max error {:.2e} m",
        points.len(),
        steps.min,
        steps.max,
        steps.max_error
    );
    let ends_u64 = ends.iter().map(|&e| e as u64).collect();
    Group {
        name,
        points,
        ends,
        ends_u64,
    }
}

fn groups() -> Vec<Group> {
    let mut r = Random(SEED);
    vec![
        group(
            "two-point links",
            &mut r,
            500_000,
            (2, 2),
            (10.0, 2_000.0),
            0.0,
        ),
        group("street links", &mut r, 200_000, (2, 8), (5.0, 120.0), 0.6),
        group("GPS tracks", &mut r, 20, (50_000, 50_000), (1.0, 12.0), 0.2),
        group(
            "flight tracks",
            &mut r,
            200,
            (5_000, 5_000),
            (2_000.0, 20_000.0),
            0.05,
        ),
    ]
}

/// Length of each polyline from the angle between unit vectors, atan2(|a x b|, a . b): a
/// different formula from the code under test, added with the same compensated sum.
fn reference(g: &Group) -> Vec<f64> {
    let unit = |p: GeoCoord| {
        let (sp, cp) = p.lat_deg.to_radians().sin_cos();
        let (sl, cl) = p.lon_deg.to_radians().sin_cos();
        [cp * cl, cp * sl, sp]
    };
    let mut start = 0;
    g.ends
        .iter()
        .map(|&end| {
            let (mut sum, mut carry) = (0.0f64, 0.0f64);
            for i in start + 1..end {
                let (a, b) = (unit(g.points[i - 1]), unit(g.points[i]));
                let cross = [
                    a[1] * b[2] - a[2] * b[1],
                    a[2] * b[0] - a[0] * b[2],
                    a[0] * b[1] - a[1] * b[0],
                ];
                let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
                let angle = (cross[0].hypot(cross[1]).hypot(cross[2])).atan2(dot);
                let t = sum + angle;
                carry += if sum.abs() >= angle.abs() {
                    (sum - t) + angle
                } else {
                    (angle - t) + sum
                };
                sum = t;
            }
            start = end;
            (sum + carry) * RADIUS_M
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq)]
enum Version {
    BloodPlain,
    BloodTuned,
    RustPlain,
    RustTuned,
}

const VERSIONS: [Version; 4] = [
    Version::BloodPlain,
    Version::BloodTuned,
    Version::RustPlain,
    Version::RustTuned,
];

fn blood(f: BloodLengths, g: &Group, lengths: &mut [f64]) {
    let mut bad = 0u64;
    let code = unsafe {
        f(
            g.points.as_ptr(),
            g.points.len(),
            g.ends_u64.as_ptr(),
            g.ends_u64.len(),
            RADIUS_M,
            lengths.as_mut_ptr(),
            lengths.len(),
            &mut bad,
        )
    };
    assert_eq!((code, unsafe { blood_last_trap_code() }), (0, 0));
}

fn run(v: Version, g: &Group, lengths: &mut [f64]) {
    match v {
        Version::BloodPlain => blood(atrium_great_circle_lengths_plain, g, lengths),
        Version::BloodTuned => blood(atrium_great_circle_lengths, g, lengths),
        Version::RustPlain => {
            plain::great_circle_lengths(&g.points, &g.ends, RADIUS_M, lengths).unwrap()
        }
        Version::RustTuned => great_circle_lengths(&g.points, &g.ends, RADIUS_M, lengths).unwrap(),
    }
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

/// Checks that bad input gives the same error from all four versions.
fn check_errors() {
    let ok = GeoCoord {
        lat_deg: 10.0,
        lon_deg: 20.0,
        height_m: 0.0,
    };
    let bad = GeoCoord {
        lat_deg: f64::NAN,
        ..ok
    };
    let cases: [ErrorCase; 5] = [
        (vec![ok, ok], vec![2], 0.0, 1, -1, 0),
        (vec![ok, ok], vec![2], RADIUS_M, 2, -2, 0),
        (vec![ok, ok], vec![1], RADIUS_M, 1, -3, 0),
        (vec![ok, ok, bad, ok], vec![2, 4], RADIUS_M, 2, -4, 2),
        (
            vec![
                ok,
                GeoCoord {
                    lon_deg: -160.0,
                    ..ok
                },
                ok,
            ],
            vec![3],
            1e308,
            1,
            -5,
            0,
        ),
    ];
    for (points, ends, radius, out_len, want, want_index) in cases {
        for f in [
            atrium_great_circle_lengths,
            atrium_great_circle_lengths_plain,
        ] {
            let (mut lengths, mut index) = (vec![0.0; out_len], 0u64);
            let code = unsafe {
                f(
                    points.as_ptr(),
                    points.len(),
                    ends.as_ptr(),
                    ends.len(),
                    radius,
                    lengths.as_mut_ptr(),
                    out_len,
                    &mut index,
                )
            };
            assert_eq!((code, index), (want, want_index));
        }
        let ends: Vec<usize> = ends.iter().map(|&e| e as usize).collect();
        let mut lengths = vec![0.0; out_len];
        let tuned = great_circle_lengths(&points, &ends, radius, &mut lengths);
        let plain = plain::great_circle_lengths(&points, &ends, radius, &mut lengths);
        assert_eq!(tuned, plain);
        assert!(tuned.is_err());
    }
}

fn main() {
    assert_eq!(unsafe { blood_thread_enter() }, 0);
    check_errors();
    println!(
        "seed {SEED:#x}, radius {RADIUS_M} m, fastest of {RUNS} timed runs after {WARMUPS} warm-ups, one thread, versions take turns"
    );
    let groups = groups();
    println!("time is nanoseconds per vertex for one batched call over the whole group");
    println!(
        "{:<16} {:>8} {:>9} {:>8} {:>8} {:>8} {:>8} {:>8} {:>8} {:>8} {:>8} {:>9} {:>9}",
        "group",
        "lines",
        "vertices",
        "B plain",
        "B tuned",
        "R plain",
        "R tuned",
        "B t/p",
        "R t/p",
        "B/R pl",
        "B/R tu",
        "B-R rel",
        "err/bound"
    );
    for g in groups {
        // Accuracy first: plain and tuned agree bit for bit within a language, and every length
        // is within SPEC.md's bound of the reference.
        let reference = reference(&g);
        let mut out: Vec<Vec<f64>> = VERSIONS
            .iter()
            .map(|&v| {
                let mut lengths = vec![-1.0; g.ends.len()];
                run(v, &g, &mut lengths);
                lengths
            })
            .collect();
        for (v, lengths) in out.iter().enumerate() {
            assert!(
                lengths
                    .iter()
                    .chain(&reference)
                    .all(|x| x.is_finite() && *x >= 0.0),
                "{}: version {v} or the reference gave a length that isn't finite and >= 0",
                g.name
            );
        }
        assert_eq!(
            bits(&out[0]),
            bits(&out[1]),
            "{}: Blood plain and tuned",
            g.name
        );
        assert_eq!(
            bits(&out[2]),
            bits(&out[3]),
            "{}: Rust plain and tuned",
            g.name
        );
        let (mut apart, mut worst) = (0.0f64, 0.0f64);
        let mut start = 0;
        for (i, &end) in g.ends.iter().enumerate() {
            let bound = 1e-14 * RADIUS_M * (end - start).saturating_sub(1).max(1) as f64
                + f64::from_bits(1);
            for lengths in [&out[1], &out[3]] {
                worst = worst.max((lengths[i] - reference[i]).abs() / bound);
            }
            if reference[i] > 0.0 {
                apart = apart.max((out[1][i] - out[3][i]).abs() / reference[i]);
            }
            start = end;
        }
        assert!(
            worst <= 1.0,
            "{}: off the reference by {worst} bounds",
            g.name
        );

        let mut times = [const { Vec::new() }; 4];
        for round in 0..WARMUPS + RUNS {
            for turn in 0..4 {
                let which = (round + turn) % 4;
                let lengths = &mut out[which];
                let start = Instant::now();
                run(VERSIONS[which], black_box(&g), black_box(lengths));
                let ns = start.elapsed().as_secs_f64() * 1e9 / g.points.len() as f64;
                black_box(&lengths[0]);
                if round >= WARMUPS {
                    times[which].push(ns);
                }
            }
        }
        let [bp, bt, rp, rt] = times.map(|mut t| {
            t.sort_by(f64::total_cmp);
            t[0]
        });
        println!(
            "{:<16} {:>8} {:>9} {:>8.2} {:>8.2} {:>8.2} {:>8.2} {:>8.2} {:>8.2} {:>8.2} {:>8.2} {:>9.1e} {:>9.1e}",
            g.name,
            g.ends.len(),
            g.points.len(),
            bp,
            bt,
            rp,
            rt,
            bt / bp,
            rt / rp,
            bp / rp,
            bt / rt,
            apart,
            worst
        );
    }
    unsafe { blood_thread_leave() };
}

#[test]
fn straight_flight_crosses_the_pole_and_continues_south() {
    let p = GeoCoord {
        lat_deg: 89.95,
        lon_deg: 90.0,
        height_m: 0.0,
    };
    let step = 0.1_f64.to_radians() * RADIUS_M;
    let (across, heading) = advance(p, 0.0, step);
    let (further, _) = advance(across, heading, step);
    assert!((across.lon_deg + 90.0).abs() < 1e-10);
    assert!((across.lat_deg - 89.95).abs() < 1e-10);
    assert!((further.lat_deg - 89.85).abs() < 1e-10);
}
