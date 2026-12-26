use sphere_length::{GeoCoord, great_circle_length, great_circle_lengths, plain};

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

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}

fn at(lat_deg: f64, lon_deg: f64) -> GeoCoord {
    GeoCoord {
        lat_deg,
        lon_deg,
        height_m: 0.0,
    }
}

/// A seeded wander over the whole globe, crossing the antimeridian and coming near the poles.
fn track(seed: u64, n: usize, step_deg: f64) -> Vec<GeoCoord> {
    let mut r = Random(seed);
    let (mut lat, mut lon) = (r.unit() * 160.0 - 80.0, r.unit() * 360.0 - 180.0);
    (0..n)
        .map(|_| {
            let p = at(lat, lon);
            lat = (lat + (r.unit() - 0.5) * step_deg).clamp(-90.0, 90.0);
            lon += (r.unit() - 0.5) * step_deg;
            if lon > 180.0 {
                lon -= 360.0;
            } else if lon < -180.0 {
                lon += 360.0;
            }
            p
        })
        .collect()
}

#[test]
fn length_does_not_depend_on_direction() {
    for seed in 1..20 {
        let points = track(seed, 50, 20.0);
        let back: Vec<_> = points.iter().rev().copied().collect();
        let there = great_circle_length(&points, 6371008.8).unwrap();
        let again = great_circle_length(&back, 6371008.8).unwrap();
        assert!((there - again).abs() <= 1e-14 * 6371008.8 * 50.0);
    }
}

#[test]
fn length_scales_exactly_with_the_radius() {
    let points = track(7, 300, 5.0);
    let one = great_circle_length(&points, 1.0).unwrap();
    assert_eq!(great_circle_length(&points, 2.0), Ok(2.0 * one));
    assert_eq!(great_circle_length(&points, 0.5), Ok(0.5 * one));
}

#[test]
fn length_of_a_polyline_is_the_sum_of_its_segments() {
    let points = track(3, 40, 30.0);
    let whole = great_circle_length(&points, 6378137.0).unwrap();
    let parts: f64 = points
        .windows(2)
        .map(|w| great_circle_length(w, 6378137.0).unwrap())
        .sum();
    assert!((whole - parts).abs() <= 1e-9 * whole);
}

#[test]
fn many_polylines_match_one_at_a_time_bit_for_bit() {
    let points = track(11, 500, 2.0);
    let ends = [0, 1, 2, 2, 40, 41, 300, 500];
    let mut lengths = [-1.0; 8];
    great_circle_lengths(&points, &ends, 1737400.0, &mut lengths).unwrap();
    let mut start = 0;
    for (i, &end) in ends.iter().enumerate() {
        let one = great_circle_length(&points[start..end], 1737400.0).unwrap();
        assert_eq!(lengths[i].to_bits(), one.to_bits());
        start = end;
    }
}

#[test]
fn triangle_inequality_holds_through_a_third_point() {
    let a = track(21, 3, 170.0);
    let via = great_circle_length(&a, 1.0).unwrap();
    assert!(great_circle_length(&[a[0], a[2]], 1.0).unwrap() <= via + 1e-15);
}

#[test]
fn plain_and_tuned_agree_bit_for_bit_errors_included() {
    let mut r = Random(0xD15_7A2C);
    for round in 0..200 {
        let n = r.below(40) as usize;
        // Mostly valid, now and then just out of range.
        let points: Vec<_> = (0..n)
            .map(|_| {
                at(
                    r.below(18200001) as f64 / 100000.0 - 91.0,
                    r.below(108200001) as f64 / 100000.0 - 541.0,
                )
            })
            .collect();
        let mut ends = Vec::new();
        let mut end = 0;
        while end < n {
            end = n.min(end + r.below(6) as usize);
            ends.push(end);
        }
        let radius = if round % 50 == 7 { 1e308 } else { 6371008.8 };
        let (mut a, mut b) = (vec![-1.0; ends.len()], vec![-2.0; ends.len()]);
        let ra = great_circle_lengths(&points, &ends, radius, &mut a);
        let rb = plain::great_circle_lengths(&points, &ends, radius, &mut b);
        assert_eq!(ra, rb);
        if ra.is_ok() {
            assert_eq!(
                a.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
                b.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
            );
        }
    }
}
