//! The same properties as `packages/marrow/label_tests.blood`, with the same shapes.

use marrow_label::{LabelError, LabelOptions, LabelPoint, Point2, label_point};

/// SplitMix64, as a number from 0 up to 1.
struct Random(u64);

impl Random {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) >> 11) as f64 / 9_007_199_254_740_992.0
    }
}

/// Appends a ring around `(cx, cy)` whose distance from there wanders between `low` and `high`.
fn push_blob(
    points: &mut Vec<Point2>,
    r: &mut Random,
    (cx, cy): (f64, f64),
    (low, high): (f64, f64),
    count: usize,
) {
    for i in 0..count {
        let angle = std::f64::consts::TAU * i as f64 / count as f64;
        let radius = low + (high - low) * r.next();
        points.push(Point2 {
            x: cx + radius * angle.cos(),
            y: cy + radius * angle.sin(),
        });
    }
}

fn find(points: &[Point2], ring_ends: &[usize], tolerance: f64, max_cells: u64) -> LabelPoint {
    label_point(
        points,
        ring_ends,
        LabelOptions {
            tolerance,
            max_cells,
        },
    )
    .unwrap()
}

/// Distance to the nearest edge, positive inside and negative outside.
fn signed_distance(points: &[Point2], ring_ends: &[usize], x: f64, y: f64) -> f64 {
    let (mut nearest, mut inside, mut start) = (f64::INFINITY, false, 0);
    for &end in ring_ends {
        for i in start..end {
            let (a, b) = (points[i], points[if i + 1 == end { start } else { i + 1 }]);
            let (ex, ey, px, py) = (b.x - a.x, b.y - a.y, x - a.x, y - a.y);
            inside ^= (a.y > y) != (b.y > y) && px < ex * py / ey;
            let t = ((px * ex + py * ey) / (ex * ex + ey * ey)).clamp(0.0, 1.0);
            nearest = nearest.min((px - t * ex).hypot(py - t * ey));
        }
        start = end;
    }
    if inside { nearest } else { -nearest }
}

#[test]
fn label_point_beats_every_sampled_point_less_the_gap() {
    for seed in 0..8 {
        let mut r = Random(seed);
        for _ in 0..10 {
            let mut points = Vec::new();
            push_blob(&mut points, &mut r, (1000.0, -500.0), (20.0, 60.0), 40);
            push_blob(&mut points, &mut r, (1000.0, -500.0), (2.0, 15.0), 9);
            let got = find(&points, &[40, 49], 0.01, 100_000);
            assert!((0.0..=0.01).contains(&got.gap));
            assert!(
                (signed_distance(&points, &[40, 49], got.point.x, got.point.y) - got.distance)
                    .abs()
                    < 1e-9
            );
            for _ in 0..200 {
                let x = 940.0 + 120.0 * r.next();
                let y = -560.0 + 120.0 * r.next();
                assert!(signed_distance(&points, &[40, 49], x, y) <= got.distance + got.gap + 1e-9);
            }
        }
    }
}

#[test]
fn label_point_follows_a_drawing_moved_to_map_coordinates_and_into_feet() {
    for seed in 0..8 {
        let mut points = Vec::new();
        push_blob(
            &mut points,
            &mut Random(seed ^ 0x5eed),
            (0.0, 0.0),
            (5.0, 30.0),
            25,
        );
        let here = find(&points, &[25], 0.001, 100_000);

        let moved: Vec<Point2> = points
            .iter()
            .map(|p| Point2 {
                x: p.x + 334_000.0,
                y: p.y + 6_250_000.0,
            })
            .collect();
        let there = find(&moved, &[25], 0.001, 100_000);
        assert!((there.distance - here.distance).abs() <= 0.001 + 1e-6);

        let feet = 3937.0 / 1200.0;
        let scaled: Vec<Point2> = points
            .iter()
            .map(|p| Point2 {
                x: p.x * feet,
                y: p.y * feet,
            })
            .collect();
        let in_feet = find(&scaled, &[25], 0.001 * feet, 100_000);
        assert!((in_feet.distance / feet - here.distance).abs() <= 0.001 + 1e-9);
    }
}

#[test]
fn label_point_keeps_to_max_cells() {
    let strip = [(0.0, 0.0), (900.0, 0.0), (900.0, 1.0), (0.0, 1.0)].map(|(x, y)| Point2 { x, y });
    let short = find(&strip, &[4], 1e-6, 100);
    let long = find(&strip, &[4], 1e-6, 20_000);
    assert!(short.distance == 0.5 && long.distance == 0.5);
    assert!(long.gap < short.gap && long.gap > 1e-6);
}

#[test]
fn points_on_a_line_have_no_label_point_whatever_the_rounding() {
    for seed in 0..8 {
        let mut r = Random(seed);
        for _ in 0..50 {
            let base = Point2 {
                x: 500_000.0 * r.next(),
                y: 4_000_000.0 * r.next(),
            };
            let (dx, dy) = (r.next() - 0.5, r.next() - 0.5);
            let line: Vec<Point2> = (0..5)
                .map(|_| 100.0 * r.next())
                .map(|along| Point2 {
                    x: base.x + along * dx,
                    y: base.y + along * dy,
                })
                .collect();
            let options = LabelOptions {
                tolerance: 0.01,
                max_cells: 100_000,
            };
            assert_eq!(
                label_point(&line, &[5], options),
                Err(LabelError::NoInterior)
            );
        }
    }
}
