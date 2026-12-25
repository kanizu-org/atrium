//! Times WKB reading and round-tripping in Blood, plain Rust and Kanizu on synthetic shapes.

mod kanizu;

use std::hint::black_box;
use std::time::Instant;

use kanizu::geometry::{Geometry as KGeometry, Shape as KShape};
use plasma_wkb::{
    ByteOrder, Coord, Dimensions, WkbFlavor, WkbGeometry, WkbShape, WkbWriteOptions, coord_xy,
    coord_xyz, coord_xyzm, read_wkb, write_wkb,
};

const SEED: u64 = 0xA9_2026_1225;
const WARMUPS: usize = 2;
const RUNS: usize = 15;

unsafe extern "C" {
    fn blood_thread_enter() -> i32;
    fn blood_thread_leave();
    fn blood_last_trap_code() -> i32;
    fn atrium_wkb_read_check(
        bytes: *const u8,
        bytes_len: usize,
        out_coords: *mut u64,
        out_hash: *mut u64,
    ) -> i32;
    fn atrium_wkb_roundtrip(
        bytes: *const u8,
        bytes_len: usize,
        byte_order: u8,
        flavor: u8,
        out_len: *mut u64,
        out_hash: *mut u64,
    ) -> i32;
}

/// SplitMix64.
struct Random(u64);

impl Random {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    fn between(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.unit()
    }
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut h: u64 = 14695981039346656037;
    for &b in bytes {
        h = (h ^ b as u64).wrapping_mul(1099511628211);
    }
    h
}

fn tally_rust(g: &WkbGeometry, count: &mut u64, hash: &mut u64) {
    let mut add = |cs: &[Coord]| {
        for c in cs {
            *count += 1;
            *hash = hash.wrapping_add(c.x.to_bits() ^ c.y.to_bits());
        }
    };
    match &g.shape {
        WkbShape::Point(Some(c)) => {
            *count += 1;
            *hash = hash.wrapping_add(c.x.to_bits() ^ c.y.to_bits());
        }
        WkbShape::Point(None) => {}
        WkbShape::LineString(cs) => add(cs),
        WkbShape::Polygon(rings) => {
            for r in rings {
                add(r);
            }
        }
        WkbShape::MultiPoint(pts) => {
            for pt in pts {
                if let Some(c) = pt {
                    *count += 1;
                    *hash = hash.wrapping_add(c.x.to_bits() ^ c.y.to_bits());
                }
            }
        }
        WkbShape::MultiLineString(lines) => {
            for l in lines {
                add(l);
            }
        }
        WkbShape::MultiPolygon(polys) => {
            for poly in polys {
                for r in poly {
                    add(r);
                }
            }
        }
        WkbShape::GeometryCollection(members) => {
            for m in members {
                tally_rust(m, count, hash);
            }
        }
    }
}

fn tally_kanizu_shape<C>(s: &KShape<C>, xy: &impl Fn(&C) -> (f64, f64), count: &mut u64, hash: &mut u64) {
    match s {
        KShape::Point(c) => {
            let (x, y) = xy(c);
            *count += 1;
            *hash = hash.wrapping_add(x.to_bits() ^ y.to_bits());
        }
        KShape::LineString(cs) | KShape::MultiPoint(cs) => {
            for c in cs {
                let (x, y) = xy(c);
                *count += 1;
                *hash = hash.wrapping_add(x.to_bits() ^ y.to_bits());
            }
        }
        KShape::Polygon(rings) | KShape::MultiLineString(rings) => {
            for r in rings {
                for c in r {
                    let (x, y) = xy(c);
                    *count += 1;
                    *hash = hash.wrapping_add(x.to_bits() ^ y.to_bits());
                }
            }
        }
        KShape::MultiPolygon(polys) => {
            for poly in polys {
                for r in poly {
                    for c in r {
                        let (x, y) = xy(c);
                        *count += 1;
                        *hash = hash.wrapping_add(x.to_bits() ^ y.to_bits());
                    }
                }
            }
        }
        KShape::Collection(members) => {
            for m in members {
                tally_kanizu_shape(m, xy, count, hash);
            }
        }
    }
}

