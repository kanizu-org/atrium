mod blood_ffi;
mod kawase;

use std::hint::black_box;
use std::time::{Duration, Instant};

use proj::Proj;

use kawase::{GeoCoord, ProjectedCoord};

const SEED: u64 = 0xA3_2026_1225_0001;
const ZONES: usize = 19;
const POINTS_PER_ZONE: usize = 10_000;
const TOTAL_POINTS: usize = ZONES * POINTS_PER_ZONE;
const WARMUP_RUNS: usize = 2;
const TIMED_RUNS: usize = 15;

struct SplitMix64(u64);

impl SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn unit_signed(&mut self) -> f64 {
        // Uniform in [-1.0, 1.0) using top 53 bits.
        let frac = ((self.next_u64() >> 11) as f64) / ((1u64 << 53) as f64);
        2.0 * frac - 1.0
    }
}

fn generate_points() -> Vec<Vec<GeoCoord>> {
    let mut rng = SplitMix64(SEED);
    let mut per_zone = Vec::with_capacity(ZONES);
    for z in 1u8..=19u8 {
        let (lat0, lon0) = kawase::origin_deg(z).expect("valid zone");
        let mut pts = Vec::with_capacity(POINTS_PER_ZONE);
        for _ in 0..POINTS_PER_ZONE {
            let dlat = rng.unit_signed() * 2.0;
            let dlon = rng.unit_signed() * 2.0;
            let h = rng.unit_signed() * 2000.0;
            pts.push(GeoCoord {
                lat_deg: lat0 + dlat,
                lon_deg: lon0 + dlon,
                height_m: h,
            });
        }
        per_zone.push(pts);
    }
    per_zone
}

fn geo_distance_m(a: GeoCoord, b: GeoCoord) -> f64 {
    let mean_lat_rad = 0.5 * (a.lat_deg + b.lat_deg).to_radians();
    // Meridian and prime-vertical arc approximation is accurate to < 0.5% for sub-mm deltas.
    let dlat_m = (a.lat_deg - b.lat_deg) * 111_132.954;
    let dlon_m = (a.lon_deg - b.lon_deg) * 111_319.491 * mean_lat_rad.cos();
    dlat_m.hypot(dlon_m)
}

fn median(samples: &mut [Duration]) -> Duration {
    samples.sort_unstable();
    let mid = samples.len() / 2;
    if samples.len() % 2 == 1 {
        samples[mid]
    } else {
        (samples[mid - 1] + samples[mid]) / 2
    }
}

fn bench<F: FnMut() -> f64>(mut f: F) -> (Duration, Duration, Duration, f64) {
    let mut sink = 0.0;
    for _ in 0..WARMUP_RUNS {
        sink += black_box(f());
    }
    let mut samples = Vec::with_capacity(TIMED_RUNS);
    for _ in 0..TIMED_RUNS {
        let start = Instant::now();
        sink += black_box(f());
        samples.push(start.elapsed());
    }
    let med = median(&mut samples);
    let min = samples[0];
    let p95 = samples[(samples.len() * 95) / 100];
    (med, min, p95, sink)
}

fn fmt_rate(d: Duration) -> f64 {
    (TOTAL_POINTS as f64) / d.as_secs_f64()
}

