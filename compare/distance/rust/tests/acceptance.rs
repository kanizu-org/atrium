// Written by compare/distance/cases.py from its table. Edit the table, not this file.
// The expected values come from the reference, so some equal constants such as PI / 2.
#![allow(clippy::approx_constant)]

use sphere_length::{GeoCoord, GreatCircleError, great_circle_length, great_circle_lengths, plain};

type Lengths = fn(&[GeoCoord], &[usize], f64, &mut [f64]) -> Result<(), GreatCircleError>;
const BOTH: [Lengths; 2] = [great_circle_lengths, plain::great_circle_lengths];

fn accept_length(points: &[GeoCoord], radius_m: f64, want: f64, tol: f64) {
    let got = great_circle_length(points, radius_m).unwrap();
    assert!(
        (got - want).abs() <= tol,
        "got {got}, want {want} within {tol}"
    );
    for lengths in BOTH {
        let mut out = [0.0];
        lengths(points, &[points.len()], radius_m, &mut out).unwrap();
        assert_eq!(out[0].to_bits(), got.to_bits());
    }
}

fn accept_zero(points: &[GeoCoord], radius_m: f64) {
    assert_eq!(great_circle_length(points, radius_m), Ok(0.0));
    for lengths in BOTH {
        let mut out = [1.0];
        lengths(points, &[points.len()], radius_m, &mut out).unwrap();
        assert_eq!(out[0], 0.0);
    }
}

fn accept_error(points: &[GeoCoord], radius_m: f64, want: GreatCircleError) {
    assert_eq!(great_circle_length(points, radius_m), Err(want));
    for lengths in BOTH {
        assert_eq!(
            lengths(points, &[points.len()], radius_m, &mut [0.0]),
            Err(want)
        );
    }
}

fn accept_many(points: &[GeoCoord], ends: &[usize], radius_m: f64, want: &[f64], tol: &[f64]) {
    let mut first = vec![-1.0; ends.len()];
    great_circle_lengths(points, ends, radius_m, &mut first).unwrap();
    for i in 0..want.len() {
        assert!(
            (first[i] - want[i]).abs() <= tol[i],
            "{i}: got {}, want {}",
            first[i],
            want[i]
        );
    }
    let mut second = vec![-1.0; ends.len()];
    plain::great_circle_lengths(points, ends, radius_m, &mut second).unwrap();
    assert_eq!(
        first.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
        second.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
    );
}

fn accept_many_error(
    points: &[GeoCoord],
    ends: &[usize],
    radius_m: f64,
    out_len: usize,
    want: GreatCircleError,
) {
    for lengths in BOTH {
        assert_eq!(
            lengths(points, ends, radius_m, &mut vec![0.0; out_len]),
            Err(want)
        );
    }
}

/// no points
#[test]
fn great_circle_no_points() {
    let points: [GeoCoord; 0] = [];
    accept_zero(&points, 6371008.8);
}

/// one point
#[test]
fn great_circle_one_point() {
    let points = [GeoCoord {
        lat_deg: 51.5074,
        lon_deg: -0.1278,
        height_m: 0.0,
    }];
    accept_zero(&points, 6371008.8);
}

/// two equal points
#[test]
fn great_circle_two_equal_points() {
    let points = [
        GeoCoord {
            lat_deg: 51.5074,
            lon_deg: -0.1278,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 51.5074,
            lon_deg: -0.1278,
            height_m: 0.0,
        },
    ];
    accept_zero(&points, 6371008.8);
}