fn tally_kanizu(g: &KGeometry) -> (u64, u64) {
    let (mut count, mut hash) = (0u64, 0u64);
    match g {
        KGeometry::Xy(s) => tally_kanizu_shape(s, &|c| (c[0], c[1]), &mut count, &mut hash),
        KGeometry::Xyz(s) => tally_kanizu_shape(s, &|c| (c[0], c[1]), &mut count, &mut hash),
    }
    (count, hash)
}

fn closed_ring_2d(r: &mut Random, n: usize, radius: f64, ox: f64, oy: f64) -> Vec<Coord> {
    let mut ring = Vec::with_capacity(n + 1);
    for i in 0..n {
        let a = std::f64::consts::TAU * i as f64 / n as f64;
        let rad = radius * r.between(0.7, 1.3);
        ring.push(coord_xy(ox + rad * a.cos(), oy + rad * a.sin()));
    }
    ring.push(ring[0]);
    ring
}

fn closed_ring_4d(r: &mut Random, n: usize, radius: f64, ox: f64, oy: f64) -> Vec<Coord> {
    let mut ring = Vec::with_capacity(n + 1);
    for i in 0..n {
        let a = std::f64::consts::TAU * i as f64 / n as f64;
        let rad = radius * r.between(0.7, 1.3);
        ring.push(coord_xyzm(
            ox + rad * a.cos(),
            oy + rad * a.sin(),
            r.between(0.0, 200.0),
            i as f64 * 10.0,
        ));
    }
    ring.push(ring[0]);
    ring
}

struct Group {
    name: &'static str,
    bytes_label: String,
    items: Vec<Vec<u8>>,
    order: ByteOrder,
    flavor: WkbFlavor,
    kanizu_ok: bool,
    expect_err: bool,
}

