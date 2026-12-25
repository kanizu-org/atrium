//! Acceptance tests for CHANGE.md. `best` is the exact largest distance of each shape.

use marrow_label::{LabelError, LabelOptions, Point2, label_point};

fn points_of(xy: &[(f64, f64)]) -> Vec<Point2> {
    xy.iter().map(|&(x, y)| Point2 { x, y }).collect()
}

fn l_shape() -> Vec<Point2> {
    points_of(&[(0.0, 0.0), (10.0, 0.0), (10.0, 4.0), (4.0, 4.0), (4.0, 10.0), (0.0, 10.0)])
}

fn holds(points: &[Point2], ends: &[usize], enough: f64, best: f64) -> bool {
    let Ok(got) = label_point(points, ends, LabelOptions { tolerance: 0.0001, max_cells: 100000, enough }) else {
        return false;
    };
    got.distance >= enough
        && got.distance <= best + 1.0e-9
        && got.gap.is_finite()
        && got.gap >= 0.0
        && got.distance + got.gap >= best - 1.0e-9
}

#[test]
fn enough_stops_early_with_a_true_gap() {
    for enough in [0.1, 0.5, 1.0, 1.5, 1.9, 2.0, 2.1, 2.2, 2.3, 2.34] {
        assert!(holds(&l_shape(), &[6], enough, 2.3431457505076194));
    }
}

#[test]
fn enough_really_stops_early() {
    let got = label_point(&l_shape(), &[6], LabelOptions { tolerance: 0.0001, max_cells: 100000, enough: 1.0 }).unwrap();
    assert!(got.gap > 0.0001);
    assert!(got.distance < 2.343);
}

#[test]
fn enough_starting_point_with_a_hole() {
    let points = points_of(&[(0.0, 0.0), (20.0, 0.0), (20.0, 10.0), (0.0, 10.0), (1.0, 2.0), (7.0, 2.0), (7.0, 8.0), (1.0, 8.0)]);
    for enough in [0.5, 2.0, 3.0, 4.0, 4.9] {
        assert!(holds(&points, &[4, 8], enough, 5.0));
    }
}

#[test]
fn enough_too_high_to_reach_changes_nothing() {
    let run = |enough| label_point(&l_shape(), &[6], LabelOptions { tolerance: 0.001, max_cells: 100000, enough }).unwrap();
    let (off, high) = (run(f64::INFINITY), run(50.0));
    assert_eq!(off, high);
    assert!(off.gap <= 0.001 && off.distance >= 2.342);
}

#[test]
fn enough_bad_values() {
    for enough in [0.0, -1.0, f64::NAN, f64::NEG_INFINITY] {
        let got = label_point(&l_shape(), &[6], LabelOptions { tolerance: 0.001, max_cells: 100000, enough });
        assert_eq!(got, Err(LabelError::InvalidOptions));
    }
}