/// a point repeated in a track
#[test]
fn great_circle_a_point_repeated_in_a_track() {
    let points = [
        GeoCoord {
            lat_deg: 48.8566,
            lon_deg: 2.3522,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 51.5074,
            lon_deg: -0.1278,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 51.5074,
            lon_deg: -0.1278,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 48.8566,
            lon_deg: 2.3522,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 6371008.8, 687113.0697617666, 1.91130264e-07);
}

/// negative zero latitude and longitude
#[test]
fn great_circle_negative_zero_latitude_and_longitude() {
    let points = [
        GeoCoord {
            lat_deg: -0.0,
            lon_deg: -0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
    ];
    accept_zero(&points, 6371008.8);
}

/// height is ignored, even NaN
#[test]
fn great_circle_height_is_ignored_even_nan() {
    let points = [
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 20.0,
            height_m: f64::NAN,
        },
        GeoCoord {
            lat_deg: 11.0,
            lon_deg: 21.0,
            height_m: -1.0e+300,
        },
    ];
    accept_length(&points, 6371008.8, 155941.4301963512, 6.3710088e-08);
}

/// quarter of the equator
#[test]
fn great_circle_quarter_of_the_equator() {
    let points = [
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 90.0,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 6371008.8, 10007557.221017962, 6.3710088e-08);
}

/// quarter of a meridian on a unit sphere
#[test]
fn great_circle_quarter_of_a_meridian_on_a_unit_sphere() {
    let points = [
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 30.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 90.0,
            lon_deg: 30.0,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 1.0, 1.5707963267948966, 1.0e-14);
}

/// pole to pole
#[test]
fn great_circle_pole_to_pole() {
    let points = [
        GeoCoord {
            lat_deg: 90.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -90.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 6378137.0, 20037508.342789244, 6.378137e-08);
}

/// opposite points on the equator
#[test]
fn great_circle_opposite_points_on_the_equator() {
    let points = [
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: -90.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 90.0,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 6371008.8, 20015114.442035925, 6.3710088e-08);
}

/// opposite points off the equator
#[test]
fn great_circle_opposite_points_off_the_equator() {
    let points = [
        GeoCoord {
            lat_deg: 41.0,
            lon_deg: -3.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -41.0,
            lon_deg: 176.5,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 6371008.8, 20015114.442035925, 6.3710088e-08);
}

/// nearly opposite points
#[test]
fn great_circle_nearly_opposite_points() {
    let points = [
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 1.0e-07,
            lon_deg: 179.9999999,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 6371008.8, 20015114.426310565, 6.3710088e-08);
}

/// one tenth of a millimetre
#[test]
fn great_circle_one_tenth_of_a_millimetre() {
    let points = [
        GeoCoord {
            lat_deg: 45.0,
            lon_deg: 7.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 45.000000001,
            lon_deg: 7.0,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 6371008.8, 0.00011119469438957254, 6.3710088e-08);
}

/// a micro-degree east near the pole
#[test]
fn great_circle_a_micro_degree_east_near_the_pole() {
    let points = [
        GeoCoord {
            lat_deg: 89.999,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 89.999,
            lon_deg: 1.0e-06,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 6371008.8, 1.9407202620051516e-06, 6.3710088e-08);
}

/// both points at the north pole, different longitudes
#[test]
fn great_circle_both_points_at_the_north_pole_different_longitudes() {
    let points = [
        GeoCoord {
            lat_deg: 90.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 90.0,
            lon_deg: 120.0,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 6371008.8, 2.5339931756757263e-53, 6.3710088e-08);
}

/// south pole to a point
#[test]
fn great_circle_south_pole_to_a_point() {
    let points = [
        GeoCoord {
            lat_deg: -90.0,
            lon_deg: 45.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -30.0,
            lon_deg: -100.0,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 6371008.8, 6671704.814011974, 6.3710088e-08);
}

/// octant triangle, closed
#[test]
fn great_circle_octant_triangle_closed() {
    let points = [
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 90.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 90.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 6371008.8, 30022671.663053885, 1.91130264e-07);
}

/// across the antimeridian
#[test]
fn great_circle_across_the_antimeridian() {
    let points = [
        GeoCoord {
            lat_deg: -17.7,
            lon_deg: 179.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -17.7,
            lon_deg: -179.5,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 6371008.8, 105931.14555769262, 6.3710088e-08);
}

/// across the antimeridian, unwrapped
#[test]
fn great_circle_across_the_antimeridian_unwrapped() {
    let points = [
        GeoCoord {
            lat_deg: -17.7,
            lon_deg: 179.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -17.7,
            lon_deg: 180.5,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 6371008.8, 105931.14555769262, 6.3710088e-08);
}

/// longitude 0 to 360 convention
#[test]
fn great_circle_longitude_0_to_360_convention() {
    let points = [
        GeoCoord {
            lat_deg: -33.9,
            lon_deg: 18.4,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 51.5,
            lon_deg: 359.9,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 6371008.8, 9666558.036350789, 6.3710088e-08);
}

/// same place at lon -180 and 180
#[test]
fn great_circle_same_place_at_lon_180_and_180() {
    let points = [
        GeoCoord {
            lat_deg: 12.0,
            lon_deg: -180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 12.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 6371008.8, 5.72366762602989e-53, 6.3710088e-08);
}

/// longitude limits -540 and 540
#[test]
fn great_circle_longitude_limits_540_and_540() {
    let points = [
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: -540.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 540.0,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 6371008.8, 6.892339497689378e-53, 6.3710088e-08);
}

/// London to Paris
#[test]
fn great_circle_london_to_paris() {
    let points = [
        GeoCoord {
            lat_deg: 51.5074,
            lon_deg: -0.1278,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 48.8566,
            lon_deg: 2.3522,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 6371008.8, 343556.5348808833, 6.3710088e-08);
}

/// Tokyo to Nairobi
#[test]
fn great_circle_tokyo_to_nairobi() {
    let points = [
        GeoCoord {
            lat_deg: 35.6762,
            lon_deg: 139.6503,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -1.2921,
            lon_deg: 36.8219,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 6371008.8, 11247960.602348631, 6.3710088e-08);
}

/// Sydney, Auckland, Santiago
#[test]
fn great_circle_sydney_auckland_santiago() {
    let points = [
        GeoCoord {
            lat_deg: -33.8688,
            lon_deg: 151.2093,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -36.8485,
            lon_deg: 174.7633,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -33.4489,
            lon_deg: -70.6693,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 6371008.8, 11825952.952967001, 1.27420176e-07);
}

/// Quito to Singapore
#[test]
fn great_circle_quito_to_singapore() {
    let points = [
        GeoCoord {
            lat_deg: -0.1807,
            lon_deg: -78.4678,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 1.3521,
            lon_deg: 103.8198,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 6378137.0, 19751432.99742956, 6.378137e-08);
}

/// Reykjavik to Cape Town
#[test]
fn great_circle_reykjavik_to_cape_town() {
    let points = [
        GeoCoord {
            lat_deg: 64.1466,
            lon_deg: -21.9426,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -33.9249,
            lon_deg: 18.4241,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 6371008.8, 11463595.531266704, 6.3710088e-08);
}

/// a crater rim on Mars
#[test]
fn great_circle_a_crater_rim_on_mars() {
    let points = [
        GeoCoord {
            lat_deg: -4.5,
            lon_deg: 137.4,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -5.4,
            lon_deg: 137.8,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -5.9,
            lon_deg: 137.2,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -4.5,
            lon_deg: 137.4,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 3389500.0, 187954.35590046964, 1.01685e-07);
}

/// lunar traverse
#[test]
fn great_circle_lunar_traverse() {
    let points = [
        GeoCoord {
            lat_deg: 20.19,
            lon_deg: 30.77,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 20.17,
            lon_deg: 30.8,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 20.16,
            lon_deg: 30.76,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 1737400.0, 2225.591002801983, 3.4748e-08);
}

/// parallel at 60 north in 720 steps
#[test]
fn great_circle_parallel_at_60_north_in_720_steps() {
    let points = [
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -179.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -179.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -178.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -178.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -177.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -177.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -176.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -176.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -175.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -175.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -174.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -174.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -173.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -173.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -172.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -172.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -171.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -171.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -170.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -170.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -169.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -169.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -168.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -168.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -167.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -167.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -166.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -166.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -165.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -165.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -164.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -164.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -163.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -163.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -162.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -162.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -161.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -161.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -160.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -160.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -159.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -159.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -158.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -158.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -157.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -157.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -156.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -156.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -155.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -155.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -154.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -154.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -153.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -153.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -152.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -152.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -151.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -151.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -150.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -150.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -149.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -149.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -148.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -148.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -147.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -147.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -146.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -146.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -145.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -145.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -144.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -144.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -143.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -143.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -142.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -142.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -141.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -141.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -140.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -140.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -139.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -139.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -138.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -138.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -137.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -137.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -136.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -136.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -135.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -135.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -134.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -134.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -133.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -133.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -132.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -132.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -131.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -131.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -130.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -130.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -129.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -129.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -128.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -128.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -127.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -127.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -126.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -126.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -125.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -125.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -124.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -124.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -123.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -123.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -122.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -122.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -121.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -121.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -120.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -120.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -119.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -119.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -118.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -118.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -117.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -117.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -116.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -116.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -115.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -115.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -114.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -114.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -113.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -113.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -112.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -112.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -111.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -111.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -110.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -110.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -109.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -109.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -108.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -108.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -107.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -107.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -106.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -106.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -105.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -105.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -104.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -104.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -103.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -103.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -102.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -102.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -101.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -101.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -100.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -100.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -99.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -99.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -98.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -98.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -97.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -97.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -96.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -96.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -95.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -95.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -94.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -94.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -93.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -93.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -92.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -92.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -91.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -91.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -90.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -90.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -89.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -89.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -88.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -88.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -87.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -87.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -86.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -86.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -85.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -85.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -84.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -84.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -83.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -83.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -82.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -82.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -81.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -81.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -80.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -80.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -79.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -79.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -78.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -78.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -77.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -77.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -76.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -76.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -75.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -75.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -74.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -74.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -73.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -73.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -72.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -72.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -71.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -71.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -70.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -70.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -69.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -69.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -68.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -68.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -67.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -67.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -66.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -66.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -65.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -65.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -64.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -64.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -63.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -63.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -62.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -62.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -61.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -61.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -60.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -60.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -59.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -59.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -58.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -58.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -57.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -57.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -56.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -56.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -55.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -55.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -54.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -54.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -53.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -53.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -52.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -52.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -51.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -51.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -50.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -50.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -49.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -49.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -48.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -48.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -47.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -47.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -46.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -46.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -45.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -45.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -44.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -44.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -43.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -43.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -42.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -42.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -41.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -41.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -40.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -40.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -39.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -39.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -38.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -38.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -37.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -37.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -36.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -36.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -35.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -35.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -34.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -34.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -33.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -33.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -32.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -32.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -31.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -31.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -30.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -30.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -29.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -29.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -28.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -28.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -27.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -27.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -26.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -26.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -25.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -25.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -24.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -24.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -23.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -23.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -22.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -22.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -21.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -21.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -20.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -20.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -19.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -19.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -18.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -18.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -17.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -17.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -16.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -16.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -15.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -15.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -14.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -14.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -13.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -13.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -12.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -12.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -11.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -11.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -10.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -10.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -9.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -9.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -8.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -8.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -7.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -7.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -6.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -6.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -5.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -5.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -4.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -4.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -3.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -3.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -2.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -2.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -1.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -1.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: -0.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 0.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 1.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 1.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 2.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 2.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 3.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 3.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 4.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 4.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 5.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 5.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 6.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 6.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 7.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 7.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 8.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 8.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 9.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 9.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 10.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 10.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 11.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 11.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 12.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 12.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 13.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 13.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 14.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 14.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 15.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 15.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 16.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 16.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 17.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 17.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 18.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 18.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 19.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 19.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 20.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 20.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 21.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 21.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 22.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 22.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 23.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 23.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 24.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 24.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 25.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 25.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 26.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 26.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 27.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 27.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 28.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 28.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 29.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 29.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 30.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 30.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 31.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 31.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 32.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 32.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 33.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 33.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 34.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 34.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 35.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 35.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 36.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 36.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 37.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 37.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 38.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 38.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 39.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 39.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 40.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 40.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 41.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 41.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 42.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 42.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 43.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 43.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 44.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 44.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 45.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 45.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 46.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 46.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 47.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 47.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 48.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 48.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 49.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 49.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 50.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 50.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 51.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 51.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 52.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 52.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 53.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 53.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 54.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 54.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 55.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 55.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 56.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 56.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 57.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 57.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 58.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 58.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 59.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 59.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 60.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 60.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 61.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 61.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 62.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 62.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 63.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 63.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 64.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 64.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 65.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 65.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 66.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 66.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 67.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 67.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 68.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 68.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 69.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 69.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 70.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 70.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 71.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 71.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 72.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 72.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 73.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 73.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 74.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 74.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 75.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 75.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 76.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 76.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 77.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 77.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 78.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 78.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 79.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 79.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 80.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 80.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 81.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 81.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 82.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 82.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 83.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 83.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 84.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 84.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 85.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 85.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 86.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 86.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 87.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 87.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 88.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 88.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 89.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 89.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 90.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 90.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 91.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 91.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 92.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 92.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 93.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 93.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 94.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 94.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 95.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 95.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 96.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 96.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 97.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 97.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 98.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 98.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 99.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 99.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 100.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 100.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 101.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 101.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 102.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 102.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 103.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 103.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 104.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 104.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 105.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 105.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 106.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 106.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 107.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 107.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 108.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 108.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 109.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 109.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 110.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 110.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 111.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 111.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 112.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 112.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 113.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 113.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 114.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 114.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 115.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 115.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 116.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 116.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 117.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 117.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 118.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 118.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 119.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 119.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 120.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 120.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 121.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 121.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 122.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 122.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 123.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 123.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 124.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 124.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 125.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 125.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 126.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 126.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 127.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 127.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 128.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 128.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 129.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 129.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 130.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 130.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 131.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 131.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 132.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 132.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 133.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 133.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 134.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 134.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 135.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 135.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 136.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 136.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 137.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 137.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 138.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 138.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 139.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 139.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 140.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 140.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 141.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 141.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 142.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 142.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 143.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 143.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 144.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 144.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 145.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 145.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 146.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 146.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 147.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 147.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 148.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 148.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 149.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 149.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 150.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 150.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 151.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 151.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 152.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 152.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 153.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 153.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 154.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 154.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 155.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 155.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 156.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 156.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 157.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 157.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 158.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 158.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 159.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 159.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 160.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 160.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 161.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 161.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 162.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 162.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 163.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 163.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 164.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 164.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 165.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 165.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 166.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 166.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 167.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 167.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 168.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 168.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 169.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 169.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 170.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 170.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 171.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 171.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 172.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 172.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 173.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 173.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 174.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 174.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 175.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 175.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 176.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 176.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 177.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 177.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 178.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 178.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 179.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 179.5,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 60.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
    ];
    accept_length(
        &points,
        6371008.8,
        20015066.809537698,
        4.5871263359999995e-05,
    );
}

/// seeded GPS track, 200 points
#[test]
fn great_circle_seeded_gps_track_200_points() {
    let points = [
        GeoCoord {
            lat_deg: 47.37,
            lon_deg: 8.54,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3698214,
            lon_deg: 8.5403559,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.369708,
            lon_deg: 8.540766,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3696964,
            lon_deg: 8.5412086,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3696619,
            lon_deg: 8.5416486,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3696763,
            lon_deg: 8.5420911,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3697207,
            lon_deg: 8.5425292,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3698826,
            lon_deg: 8.5429021,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3700524,
            lon_deg: 8.5432672,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3702133,
            lon_deg: 8.5436411,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3704054,
            lon_deg: 8.5439814,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3706072,
            lon_deg: 8.5443092,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3707801,
            lon_deg: 8.5446712,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3709093,
            lon_deg: 8.5450709,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3711395,
            lon_deg: 8.545355,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3711552,
            lon_deg: 8.5457973,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3711048,
            lon_deg: 8.546234,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3709365,
            lon_deg: 8.5466008,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3707929,
            lon_deg: 8.5469896,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3706849,
            lon_deg: 8.5474029,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3706103,
            lon_deg: 8.547832,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3704366,
            lon_deg: 8.5481931,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3702545,
            lon_deg: 8.5485451,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3700324,
            lon_deg: 8.5488429,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3697965,
            lon_deg: 8.5491166,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3695599,
            lon_deg: 8.5493889,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3693103,
            lon_deg: 8.5496347,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3691246,
            lon_deg: 8.5499826,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3689223,
            lon_deg: 8.5503096,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3686801,
            lon_deg: 8.5505711,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3685019,
            lon_deg: 8.5509274,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.368382,
            lon_deg: 8.5513334,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3683405,
            lon_deg: 8.5517721,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3683508,
            lon_deg: 8.5522148,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3684445,
            lon_deg: 8.5526356,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3685886,
            lon_deg: 8.5530241,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3684378,
            lon_deg: 8.553407,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3681703,
            lon_deg: 8.5536076,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.367905,
            lon_deg: 8.5538142,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3676498,
            lon_deg: 8.5540472,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.367442,
            lon_deg: 8.5543667,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3672275,
            lon_deg: 8.5546764,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3669684,
            lon_deg: 8.5548997,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3666691,
            lon_deg: 8.5549288,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3663726,
            lon_deg: 8.5548615,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3660876,
            lon_deg: 8.5550001,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3657877,
            lon_deg: 8.5549904,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3655319,
            lon_deg: 8.5552216,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3652323,
            lon_deg: 8.5552461,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3649327,
            lon_deg: 8.555268,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3646332,
            lon_deg: 8.5552935,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3643349,
            lon_deg: 8.5552461,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3641144,
            lon_deg: 8.5549458,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3638154,
            lon_deg: 8.5549816,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3635163,
            lon_deg: 8.5549477,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3632163,
            lon_deg: 8.5549552,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3629167,
            lon_deg: 8.5549315,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3626305,
            lon_deg: 8.5550643,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3623978,
            lon_deg: 8.5553438,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3621682,
            lon_deg: 8.5556287,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3619159,
            lon_deg: 8.5558684,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3617427,
            lon_deg: 8.55623,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3614547,
            lon_deg: 8.5563539,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.361166,
            lon_deg: 8.5564746,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3608928,
            lon_deg: 8.5566576,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3606193,
            lon_deg: 8.5568394,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3603313,
            lon_deg: 8.5569637,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3600382,
            lon_deg: 8.5568698,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3597631,
            lon_deg: 8.556693,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.359512,
            lon_deg: 8.5564505,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3593313,
            lon_deg: 8.556097,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3591097,
            lon_deg: 8.5557985,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3589014,
            lon_deg: 8.5554799,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3586891,
            lon_deg: 8.5551669,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3584462,
            lon_deg: 8.554907,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3581881,
            lon_deg: 8.5546814,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3579138,
            lon_deg: 8.5545019,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.357622,
            lon_deg: 8.5543988,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3573386,
            lon_deg: 8.5542536,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3570469,
            lon_deg: 8.5541505,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3568916,
            lon_deg: 8.5537715,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3567585,
            lon_deg: 8.5533746,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3565651,
            lon_deg: 8.5530362,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3564092,
            lon_deg: 8.5526578,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3562199,
            lon_deg: 8.5523142,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3559465,
            lon_deg: 8.552132,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3557348,
            lon_deg: 8.5518182,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3555054,
            lon_deg: 8.5515327,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3552567,
            lon_deg: 8.5512851,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3550478,
            lon_deg: 8.5509673,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.354836,
            lon_deg: 8.5506538,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3546185,
            lon_deg: 8.5503487,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3545312,
            lon_deg: 8.5499251,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3544102,
            lon_deg: 8.5495198,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3543524,
            lon_deg: 8.5490853,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3543293,
            lon_deg: 8.5486438,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3543236,
            lon_deg: 8.548201,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3542601,
            lon_deg: 8.5477682,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3541644,
            lon_deg: 8.5473485,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3540058,
            lon_deg: 8.5469727,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.353806,
            lon_deg: 8.5466424,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.353508,
            lon_deg: 8.5465913,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3532247,
            lon_deg: 8.5464455,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3529252,
            lon_deg: 8.5464697,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3526252,
            lon_deg: 8.5464762,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3523271,
            lon_deg: 8.5464263,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3520272,
            lon_deg: 8.5464391,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3517447,
            lon_deg: 8.5462903,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3515543,
            lon_deg: 8.5459481,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3513865,
            lon_deg: 8.5455811,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3511711,
            lon_deg: 8.5452728,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3509971,
            lon_deg: 8.5449121,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3509488,
            lon_deg: 8.5444751,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3509557,
            lon_deg: 8.5440324,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3509408,
            lon_deg: 8.5435902,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3510952,
            lon_deg: 8.5432105,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.351198,
            lon_deg: 8.5427945,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3512278,
            lon_deg: 8.5423539,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3512008,
            lon_deg: 8.5419129,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3511937,
            lon_deg: 8.5414702,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3512021,
            lon_deg: 8.5410276,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3512743,
            lon_deg: 8.5405978,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3513315,
            lon_deg: 8.5401631,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3513693,
            lon_deg: 8.5397238,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3513408,
            lon_deg: 8.539283,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3513664,
            lon_deg: 8.5388418,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3512845,
            lon_deg: 8.5384158,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3511883,
            lon_deg: 8.5379964,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3511444,
            lon_deg: 8.5375584,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3510942,
            lon_deg: 8.5371218,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3510115,
            lon_deg: 8.5366962,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3509438,
            lon_deg: 8.5362648,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3509896,
            lon_deg: 8.5358272,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3511069,
            lon_deg: 8.5354196,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.351128,
            lon_deg: 8.5349779,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3511112,
            lon_deg: 8.5345358,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.351281,
            lon_deg: 8.5341708,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3514547,
            lon_deg: 8.5338097,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3516409,
            lon_deg: 8.5334626,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3518179,
            lon_deg: 8.533105,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3520626,
            lon_deg: 8.532849,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3523337,
            lon_deg: 8.5326592,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.352613,
            lon_deg: 8.5324975,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3528537,
            lon_deg: 8.5322334,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3531353,
            lon_deg: 8.5320806,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3534315,
            lon_deg: 8.5320103,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3537312,
            lon_deg: 8.5320324,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3539603,
            lon_deg: 8.5323182,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.354256,
            lon_deg: 8.5323926,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3545549,
            lon_deg: 8.532355,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3548226,
            lon_deg: 8.5321551,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3550684,
            lon_deg: 8.5319011,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3552989,
            lon_deg: 8.5316177,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3555398,
            lon_deg: 8.5313538,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3557829,
            lon_deg: 8.5310942,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3560748,
            lon_deg: 8.5309923,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3563407,
            lon_deg: 8.5307872,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3566145,
            lon_deg: 8.5306062,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3568865,
            lon_deg: 8.5304194,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3571233,
            lon_deg: 8.5301475,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3573048,
            lon_deg: 8.5297949,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3574785,
            lon_deg: 8.5294338,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3575833,
            lon_deg: 8.5290188,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3577206,
            lon_deg: 8.5286251,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3578577,
            lon_deg: 8.5282312,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3578592,
            lon_deg: 8.5277884,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3578188,
            lon_deg: 8.5273495,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3578965,
            lon_deg: 8.5269218,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3578888,
            lon_deg: 8.5264791,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3578355,
            lon_deg: 8.5260433,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3576448,
            lon_deg: 8.5257014,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3575148,
            lon_deg: 8.5253023,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3573478,
            lon_deg: 8.5249344,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3571231,
            lon_deg: 8.5246409,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3568258,
            lon_deg: 8.5245824,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3565437,
            lon_deg: 8.5244316,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3562459,
            lon_deg: 8.5243779,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.355957,
            lon_deg: 8.5242587,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.355671,
            lon_deg: 8.5243924,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3554384,
            lon_deg: 8.5246722,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3552449,
            lon_deg: 8.5250105,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3551257,
            lon_deg: 8.5254169,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3549381,
            lon_deg: 8.5257625,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3547736,
            lon_deg: 8.5261328,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.354629,
            lon_deg: 8.5265208,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3546604,
            lon_deg: 8.5269612,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3548827,
            lon_deg: 8.5272586,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3550217,
            lon_deg: 8.527651,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3552398,
            lon_deg: 8.5279552,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.355518,
            lon_deg: 8.5281208,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3557477,
            lon_deg: 8.5284057,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3560221,
            lon_deg: 8.5285848,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3563121,
            lon_deg: 8.5286981,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3565964,
            lon_deg: 8.5288395,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3568892,
            lon_deg: 8.5289355,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3571821,
            lon_deg: 8.5290315,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.357479,
            lon_deg: 8.5290954,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3577764,
            lon_deg: 8.5290372,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3580596,
            lon_deg: 8.5288913,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 47.3583481,
            lon_deg: 8.5287697,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 6371008.8, 6638.337516533848, 1.2678307512e-05);
}

/// seeded voyage over the south pole and the antimeridian
#[test]
fn great_circle_seeded_voyage_over_the_south_pole_and_the_antimeridian() {
    let points = [
        GeoCoord {
            lat_deg: -70.0,
            lon_deg: 170.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -70.3676602,
            lon_deg: 168.9914384,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -70.8565589,
            lon_deg: 168.6719349,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -71.2479652,
            lon_deg: 167.7041127,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -71.6873668,
            lon_deg: 166.9447528,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -72.110532,
            lon_deg: 166.0777441,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -72.5425389,
            lon_deg: 165.2386242,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -73.0349405,
            lon_deg: 165.536227,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -73.5348355,
            lon_deg: 165.5723673,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -73.9947808,
            lon_deg: 166.2835389,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -74.296735,
            lon_deg: 167.7559904,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -74.6896759,
            lon_deg: 168.9269507,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -75.1407018,
            lon_deg: 169.7685068,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -75.5934594,
            lon_deg: 170.621226,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -76.0924846,
            lon_deg: 170.7510637,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -76.5896764,
            lon_deg: 170.9792332,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -77.085594,
            lon_deg: 171.2645341,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -77.5840944,
            lon_deg: 171.4445045,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -78.0776964,
            lon_deg: 171.0585539,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -78.4897254,
            lon_deg: 169.6390513,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -78.9601253,
            lon_deg: 168.7539948,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -79.3629373,
            lon_deg: 167.1492594,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -79.5960413,
            lon_deg: 164.6998175,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -79.7039012,
            lon_deg: 161.9682483,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -79.6535093,
            lon_deg: 159.1984665,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -79.596899,
            lon_deg: 156.4472986,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -79.5339453,
            lon_deg: 153.7167017,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -79.4013695,
            lon_deg: 151.095547,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -79.3416761,
            lon_deg: 148.4114756,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -79.1923868,
            lon_deg: 145.8666095,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -78.7388892,
            lon_deg: 144.7883124,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -78.2559865,
            lon_deg: 144.1514137,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -77.8036987,
            lon_deg: 143.1424435,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -77.3052127,
            lon_deg: 142.9655167,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -76.8121982,
            lon_deg: 142.6004553,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -76.3285334,
            lon_deg: 142.0641363,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -75.87592,
            lon_deg: 141.1934613,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -75.375948,
            lon_deg: 141.1725187,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -74.8837707,
            lon_deg: 140.834686,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -74.4322841,
            lon_deg: 141.6352327,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -73.9563745,
            lon_deg: 142.1900343,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -73.4690863,
            lon_deg: 142.5837592,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -73.0295186,
            lon_deg: 143.4001457,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -72.6117213,
            lon_deg: 144.3192603,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -72.2381388,
            lon_deg: 145.4086123,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -71.9514177,
            lon_deg: 146.7307303,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -71.7075064,
            lon_deg: 148.1213509,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -71.4550472,
            lon_deg: 149.4783245,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -71.1961836,
            lon_deg: 150.8054568,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -70.8882925,
            lon_deg: 152.0087096,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -70.4940452,
            lon_deg: 152.9296931,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -70.0456961,
            lon_deg: 153.5782148,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -69.7646661,
            lon_deg: 154.7738663,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -69.3869465,
            lon_deg: 155.7044296,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -69.0197468,
            lon_deg: 156.6522368,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -68.5393193,
            lon_deg: 157.0308646,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -68.0672604,
            lon_deg: 157.4720861,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -67.8402206,
            lon_deg: 158.6531346,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -67.7479804,
            lon_deg: 159.9508437,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -67.8998891,
            lon_deg: 161.217011,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -68.0854405,
            lon_deg: 162.4610266,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -68.2858274,
            lon_deg: 163.699182,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -68.4642814,
            lon_deg: 164.9715703,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -68.6737405,
            lon_deg: 166.2199596,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -68.7503252,
            lon_deg: 167.5832469,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -68.809233,
            lon_deg: 168.9568375,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -68.8586036,
            lon_deg: 170.3363687,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -68.9969381,
            lon_deg: 171.6769343,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -69.161406,
            lon_deg: 173.004254,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -69.412365,
            lon_deg: 174.2340857,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -69.6391037,
            lon_deg: 175.5148921,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -69.8768708,
            lon_deg: 176.7933778,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -69.7798903,
            lon_deg: 178.2125488,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -69.811066,
            lon_deg: 179.6585142,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -69.7931758,
            lon_deg: -178.8948576,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -69.6647912,
            lon_deg: -177.504297,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -69.6796564,
            lon_deg: -176.0651259,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -69.7060016,
            lon_deg: -174.6255308,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -69.6616103,
            lon_deg: -173.1926277,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -69.6145332,
            lon_deg: -171.7636015,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -69.3198817,
            lon_deg: -170.6197368,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -69.0466759,
            lon_deg: -169.4487362,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -68.7475469,
            lon_deg: -168.3434227,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -68.5001166,
            lon_deg: -167.1579193,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -68.2338924,
            lon_deg: -166.0165761,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -67.880851,
            lon_deg: -165.07625,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -67.6692447,
            lon_deg: -163.8839565,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -67.5704237,
            lon_deg: -162.5993536,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -67.4067174,
            lon_deg: -161.3696383,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -67.4072622,
            lon_deg: -160.06816,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -67.3219046,
            lon_deg: -158.7903596,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -67.1877237,
            lon_deg: -157.5480516,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -67.1728621,
            lon_deg: -156.2598024,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -67.1846348,
            lon_deg: -154.9707118,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -67.2505711,
            lon_deg: -153.6890177,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -67.4473328,
            lon_deg: -152.4905345,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -67.7966788,
            lon_deg: -151.5439441,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -68.2038536,
            lon_deg: -150.7624113,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -68.609963,
            lon_deg: -149.9626729,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -69.0981027,
            lon_deg: -150.2661112,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -69.540883,
            lon_deg: -150.9305918,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -70.0324682,
            lon_deg: -151.198084,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -70.5288905,
            lon_deg: -151.3772069,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -71.0231472,
            lon_deg: -151.6095864,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -71.4485647,
            lon_deg: -152.4353343,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -71.8291014,
            lon_deg: -153.4753549,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -72.287211,
            lon_deg: -154.1338316,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -72.7614006,
            lon_deg: -154.6689028,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -73.227445,
            lon_deg: -155.2965245,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -73.6803455,
            lon_deg: -156.0504561,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -74.1411508,
            lon_deg: -156.7605932,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -74.6336224,
            lon_deg: -156.4343966,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -75.1279635,
            lon_deg: -156.1421323,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -75.619774,
            lon_deg: -156.5050162,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -76.0493567,
            lon_deg: -157.5662517,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -76.3444323,
            lon_deg: -159.2760045,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -76.6898175,
            lon_deg: -160.8463845,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -77.0228248,
            lon_deg: -162.5072528,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -77.4041087,
            lon_deg: -163.9904888,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -77.8311082,
            lon_deg: -165.2245718,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -78.2393936,
            lon_deg: -166.640617,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -78.6032061,
            lon_deg: -168.3763623,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -79.0299062,
            lon_deg: -169.7459509,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -79.457211,
            lon_deg: -168.3269426,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -79.9457775,
            lon_deg: -167.7179712,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -80.4267591,
            lon_deg: -168.5392749,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -80.891217,
            lon_deg: -167.3697576,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -81.2697971,
            lon_deg: -165.2178892,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -81.6790706,
            lon_deg: -163.2331991,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -82.0753156,
            lon_deg: -161.021408,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -82.3472819,
            lon_deg: -157.8707761,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -82.5858278,
            lon_deg: -154.4654467,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -82.9418371,
            lon_deg: -151.608274,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -83.354013,
            lon_deg: -149.1626849,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -83.8202763,
            lon_deg: -147.4854455,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -84.2828892,
            lon_deg: -149.3898263,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -84.7553048,
            lon_deg: -151.1815328,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -85.2534009,
            lon_deg: -151.7083304,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -85.7465863,
            lon_deg: -150.5991079,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -86.2329942,
            lon_deg: -148.8366816,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -86.7291806,
            lon_deg: -147.7563869,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -87.2195339,
            lon_deg: -145.8015412,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -87.6938748,
            lon_deg: -148.9638664,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -88.129562,
            lon_deg: -153.8700545,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -88.6068526,
            lon_deg: -156.8495576,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.0636397,
            lon_deg: -160.9162807,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.561789,
            lon_deg: -160.0566757,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -157.706732,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -151.6252724,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -145.6817062,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -137.7191926,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -129.3599402,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -119.956902,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.8179767,
            lon_deg: -110.0923761,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.7588104,
            lon_deg: -100.1626359,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.6548528,
            lon_deg: -90.3811674,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.4406933,
            lon_deg: -81.3448914,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.4240494,
            lon_deg: -71.3504334,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.3349893,
            lon_deg: -61.5103459,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.2263091,
            lon_deg: -51.749432,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.1068094,
            lon_deg: -42.0392346,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -88.8851061,
            lon_deg: -33.0760293,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -88.6341893,
            lon_deg: -24.4263874,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -88.3183047,
            lon_deg: -16.6748219,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -87.9034426,
            lon_deg: -11.0930849,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -87.5439344,
            lon_deg: -4.143155,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -87.0782578,
            lon_deg: -0.5714132,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -86.6290096,
            lon_deg: 3.1613569,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -86.1379492,
            lon_deg: 4.5588332,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -85.6411815,
            lon_deg: 3.8120028,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -85.2023591,
            lon_deg: 0.9465682,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -84.7359239,
            lon_deg: -1.0165217,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -84.3272616,
            lon_deg: -3.931034,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -83.8467592,
            lon_deg: -5.2209724,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -83.4933499,
            lon_deg: -8.3422395,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -83.2645875,
            lon_deg: -12.1330062,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -83.4046551,
            lon_deg: -16.3119643,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -83.3721106,
            lon_deg: -20.6347579,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -83.3884489,
            lon_deg: -24.9750758,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -83.4929136,
            lon_deg: -29.2897514,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -83.6135288,
            lon_deg: -33.6520213,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -83.5526682,
            lon_deg: -38.0716746,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -83.7845087,
            lon_deg: -42.1633777,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -84.1875478,
            lon_deg: -45.0852416,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -84.5703329,
            lon_deg: -48.4847696,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -84.9810382,
            lon_deg: -51.7443824,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -85.4768199,
            lon_deg: -52.566209,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -85.941824,
            lon_deg: -55.1629453,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -86.2766872,
            lon_deg: -60.8807379,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -86.7271276,
            lon_deg: -64.6822488,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -87.213613,
            lon_deg: -66.9915295,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -87.7090271,
            lon_deg: -65.6402507,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -88.2079809,
            lon_deg: -66.2868061,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -88.7037153,
            lon_deg: -67.5902585,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.1826712,
            lon_deg: -64.7196363,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.6597024,
            lon_deg: -61.7235522,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -58.0695254,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -56.0758126,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -56.8004338,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -56.2872205,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -54.0844382,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -50.301364,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -43.2850941,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -38.9310736,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -35.3860322,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -31.9805738,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -29.5209443,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -28.788185,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -30.0020075,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -32.0248058,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -35.7566666,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -42.2731641,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -49.3367631,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -53.9808678,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -60.9056208,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -66.3720364,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -70.8086429,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -75.3252791,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -79.7862184,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -82.3723047,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -86.2421869,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -88.9296647,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -92.373152,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -97.1110237,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -99.4919496,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -105.4921039,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -112.2087769,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -120.8739142,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -130.3933123,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -139.0617081,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -148.8872191,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.7293726,
            lon_deg: -158.2869277,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.6277404,
            lon_deg: -168.0781664,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.763614,
            lon_deg: -177.7018529,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.767536,
            lon_deg: 172.2984548,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.8611158,
            lon_deg: 162.4751596,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: 153.3155054,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: 143.4426018,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.8228221,
            lon_deg: 133.5624487,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: 124.9770463,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: 118.2470511,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: 109.1570039,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: 100.4392302,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: 94.1353554,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: 84.8403644,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: 75.1137661,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: 65.3851891,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: 57.2069339,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: 50.0961789,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: 41.377277,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: 31.5476296,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.879466,
            lon_deg: 21.556066,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: 11.6578193,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: 2.2242876,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -7.4679113,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.9,
            lon_deg: -16.4460094,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.7422986,
            lon_deg: -25.935588,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.859089,
            lon_deg: -35.658962,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.7168761,
            lon_deg: -45.245943,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.4205497,
            lon_deg: -53.3005225,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.2139034,
            lon_deg: -62.4065058,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -89.0312475,
            lon_deg: -71.7153581,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -88.5622365,
            lon_deg: -75.1811132,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -88.1686953,
            lon_deg: -81.3495913,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -87.7729386,
            lon_deg: -87.4611113,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -87.5118768,
            lon_deg: -95.9898096,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -87.0258804,
            lon_deg: -98.2545366,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -86.5831584,
            lon_deg: -102.1534285,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -86.1375071,
            lon_deg: -105.5188836,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -85.7311325,
            lon_deg: -109.4323583,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -85.3184229,
            lon_deg: -112.8906647,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -84.9825528,
            lon_deg: -117.1257123,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -84.7377104,
            lon_deg: -121.8790107,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -84.5561078,
            lon_deg: -126.7894136,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -84.1720077,
            lon_deg: -129.9418402,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -83.7807411,
            lon_deg: -132.8154154,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -83.4033253,
            lon_deg: -135.6702268,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -83.1126304,
            lon_deg: -139.0626503,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -82.8421084,
            lon_deg: -142.4373167,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -82.4077754,
            lon_deg: -144.312093,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -82.0336773,
            lon_deg: -146.7057462,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -81.6574452,
            lon_deg: -148.975469,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -81.2144751,
            lon_deg: -150.4937717,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -80.7146235,
            lon_deg: -150.418296,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -80.3547982,
            lon_deg: -148.346226,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -79.959019,
            lon_deg: -146.5937601,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -79.7115398,
            lon_deg: -144.161238,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -79.3065844,
            lon_deg: -142.5806901,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -78.922658,
            lon_deg: -140.9135545,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -78.4453037,
            lon_deg: -140.170825,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -77.9453044,
            lon_deg: -140.166914,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -77.4800987,
            lon_deg: -139.3215428,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -77.1035912,
            lon_deg: -137.8474482,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -76.6915332,
            lon_deg: -136.6171334,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -76.4023192,
            lon_deg: -134.8822893,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -76.0627882,
            lon_deg: -133.3584045,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -75.8097253,
            lon_deg: -131.5993082,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -75.4308007,
            lon_deg: -130.3024845,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -75.0322294,
            lon_deg: -129.1335958,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -74.5591466,
            lon_deg: -128.5257248,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 6371008.8, 12533451.268243687, 1.9049316312e-05);
}

/// tiny radius
#[test]
fn great_circle_tiny_radius() {
    let points = [
        GeoCoord {
            lat_deg: 51.5074,
            lon_deg: -0.1278,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 48.8566,
            lon_deg: 2.3522,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 0.001, 5.392498200298881e-05, 1.0e-17);
}

/// smallest radius, a quarter circle
#[test]
fn great_circle_smallest_radius_a_quarter_circle() {
    let points = [
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 90.0,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 5.0e-324, 1.0e-323, 5.0e-324);
}

/// half turns then tiny steps, which a plain sum drops
#[test]
fn great_circle_half_turns_then_tiny_steps_which_a_plain_sum_drops() {
    let points = [
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 1.5e-12,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 1.0, 402.1238596595197, 1.128e-11);
}

/// huge radius
#[test]
fn great_circle_huge_radius() {
    let points = [
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
    ];
    accept_length(&points, 1.0e+300, 6.283185307179586e+300, 2.0e+286);
}

/// zero radius
#[test]
fn great_circle_zero_radius() {
    let points = [
        GeoCoord {
            lat_deg: 51.5074,
            lon_deg: -0.1278,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 48.8566,
            lon_deg: 2.3522,
            height_m: 0.0,
        },
    ];
    accept_error(&points, 0.0, GreatCircleError::InvalidRadius);
}

/// negative radius
#[test]
fn great_circle_negative_radius() {
    let points: [GeoCoord; 0] = [];
    accept_error(&points, -6371008.8, GreatCircleError::InvalidRadius);
}

/// NaN radius
#[test]
fn great_circle_nan_radius() {
    let points = [GeoCoord {
        lat_deg: 51.5074,
        lon_deg: -0.1278,
        height_m: 0.0,
    }];
    accept_error(&points, f64::NAN, GreatCircleError::InvalidRadius);
}

/// infinite radius
#[test]
fn great_circle_infinite_radius() {
    let points = [
        GeoCoord {
            lat_deg: 51.5074,
            lon_deg: -0.1278,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 48.8566,
            lon_deg: 2.3522,
            height_m: 0.0,
        },
    ];
    accept_error(&points, f64::INFINITY, GreatCircleError::InvalidRadius);
}

/// radius is checked before points
#[test]
fn great_circle_radius_is_checked_before_points() {
    let points = [GeoCoord {
        lat_deg: f64::NAN,
        lon_deg: 0.0,
        height_m: 0.0,
    }];
    accept_error(&points, -1.0, GreatCircleError::InvalidRadius);
}

/// latitude above 90
#[test]
fn great_circle_latitude_above_90() {
    let points = [
        GeoCoord {
            lat_deg: 51.5074,
            lon_deg: -0.1278,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 90.0000001,
            lon_deg: 0.0,
            height_m: 0.0,
        },
    ];
    accept_error(
        &points,
        6371008.8,
        GreatCircleError::InvalidCoordinate { index: 1 },
    );
}

/// latitude below -90
#[test]
fn great_circle_latitude_below_90() {
    let points = [GeoCoord {
        lat_deg: -90.5,
        lon_deg: 0.0,
        height_m: 0.0,
    }];
    accept_error(
        &points,
        6371008.8,
        GreatCircleError::InvalidCoordinate { index: 0 },
    );
}

/// longitude past 540
#[test]
fn great_circle_longitude_past_540() {
    let points = [
        GeoCoord {
            lat_deg: 51.5074,
            lon_deg: -0.1278,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 48.8566,
            lon_deg: 2.3522,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 540.0001,
            height_m: 0.0,
        },
    ];
    accept_error(
        &points,
        6371008.8,
        GreatCircleError::InvalidCoordinate { index: 2 },
    );
}

/// longitude below -540
#[test]
fn great_circle_longitude_below_540() {
    let points = [
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: -541.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 51.5074,
            lon_deg: -0.1278,
            height_m: 0.0,
        },
    ];
    accept_error(
        &points,
        6371008.8,
        GreatCircleError::InvalidCoordinate { index: 0 },
    );
}

/// NaN latitude
#[test]
fn great_circle_nan_latitude() {
    let points = [
        GeoCoord {
            lat_deg: 51.5074,
            lon_deg: -0.1278,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 48.8566,
            lon_deg: 2.3522,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 35.6762,
            lon_deg: 139.6503,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: f64::NAN,
            lon_deg: 1.0,
            height_m: 0.0,
        },
    ];
    accept_error(
        &points,
        6371008.8,
        GreatCircleError::InvalidCoordinate { index: 3 },
    );
}

/// infinite longitude
#[test]
fn great_circle_infinite_longitude() {
    let points = [
        GeoCoord {
            lat_deg: 51.5074,
            lon_deg: -0.1278,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: -f64::INFINITY,
            height_m: 0.0,
        },
    ];
    accept_error(
        &points,
        6371008.8,
        GreatCircleError::InvalidCoordinate { index: 1 },
    );
}

/// lowest bad index wins
#[test]
fn great_circle_lowest_bad_index_wins() {
    let points = [
        GeoCoord {
            lat_deg: 51.5074,
            lon_deg: -0.1278,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: f64::NAN,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 95.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
    ];
    accept_error(
        &points,
        6371008.8,
        GreatCircleError::InvalidCoordinate { index: 1 },
    );
}

/// bad point after a long valid stretch
#[test]
fn great_circle_bad_point_after_a_long_valid_stretch() {
    let points = [
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: -180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: -172.8,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: -165.6,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: -158.4,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: -151.2,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: -144.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: -136.8,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: -129.6,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: -122.4,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: -115.2,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: -108.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: -100.8,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: -93.6,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: -86.4,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: -79.2,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: -72.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: -64.8,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: -57.599999999999994,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: -50.400000000000006,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: -43.19999999999999,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: -36.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: -28.80000000000001,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: -21.599999999999994,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: -14.400000000000006,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: -7.199999999999989,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 7.199999999999989,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 14.400000000000006,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 21.599999999999994,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 28.80000000000001,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 36.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 43.19999999999999,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 50.400000000000006,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 57.599999999999994,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 64.80000000000001,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 72.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 79.19999999999999,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 86.39999999999998,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 93.60000000000002,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 100.80000000000001,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 108.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 115.19999999999999,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 122.39999999999998,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 129.60000000000002,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 136.8,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 144.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 151.2,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 158.39999999999998,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 165.60000000000002,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 172.8,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 10.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: f64::NAN,
            height_m: 0.0,
        },
    ];
    accept_error(
        &points,
        6371008.8,
        GreatCircleError::InvalidCoordinate { index: 51 },
    );
}

/// length too large
#[test]
fn great_circle_length_too_large() {
    let points = [
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
    ];
    accept_error(&points, 1.0e+308, GreatCircleError::LengthOverflow);
}

/// bad point before an overflow
#[test]
fn great_circle_bad_point_before_an_overflow() {
    let points = [
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: f64::NAN,
            lon_deg: 0.0,
            height_m: 0.0,
        },
    ];
    accept_error(
        &points,
        1.0e+308,
        GreatCircleError::InvalidCoordinate { index: 3 },
    );
}

/// many: links of a small network
#[test]
fn great_circle_many_links_of_a_small_network() {
    let points = [
        GeoCoord {
            lat_deg: 51.5074,
            lon_deg: -0.1278,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 48.8566,
            lon_deg: 2.3522,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 48.8566,
            lon_deg: 2.3522,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 50.85,
            lon_deg: 4.35,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 52.37,
            lon_deg: 4.9,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 35.6762,
            lon_deg: 139.6503,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 35.6762,
            lon_deg: 139.6503,
            height_m: 0.0,
        },
    ];
    let ends = [2usize, 5usize, 7usize];
    accept_many(
        &points,
        &ends,
        6371008.8,
        &[343556.5348808833, 437111.56032053207, 0.0],
        &[6.3710088e-08, 1.27420176e-07, 6.3710088e-08],
    );
}

/// many: empty polylines among others
#[test]
fn great_circle_many_empty_polylines_among_others() {
    let points = [
        GeoCoord {
            lat_deg: -33.8688,
            lon_deg: 151.2093,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -36.8485,
            lon_deg: 174.7633,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -0.1807,
            lon_deg: -78.4678,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 64.1466,
            lon_deg: -21.9426,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: -33.9249,
            lon_deg: 18.4241,
            height_m: 0.0,
        },
    ];
    let ends = [0usize, 2usize, 2usize, 3usize, 5usize, 5usize];
    accept_many(
        &points,
        &ends,
        6371008.8,
        &[0.0, 2155901.3038313375, 0.0, 0.0, 11463595.531266704, 0.0],
        &[
            6.3710088e-08,
            6.3710088e-08,
            6.3710088e-08,
            6.3710088e-08,
            6.3710088e-08,
            6.3710088e-08,
        ],
    );
}

/// many: no polylines and no points
#[test]
fn great_circle_many_no_polylines_and_no_points() {
    let points: [GeoCoord; 0] = [];
    let ends: [usize; 0] = [];
    accept_many(&points, &ends, 6371008.8, &[], &[]);
}

/// many: every polyline empty
#[test]
fn great_circle_many_every_polyline_empty() {
    let points: [GeoCoord; 0] = [];
    let ends = [0usize, 0usize, 0usize];
    accept_many(
        &points,
        &ends,
        6371008.8,
        &[0.0, 0.0, 0.0],
        &[6.3710088e-08, 6.3710088e-08, 6.3710088e-08],
    );
}

/// many: lengths too short
#[test]
fn great_circle_many_lengths_too_short() {
    let points = [
        GeoCoord {
            lat_deg: 51.5074,
            lon_deg: -0.1278,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 48.8566,
            lon_deg: 2.3522,
            height_m: 0.0,
        },
    ];
    let ends = [2usize];
    accept_many_error(
        &points,
        &ends,
        6371008.8,
        0,
        GreatCircleError::BufferLengthMismatch {
            input_len: 1,
            output_len: 0,
        },
    );
}

/// many: lengths too long
#[test]
fn great_circle_many_lengths_too_long() {
    let points = [
        GeoCoord {
            lat_deg: 51.5074,
            lon_deg: -0.1278,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 48.8566,
            lon_deg: 2.3522,
            height_m: 0.0,
        },
    ];
    let ends = [2usize];
    accept_many_error(
        &points,
        &ends,
        6371008.8,
        2,
        GreatCircleError::BufferLengthMismatch {
            input_len: 1,
            output_len: 2,
        },
    );
}

/// many: ends go down
#[test]
fn great_circle_many_ends_go_down() {
    let points = [
        GeoCoord {
            lat_deg: 51.5074,
            lon_deg: -0.1278,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 48.8566,
            lon_deg: 2.3522,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 35.6762,
            lon_deg: 139.6503,
            height_m: 0.0,
        },
    ];
    let ends = [2usize, 1usize];
    accept_many_error(&points, &ends, 6371008.8, 2, GreatCircleError::BadEnds);
}

/// many: last end short of the points
#[test]
fn great_circle_many_last_end_short_of_the_points() {
    let points = [
        GeoCoord {
            lat_deg: 51.5074,
            lon_deg: -0.1278,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 48.8566,
            lon_deg: 2.3522,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 35.6762,
            lon_deg: 139.6503,
            height_m: 0.0,
        },
    ];
    let ends = [2usize];
    accept_many_error(&points, &ends, 6371008.8, 1, GreatCircleError::BadEnds);
}

/// many: last end past the points
#[test]
fn great_circle_many_last_end_past_the_points() {
    let points = [
        GeoCoord {
            lat_deg: 51.5074,
            lon_deg: -0.1278,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 48.8566,
            lon_deg: 2.3522,
            height_m: 0.0,
        },
    ];
    let ends = [3usize];
    accept_many_error(&points, &ends, 6371008.8, 1, GreatCircleError::BadEnds);
}

/// many: points but no ends
#[test]
fn great_circle_many_points_but_no_ends() {
    let points = [GeoCoord {
        lat_deg: 51.5074,
        lon_deg: -0.1278,
        height_m: 0.0,
    }];
    let ends: [usize; 0] = [];
    accept_many_error(&points, &ends, 6371008.8, 0, GreatCircleError::BadEnds);
}

/// many: radius before ends
#[test]
fn great_circle_many_radius_before_ends() {
    let points = [GeoCoord {
        lat_deg: 51.5074,
        lon_deg: -0.1278,
        height_m: 0.0,
    }];
    let ends = [5usize];
    accept_many_error(&points, &ends, f64::NAN, 1, GreatCircleError::InvalidRadius);
}

/// many: buffer before ends
#[test]
fn great_circle_many_buffer_before_ends() {
    let points = [GeoCoord {
        lat_deg: 51.5074,
        lon_deg: -0.1278,
        height_m: 0.0,
    }];
    let ends = [5usize];
    accept_many_error(
        &points,
        &ends,
        6371008.8,
        2,
        GreatCircleError::BufferLengthMismatch {
            input_len: 1,
            output_len: 2,
        },
    );
}

/// many: ends before points
#[test]
fn great_circle_many_ends_before_points() {
    let points = [GeoCoord {
        lat_deg: f64::NAN,
        lon_deg: 0.0,
        height_m: 0.0,
    }];
    let ends = [2usize];
    accept_many_error(&points, &ends, 6371008.8, 1, GreatCircleError::BadEnds);
}

/// many: bad point reported by its index in all points
#[test]
fn great_circle_many_bad_point_reported_by_its_index_in_all_points() {
    let points = [
        GeoCoord {
            lat_deg: 51.5074,
            lon_deg: -0.1278,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 48.8566,
            lon_deg: 2.3522,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 35.6762,
            lon_deg: 139.6503,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 600.0,
            height_m: 0.0,
        },
    ];
    let ends = [2usize, 4usize];
    accept_many_error(
        &points,
        &ends,
        6371008.8,
        2,
        GreatCircleError::InvalidCoordinate { index: 3 },
    );
}

/// many: bad point in a later polyline beats an overflow
#[test]
fn great_circle_many_bad_point_in_a_later_polyline_beats_an_overflow() {
    let points = [
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 91.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
    ];
    let ends = [4usize, 5usize];
    accept_many_error(
        &points,
        &ends,
        1.0e+308,
        2,
        GreatCircleError::InvalidCoordinate { index: 4 },
    );
}

/// many: overflow
#[test]
fn great_circle_many_overflow() {
    let points = [
        GeoCoord {
            lat_deg: 51.5074,
            lon_deg: -0.1278,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 0.0,
            height_m: 0.0,
        },
        GeoCoord {
            lat_deg: 0.0,
            lon_deg: 180.0,
            height_m: 0.0,
        },
    ];
    let ends = [1usize, 5usize];
    accept_many_error(
        &points,
        &ends,
        1.0e+308,
        2,
        GreatCircleError::LengthOverflow,
    );
}