fn make_groups() -> Vec<Group> {
    let mut r = Random(SEED);
    let le_iso = WkbWriteOptions {
        byte_order: ByteOrder::LittleEndian,
        flavor: WkbFlavor::Iso,
    };
    let be_ext = WkbWriteOptions {
        byte_order: ByteOrder::BigEndian,
        flavor: WkbFlavor::Extended,
    };

    // 1. 2,000 2D points (LE ISO)
    let points: Vec<Vec<u8>> = (0..2_000)
        .map(|_| {
            let g = WkbGeometry {
                dims: Dimensions::Xy,
                srid: None,
                shape: WkbShape::Point(Some(coord_xy(
                    r.between(-180.0, 180.0),
                    r.between(-90.0, 90.0),
                ))),
            };
            write_wkb(&g, le_iso).unwrap()
        })
        .collect();

    // 2. 500 2D polygons with 2 holes (~60 vertices each, LE ISO)
    let polys: Vec<Vec<u8>> = (0..500)
        .map(|_| {
            let ox = r.between(-500_000.0, 500_000.0);
            let oy = r.between(-500_000.0, 500_000.0);
            let g = WkbGeometry {
                dims: Dimensions::Xy,
                srid: None,
                shape: WkbShape::Polygon(vec![
                    closed_ring_2d(&mut r, 36, 100.0, ox, oy),
                    closed_ring_2d(&mut r, 10, 15.0, ox - 25.0, oy),
                    closed_ring_2d(&mut r, 10, 15.0, ox + 25.0, oy),
                ]),
            };
            write_wkb(&g, le_iso).unwrap()
        })
        .collect();

    // 3. 100 3D polylines (200 vertices each, XYZ LE ISO)
    let lines_3d: Vec<Vec<u8>> = (0..100)
        .map(|_| {
            let ox = r.between(-100_000.0, 100_000.0);
            let oy = r.between(-100_000.0, 100_000.0);
            let pts: Vec<Coord> = (0..200)
                .map(|i| {
                    coord_xyz(
                        ox + i as f64 * 5.0 + r.between(-1.0, 1.0),
                        oy + (i as f64 * 0.1).sin() * 20.0,
                        r.between(0.0, 500.0),
                    )
                })
                .collect();
            let g = WkbGeometry {
                dims: Dimensions::Xyz,
                srid: None,
                shape: WkbShape::LineString(pts),
            };
            write_wkb(&g, le_iso).unwrap()
        })
        .collect();

    // 4. 20 large 2D MultiPolygons (5,000 vertices each across 4 parts, LE ISO)
    let coastlines: Vec<Vec<u8>> = (0..20)
        .map(|_| {
            let parts = (0..4)
                .map(|p| {
                    let ox = p as f64 * 10_000.0;
                    vec![
                        closed_ring_2d(&mut r, 1_100, 3_000.0, ox, 0.0),
                        closed_ring_2d(&mut r, 148, 300.0, ox + 500.0, 200.0),
                    ]
                })
                .collect();
            let g = WkbGeometry {
                dims: Dimensions::Xy,
                srid: None,
                shape: WkbShape::MultiPolygon(parts),
            };
            write_wkb(&g, le_iso).unwrap()
        })
        .collect();

    // 5. 200 nested GeometryCollections (2D LE ISO, 4 levels deep, mixed types)
    let collections: Vec<Vec<u8>> = (0..200)
        .map(|_| {
            let ox = r.between(-1000.0, 1000.0);
            let oy = r.between(-1000.0, 1000.0);
            let leaf = WkbGeometry {
                dims: Dimensions::Xy,
                srid: None,
                shape: WkbShape::GeometryCollection(vec![
                    WkbGeometry {
                        dims: Dimensions::Xy,
                        srid: None,
                        shape: WkbShape::Point(Some(coord_xy(ox, oy))),
                    },
                    WkbGeometry {
                        dims: Dimensions::Xy,
                        srid: None,
                        shape: WkbShape::LineString(vec![
                            coord_xy(ox, oy),
                            coord_xy(ox + 1.0, oy + 2.0),
                            coord_xy(ox + 3.0, oy + 1.0),
                        ]),
                    },
                ]),
            };
            let lvl2 = WkbGeometry {
                dims: Dimensions::Xy,
                srid: None,
                shape: WkbShape::GeometryCollection(vec![
                    leaf,
                    WkbGeometry {
                        dims: Dimensions::Xy,
                        srid: None,
                        shape: WkbShape::Polygon(vec![closed_ring_2d(&mut r, 8, 5.0, ox, oy)]),
                    },
                ]),
            };
            let lvl1 = WkbGeometry {
                dims: Dimensions::Xy,
                srid: None,
                shape: WkbShape::GeometryCollection(vec![
                    lvl2,
                    WkbGeometry {
                        dims: Dimensions::Xy,
                        srid: None,
                        shape: WkbShape::MultiPoint(vec![
                            Some(coord_xy(ox + 1.0, oy)),
                            Some(coord_xy(ox, oy + 1.0)),
                        ]),
                    },
                ]),
            };
            let top = WkbGeometry {
                dims: Dimensions::Xy,
                srid: None,
                shape: WkbShape::GeometryCollection(vec![lvl1]),
            };
            write_wkb(&top, le_iso).unwrap()
        })
        .collect();

    // 6. 500 EWKB XYZM + SRID polygons (Big-Endian, ~40 vertices each)
    let ewkb_be: Vec<Vec<u8>> = (0..500)
        .map(|i| {
            let ox = r.between(-500_000.0, 500_000.0);
            let oy = r.between(-500_000.0, 500_000.0);
            let g = WkbGeometry {
                dims: Dimensions::Xyzm,
                srid: Some(if i % 2 == 0 { 4326 } else { 6677 }),
                shape: WkbShape::Polygon(vec![
                    closed_ring_4d(&mut r, 30, 100.0, ox, oy),
                    closed_ring_4d(&mut r, 8, 15.0, ox, oy),
                ]),
            };
            write_wkb(&g, be_ext).unwrap()
        })
        .collect();

    // 7. 10,000 malformed / untrusted inputs (huge counts, depth > 32, truncated, bad byte order)
    let mut depth33 = Vec::new();
    for _ in 0..33 {
        depth33.push(1u8);
        depth33.extend_from_slice(&7u32.to_le_bytes());
        depth33.extend_from_slice(&1u32.to_le_bytes());
    }
    depth33.push(1u8);
    depth33.extend_from_slice(&1u32.to_le_bytes());
    depth33.extend_from_slice(&0f64.to_le_bytes());
    depth33.extend_from_slice(&0f64.to_le_bytes());

    let bad_templates: Vec<Vec<u8>> = vec![
        vec![1, 2, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF],
        vec![1, 3, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF],
        vec![1, 7, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0xFF],
        depth33,
        polys[0][..polys[0].len() - 1].to_vec(),
        vec![2, 1, 0, 0, 0],
        vec![1, 99, 0, 0, 0],
    ];
    let malformed: Vec<Vec<u8>> = (0..10_000)
        .map(|i| bad_templates[i % bad_templates.len()].clone())
        .collect();

    let avg_bytes = |items: &[Vec<u8>]| {
        let avg = items.iter().map(|v| v.len()).sum::<usize>() / items.len();
        if avg >= 1024 {
            format!("{:.1} KB", avg as f64 / 1024.0)
        } else {
            format!("{avg} B")
        }
    };

    vec![
        Group {
            name: "2,000 points (2D LE ISO)",
            bytes_label: avg_bytes(&points),
            items: points,
            order: ByteOrder::LittleEndian,
            flavor: WkbFlavor::Iso,
            kanizu_ok: true,
            expect_err: false,
        },
        Group {
            name: "500 polygons w/ holes (2D LE ISO)",
            bytes_label: avg_bytes(&polys),
            items: polys,
            order: ByteOrder::LittleEndian,
            flavor: WkbFlavor::Iso,
            kanizu_ok: true,
            expect_err: false,
        },
        Group {
            name: "100 3D polylines (XYZ LE ISO)",
            bytes_label: avg_bytes(&lines_3d),
            items: lines_3d,
            order: ByteOrder::LittleEndian,
            flavor: WkbFlavor::Iso,
            kanizu_ok: true,
            expect_err: false,
        },
        Group {
            name: "20 coastlines (2D MultiPolygon)",
            bytes_label: avg_bytes(&coastlines),
            items: coastlines,
            order: ByteOrder::LittleEndian,
            flavor: WkbFlavor::Iso,
            kanizu_ok: true,
            expect_err: false,
        },
        Group {
            name: "200 nested collections (4 deep)",
            bytes_label: avg_bytes(&collections),
            items: collections,
            order: ByteOrder::LittleEndian,
            flavor: WkbFlavor::Iso,
            kanizu_ok: true,
            expect_err: false,
        },
        Group {
            name: "500 EWKB XYZM+SRID polygons (BE)",
            bytes_label: avg_bytes(&ewkb_be),
            items: ewkb_be,
            order: ByteOrder::BigEndian,
            flavor: WkbFlavor::Extended,
            kanizu_ok: false,
            expect_err: false,
        },
        Group {
            name: "10,000 rejected untrusted inputs",
            bytes_label: avg_bytes(&malformed),
            items: malformed,
            order: ByteOrder::LittleEndian,
            flavor: WkbFlavor::Iso,
            kanizu_ok: false,
            expect_err: true,
        },
    ]
}