fn main() {
    let enter_rc = unsafe { blood_ffi::blood_thread_enter() };
    assert_eq!(enter_rc, 0, "blood_thread_enter failed: {enter_rc}");

    let geo_by_zone = generate_points();

    // Time PROJ first-time setup separately: 19 forward + 19 inverse transforms,
    // matching Kanizu's `Proj::new_known_crs("EPSG:4326", "EPSG:66xx", None)` cache.
    let proj_setup_start = Instant::now();
    let mut proj_fwd = Vec::with_capacity(ZONES);
    let mut proj_inv = Vec::with_capacity(ZONES);
    for z in 1u32..=19u32 {
        let epsg = format!("EPSG:{}", 6668 + z);
        let fwd = Proj::new_known_crs("EPSG:4326", &epsg, None)
            .unwrap_or_else(|e| panic!("PROJ forward init failed for {epsg}: {e}"));
        let inv = Proj::new_known_crs(&epsg, "EPSG:4326", None)
            .unwrap_or_else(|e| panic!("PROJ inverse init failed for {epsg}: {e}"));
        proj_fwd.push(fwd);
        proj_inv.push(inv);
    }
    let proj_setup_elapsed = proj_setup_start.elapsed();

    // Pre-allocate buffers for accuracy checks and timing runs.
    let mut blood_proj: Vec<Vec<ProjectedCoord>> = (0..ZONES)
        .map(|_| vec![ProjectedCoord::default(); POINTS_PER_ZONE])
        .collect();
    let mut rust_proj: Vec<Vec<ProjectedCoord>> = (0..ZONES)
        .map(|_| vec![ProjectedCoord::default(); POINTS_PER_ZONE])
        .collect();
    let mut proj_out: Vec<Vec<ProjectedCoord>> = (0..ZONES)
        .map(|_| vec![ProjectedCoord::default(); POINTS_PER_ZONE])
        .collect();

    let mut blood_rt: Vec<Vec<GeoCoord>> = (0..ZONES)
        .map(|_| vec![GeoCoord::default(); POINTS_PER_ZONE])
        .collect();
    let mut rust_rt: Vec<Vec<GeoCoord>> = (0..ZONES)
        .map(|_| vec![GeoCoord::default(); POINTS_PER_ZONE])
        .collect();
    let mut proj_rt: Vec<Vec<GeoCoord>> = (0..ZONES)
        .map(|_| vec![GeoCoord::default(); POINTS_PER_ZONE])
        .collect();

    // Run once for accuracy comparison.
    for z_idx in 0..ZONES {
        let zone_num = (z_idx + 1) as u8;
        let src = &geo_by_zone[z_idx];

        assert_eq!(
            blood_ffi::forward_batch(zone_num, src, &mut blood_proj[z_idx]),
            0
        );
        assert_eq!(
            kawase::forward_batch(zone_num, src, &mut rust_proj[z_idx]),
            0
        );
        for (g, out) in src.iter().zip(proj_out[z_idx].iter_mut()) {
            let (x, y) = proj_fwd[z_idx]
                .convert((g.lon_deg, g.lat_deg))
                .expect("PROJ forward convert");
            *out = ProjectedCoord {
                x,
                y,
                z: g.height_m,
            };
        }

        assert_eq!(
            blood_ffi::inverse_batch(zone_num, &blood_proj[z_idx], &mut blood_rt[z_idx]),
            0
        );
        assert_eq!(
            kawase::inverse_batch(zone_num, &rust_proj[z_idx], &mut rust_rt[z_idx]),
            0
        );
        for (p, out) in proj_out[z_idx].iter().zip(proj_rt[z_idx].iter_mut()) {
            let (lon, lat) = proj_inv[z_idx]
                .convert((p.x, p.y))
                .expect("PROJ inverse convert");
            *out = GeoCoord {
                lat_deg: lat,
                lon_deg: lon,
                height_m: p.z,
            };
        }
    }

    println!("=== CONFIGURATION ===");
    println!("seed: 0x{SEED:016x}");
    println!("zones: {ZONES} (EPSG:6669..=6687)");
    println!("points_per_zone: {POINTS_PER_ZONE} (within +/-2 deg of each origin)");
    println!("total_points: {TOTAL_POINTS}");
    println!("warmup_runs: {WARMUP_RUNS}, timed_runs: {TIMED_RUNS}, threads: 1");
    println!(
        "proj_setup_38_transforms_ms: {:.3} ({:.3} ms/transform)",
        proj_setup_elapsed.as_secs_f64() * 1000.0,
        (proj_setup_elapsed.as_secs_f64() * 1000.0) / 38.0
    );

    println!();
    println!("=== ACCURACY (MAX ERROR PER ZONE) ===");
    println!(
        "{:>4}  {:>14}  {:>14}  {:>14}  {:>14}  {:>14}  {:>14}",
        "Zone",
        "Blood-PROJ(mm)",
        "Rust-PROJ(mm)",
        "Blood-Rust(mm)",
        "Blood RT(mm)",
        "Rust RT(mm)",
        "PROJ RT(mm)"
    );

    let mut global_blood_proj = 0.0f64;
    let mut global_rust_proj = 0.0f64;
    let mut global_blood_rust = 0.0f64;
    let mut global_blood_rt = 0.0f64;
    let mut global_rust_rt = 0.0f64;
    let mut global_proj_rt = 0.0f64;

    for z_idx in 0..ZONES {
        let mut max_bp = 0.0f64;
        let mut max_rp = 0.0f64;
        let mut max_br = 0.0f64;
        let mut max_brt = 0.0f64;
        let mut max_rrt = 0.0f64;
        let mut max_prt = 0.0f64;

        for i in 0..POINTS_PER_ZONE {
            let bp = (blood_proj[z_idx][i].x - proj_out[z_idx][i].x)
                .hypot(blood_proj[z_idx][i].y - proj_out[z_idx][i].y)
                * 1000.0;
            let rp = (rust_proj[z_idx][i].x - proj_out[z_idx][i].x)
                .hypot(rust_proj[z_idx][i].y - proj_out[z_idx][i].y)
                * 1000.0;
            let br = (blood_proj[z_idx][i].x - rust_proj[z_idx][i].x)
                .hypot(blood_proj[z_idx][i].y - rust_proj[z_idx][i].y)
                * 1000.0;
            let brt = geo_distance_m(blood_rt[z_idx][i], geo_by_zone[z_idx][i]) * 1000.0;
            let rrt = geo_distance_m(rust_rt[z_idx][i], geo_by_zone[z_idx][i]) * 1000.0;
            let prt = geo_distance_m(proj_rt[z_idx][i], geo_by_zone[z_idx][i]) * 1000.0;

            max_bp = max_bp.max(bp);
            max_rp = max_rp.max(rp);
            max_br = max_br.max(br);
            max_brt = max_brt.max(brt);
            max_rrt = max_rrt.max(rrt);
            max_prt = max_prt.max(prt);
        }

        global_blood_proj = global_blood_proj.max(max_bp);
        global_rust_proj = global_rust_proj.max(max_rp);
        global_blood_rust = global_blood_rust.max(max_br);
        global_blood_rt = global_blood_rt.max(max_brt);
        global_rust_rt = global_rust_rt.max(max_rrt);
        global_proj_rt = global_proj_rt.max(max_prt);

        println!(
            "{:>4}  {:>14.6}  {:>14.6}  {:>14.6}  {:>14.6}  {:>14.6}  {:>14.6}",
            z_idx + 1,
            max_bp,
            max_rp,
            max_br,
            max_brt,
            max_rrt,
            max_prt
        );
    }

    println!(
        "{:>4}  {:>14.6}  {:>14.6}  {:>14.6}  {:>14.6}  {:>14.6}  {:>14.6}",
        "MAX",
        global_blood_proj,
        global_rust_proj,
        global_blood_rust,
        global_blood_rt,
        global_rust_rt,
        global_proj_rt
    );

    // Timing benchmarks (all single-threaded, same 190,000 points, pre-allocated buffers).
    let (bf_med, bf_min, bf_p95, bf_sink) = bench(|| {
        let mut acc = 0.0;
        for z_idx in 0..ZONES {
            let rc = blood_ffi::forward_batch(
                (z_idx + 1) as u8,
                &geo_by_zone[z_idx],
                &mut blood_proj[z_idx],
            );
            debug_assert_eq!(rc, 0);
            acc += blood_proj[z_idx][0].x;
        }
        acc
    });

    let (rf_med, rf_min, rf_p95, rf_sink) = bench(|| {
        let mut acc = 0.0;
        for z_idx in 0..ZONES {
            let rc = kawase::forward_batch(
                (z_idx + 1) as u8,
                &geo_by_zone[z_idx],
                &mut rust_proj[z_idx],
            );
            debug_assert_eq!(rc, 0);
            acc += rust_proj[z_idx][0].x;
        }
        acc
    });

    let (pf_med, pf_min, pf_p95, pf_sink) = bench(|| {
        let mut acc = 0.0;
        for z_idx in 0..ZONES {
            let p = &proj_fwd[z_idx];
            for (g, out) in geo_by_zone[z_idx].iter().zip(proj_out[z_idx].iter_mut()) {
                let (x, y) = p.convert((g.lon_deg, g.lat_deg)).unwrap();
                *out = ProjectedCoord {
                    x,
                    y,
                    z: g.height_m,
                };
            }
            acc += proj_out[z_idx][0].x;
        }
        acc
    });

    let (bi_med, bi_min, bi_p95, bi_sink) = bench(|| {
        let mut acc = 0.0;
        for z_idx in 0..ZONES {
            let rc = blood_ffi::inverse_batch(
                (z_idx + 1) as u8,
                &blood_proj[z_idx],
                &mut blood_rt[z_idx],
            );
            debug_assert_eq!(rc, 0);
            acc += blood_rt[z_idx][0].lat_deg;
        }
        acc
    });

    let (ri_med, ri_min, ri_p95, ri_sink) = bench(|| {
        let mut acc = 0.0;
        for z_idx in 0..ZONES {
            let rc = kawase::inverse_batch(
                (z_idx + 1) as u8,
                &rust_proj[z_idx],
                &mut rust_rt[z_idx],
            );
            debug_assert_eq!(rc, 0);
            acc += rust_rt[z_idx][0].lat_deg;
        }
        acc
    });

    let (pi_med, pi_min, pi_p95, pi_sink) = bench(|| {
        let mut acc = 0.0;
        for z_idx in 0..ZONES {
            let p = &proj_inv[z_idx];
            for (pt, out) in proj_out[z_idx].iter().zip(proj_rt[z_idx].iter_mut()) {
                let (lon, lat) = p.convert((pt.x, pt.y)).unwrap();
                *out = GeoCoord {
                    lat_deg: lat,
                    lon_deg: lon,
                    height_m: pt.z,
                };
            }
            acc += proj_rt[z_idx][0].lat_deg;
        }
        acc
    });

    println!();
    println!("=== SPEED (MEDIAN OF {TIMED_RUNS} RUNS AFTER {WARMUP_RUNS} WARM-UPS, 190,000 PTS) ===");
    println!(
        "{:<20}  {:>12}  {:>10}  {:>10}  {:>10}  {:>10}",
        "Benchmark", "pts/sec", "median ms", "min ms", "p95 ms", "ns/pt"
    );
    let rows = [
        ("Blood forward", bf_med, bf_min, bf_p95),
        ("Rust forward", rf_med, rf_min, rf_p95),
        ("PROJ forward", pf_med, pf_min, pf_p95),
        ("Blood inverse", bi_med, bi_min, bi_p95),
        ("Rust inverse", ri_med, ri_min, ri_p95),
        ("PROJ inverse", pi_med, pi_min, pi_p95),
    ];
    for (name, med, min, p95) in rows {
        let rate = fmt_rate(med);
        let ns_pt = (med.as_secs_f64() * 1e9) / (TOTAL_POINTS as f64);
        println!(
            "{:<20}  {:>12.0}  {:>10.2}  {:>10.2}  {:>10.2}  {:>10.1}",
            name,
            rate,
            med.as_secs_f64() * 1000.0,
            min.as_secs_f64() * 1000.0,
            p95.as_secs_f64() * 1000.0,
            ns_pt
        );
    }

    // Keep sinks live so the optimizer cannot eliminate benchmark work.
    black_box(bf_sink + rf_sink + pf_sink + bi_sink + ri_sink + pi_sink);

    unsafe { blood_ffi::blood_thread_leave() };
}