fn blood_read(raw: &[u8]) -> (i32, u64, u64) {
    let (mut count, mut hash) = (0u64, 0u64);
    let rc = unsafe { atrium_wkb_read_check(raw.as_ptr(), raw.len(), &mut count, &mut hash) };
    if rc < -9 {
        panic!("blood trap code: {}", unsafe { blood_last_trap_code() });
    }
    (rc, count, hash)
}

fn blood_roundtrip(raw: &[u8], order: ByteOrder, flavor: WkbFlavor) -> (i32, u64, u64) {
    let ob = match order {
        ByteOrder::BigEndian => 0u8,
        ByteOrder::LittleEndian => 1u8,
    };
    let fb = match flavor {
        WkbFlavor::Iso => 0u8,
        WkbFlavor::Extended => 1u8,
    };
    let (mut len, mut hash) = (0u64, 0u64);
    let rc = unsafe {
        atrium_wkb_roundtrip(raw.as_ptr(), raw.len(), ob, fb, &mut len, &mut hash)
    };
    if rc < -9 {
        panic!("blood trap code: {}", unsafe { blood_last_trap_code() });
    }
    (rc, len, hash)
}

fn rust_read(raw: &[u8]) -> (i32, u64, u64) {
    match read_wkb(raw) {
        Ok(g) => {
            let (mut count, mut hash) = (0u64, 0u64);
            tally_rust(&g, &mut count, &mut hash);
            (0, count, hash)
        }
        Err(_) => (-1, 0, 0),
    }
}

fn rust_roundtrip(raw: &[u8], order: ByteOrder, flavor: WkbFlavor) -> (i32, u64, u64) {
    match read_wkb(raw).and_then(|g| {
        write_wkb(
            &g,
            WkbWriteOptions {
                byte_order: order,
                flavor,
            },
        )
    }) {
        Ok(out) => (0, out.len() as u64, fnv1a(&out)),
        Err(_) => (-1, 0, 0),
    }
}

fn kanizu_read(raw: &[u8]) -> (i32, u64, u64) {
    match KGeometry::from_wkb(raw) {
        Ok(g) => {
            let (count, hash) = tally_kanizu(&g);
            (0, count, hash)
        }
        Err(_) => (-1, 0, 0),
    }
}

fn kanizu_roundtrip(raw: &[u8]) -> (i32, u64, u64) {
    match KGeometry::from_wkb(raw) {
        Ok(g) => {
            let out = g.to_wkb();
            (0, out.len() as u64, fnv1a(&out))
        }
        Err(_) => (-1, 0, 0),
    }
}

fn time_interleaved<F1, F2, F3>(
    n_items: usize,
    use_k: bool,
    mut f_blood: F1,
    mut f_rust: F2,
    mut f_kanizu: F3,
) -> (f64, f64, Option<f64>)
where
    F1: FnMut() -> u64,
    F2: FnMut() -> u64,
    F3: FnMut() -> u64,
{
    let mut best_b = f64::INFINITY;
    let mut best_r = f64::INFINITY;
    let mut best_k = f64::INFINITY;

    for round in 0..(WARMUPS + RUNS) {
        let t0 = Instant::now();
        black_box(f_blood());
        let dt_b = t0.elapsed().as_secs_f64() * 1e6 / n_items as f64;

        let t1 = Instant::now();
        black_box(f_rust());
        let dt_r = t1.elapsed().as_secs_f64() * 1e6 / n_items as f64;

        let dt_k = if use_k {
            let t2 = Instant::now();
            black_box(f_kanizu());
            t2.elapsed().as_secs_f64() * 1e6 / n_items as f64
        } else {
            f64::INFINITY
        };

        if round >= WARMUPS {
            best_b = best_b.min(dt_b);
            best_r = best_r.min(dt_r);
            if use_k {
                best_k = best_k.min(dt_k);
            }
        }
    }
    (best_b, best_r, if use_k { Some(best_k) } else { None })
}

fn main() {
    assert_eq!(unsafe { blood_thread_enter() }, 0);
    let groups = make_groups();

    // 1. Verify bit-exact agreement across all implementations before timing.
    let mut verified_valid = 0usize;
    let mut verified_err = 0usize;
    for g in &groups {
        for raw in &g.items {
            let (b_rc, b_cnt, b_hash) = blood_read(raw);
            let (r_rc, r_cnt, r_hash) = rust_read(raw);
            if g.expect_err {
                assert!(b_rc < 0 && r_rc < 0, "expected err in {}", g.name);
                verified_err += 1;
                continue;
            }
            assert_eq!(b_rc, 0, "blood read failed in {}", g.name);
            assert_eq!(r_rc, 0, "rust read failed in {}", g.name);
            assert_eq!(b_cnt, r_cnt, "coord count mismatch in {}", g.name);
            assert_eq!(b_hash, r_hash, "coord hash mismatch in {}", g.name);

            let (br_rc, b_len, b_rhash) = blood_roundtrip(raw, g.order, g.flavor);
            let (rr_rc, r_len, r_rhash) = rust_roundtrip(raw, g.order, g.flavor);
            assert_eq!(br_rc, 0);
            assert_eq!(rr_rc, 0);
            assert_eq!(b_len, raw.len() as u64);
            assert_eq!(b_len, r_len);
            assert_eq!(b_rhash, r_rhash);
            assert_eq!(b_rhash, fnv1a(raw));

            if g.kanizu_ok {
                let (k_rc, k_cnt, k_hash) = kanizu_read(raw);
                assert_eq!(k_rc, 0, "kanizu read failed in {}", g.name);
                assert_eq!(k_cnt, b_cnt);
                assert_eq!(k_hash, b_hash);
                let (kr_rc, k_len, k_rhash) = kanizu_roundtrip(raw);
                assert_eq!(kr_rc, 0);
                assert_eq!(k_len, b_len);
                assert_eq!(k_rhash, b_rhash);
            }
            verified_valid += 1;
        }
    }
    println!(
        "verified: {verified_valid} valid shapes (bit-exact read + round-trip) and {verified_err} rejected inputs"
    );
    println!();

    // 2. Read-only benchmark.
    println!("Read only (microseconds per shape, fastest of {RUNS}, single thread):");
    println!(
        "{:<35} {:>8} {:>9} {:>10} {:>9} {:>11}",
        "Workload", "Avg size", "Blood", "Plain Rust", "Kanizu", "Blood/Rust"
    );
    for g in &groups {
        let (b, r, k) = time_interleaved(
            g.items.len(),
            g.kanizu_ok,
            || {
                let mut acc = 0u64;
                for raw in &g.items {
                    let (rc, cnt, h) = blood_read(raw);
                    acc = acc.wrapping_add(cnt).wrapping_add(h).wrapping_add(rc as u64);
                }
                acc
            },
            || {
                let mut acc = 0u64;
                for raw in &g.items {
                    let (rc, cnt, h) = rust_read(raw);
                    acc = acc.wrapping_add(cnt).wrapping_add(h).wrapping_add(rc as u64);
                }
                acc
            },
            || {
                let mut acc = 0u64;
                for raw in &g.items {
                    let (rc, cnt, h) = kanizu_read(raw);
                    acc = acc.wrapping_add(cnt).wrapping_add(h).wrapping_add(rc as u64);
                }
                acc
            },
        );
        let k_str = k.map(|v| format!("{v:>9.3}")).unwrap_or_else(|| format!("{:>9}", "—"));
        println!(
            "{:<35} {:>8} {:>9.3} {:>10.3} {} {:>10.2}x",
            g.name,
            g.bytes_label,
            b,
            r,
            k_str,
            b / r
        );
    }
    println!();

    // 3. Read + Write round-trip benchmark (valid groups only).
    println!("Read + Write round-trip (microseconds per shape, fastest of {RUNS}, single thread):");
    println!(
        "{:<35} {:>8} {:>9} {:>10} {:>9} {:>11}",
        "Workload", "Avg size", "Blood", "Plain Rust", "Kanizu", "Blood/Rust"
    );
    for g in groups.iter().filter(|g| !g.expect_err) {
        let (b, r, k) = time_interleaved(
            g.items.len(),
            g.kanizu_ok,
            || {
                let mut acc = 0u64;
                for raw in &g.items {
                    let (_, len, h) = blood_roundtrip(raw, g.order, g.flavor);
                    acc = acc.wrapping_add(len).wrapping_add(h);
                }
                acc
            },
            || {
                let mut acc = 0u64;
                for raw in &g.items {
                    let (_, len, h) = rust_roundtrip(raw, g.order, g.flavor);
                    acc = acc.wrapping_add(len).wrapping_add(h);
                }
                acc
            },
            || {
                let mut acc = 0u64;
                for raw in &g.items {
                    let (_, len, h) = kanizu_roundtrip(raw);
                    acc = acc.wrapping_add(len).wrapping_add(h);
                }
                acc
            },
        );
        let k_str = k.map(|v| format!("{v:>9.3}")).unwrap_or_else(|| format!("{:>9}", "—"));
        println!(
            "{:<35} {:>8} {:>9.3} {:>10.3} {} {:>10.2}x",
            g.name,
            g.bytes_label,
            b,
            r,
            k_str,
            b / r
        );
    }

    unsafe { blood_thread_leave() };
}
