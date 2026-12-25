//! Plain-Rust implementation of the GSI / Kawase (2011) 5th-order Gauss-Krüger series
//! for Japan Plane Rectangular Coordinate Systems (JGD2011 / GRS80, Zones I–XIX).
//!
//! Written directly from the published formulas, with the same `GeoCoord` / `ProjectedCoord`
//! C layout as `transfuse` so it can be compiled both inside the benchmark binary and as a
//! standalone `cdylib` for apples-to-apples stripped library size measurement.

use std::f64::consts::PI;

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct GeoCoord {
    pub lat_deg: f64,
    pub lon_deg: f64,
    pub height_m: f64,
}

#[repr(C)]
#[derive(Copy, Clone, Debug, Default)]
pub struct ProjectedCoord {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

const GRS80_A: f64 = 6378137.0;
const GRS80_INV_F: f64 = 298.257222101;
const SCALE_FACTOR: f64 = 0.9999;

const N1: f64 = 1.0 / (2.0 * GRS80_INV_F - 1.0);
const N2: f64 = N1 * N1;
const N3: f64 = N2 * N1;
const N4: f64 = N2 * N2;
const N5: f64 = N4 * N1;
const N6: f64 = N3 * N3;

const ECCENTRICITY: f64 = 0.081819191042815792;

const MERIDIAN_A0: f64 = 1.0 + N2 / 4.0 + N4 / 64.0;
const MERIDIAN_A1: f64 = -1.5 * (N1 - N3 / 8.0 - N5 / 64.0);
const MERIDIAN_A2: f64 = (15.0 / 16.0) * (N2 - N4 / 4.0);
const MERIDIAN_A3: f64 = -(35.0 / 48.0) * (N3 - (5.0 / 16.0) * N5);
const MERIDIAN_A4: f64 = (315.0 / 512.0) * N4;
const MERIDIAN_A5: f64 = -(693.0 / 1280.0) * N5;

const MERIDIAN_SCALE: f64 = (SCALE_FACTOR * GRS80_A) / (1.0 + N1);
const A_BAR: f64 = MERIDIAN_SCALE * MERIDIAN_A0;

const ALPHA1: f64 =
    0.5 * N1 - (2.0 / 3.0) * N2 + (5.0 / 16.0) * N3 + (41.0 / 180.0) * N4 - (127.0 / 288.0) * N5;
const ALPHA2: f64 =
    (13.0 / 48.0) * N2 - (3.0 / 5.0) * N3 + (557.0 / 1440.0) * N4 + (281.0 / 630.0) * N5;
const ALPHA3: f64 = (61.0 / 240.0) * N3 - (103.0 / 140.0) * N4 + (15061.0 / 26880.0) * N5;
const ALPHA4: f64 = (49561.0 / 161280.0) * N4 - (179.0 / 168.0) * N5;
const ALPHA5: f64 = (34729.0 / 80640.0) * N5;

const BETA1: f64 =
    0.5 * N1 - (2.0 / 3.0) * N2 + (37.0 / 96.0) * N3 - (1.0 / 360.0) * N4 - (81.0 / 512.0) * N5;
const BETA2: f64 =
    (1.0 / 48.0) * N2 + (1.0 / 15.0) * N3 - (437.0 / 1440.0) * N4 + (46.0 / 105.0) * N5;
const BETA3: f64 = (17.0 / 480.0) * N3 - (37.0 / 840.0) * N4 - (209.0 / 4480.0) * N5;
const BETA4: f64 = (4397.0 / 161280.0) * N4 - (11.0 / 504.0) * N5;
const BETA5: f64 = (4583.0 / 161280.0) * N5;

const DELTA1: f64 = 2.0 * N1 - (2.0 / 3.0) * N2 - 2.0 * N3 + (116.0 / 45.0) * N4
    + (26.0 / 45.0) * N5
    - (2854.0 / 675.0) * N6;
const DELTA2: f64 = (7.0 / 3.0) * N2 - (8.0 / 5.0) * N3 - (227.0 / 45.0) * N4
    + (2704.0 / 315.0) * N5
    + (2323.0 / 945.0) * N6;
const DELTA3: f64 = (56.0 / 15.0) * N3 - (136.0 / 35.0) * N4 - (1262.0 / 105.0) * N5
    + (73814.0 / 2835.0) * N6;
const DELTA4: f64 = (4279.0 / 630.0) * N4 - (332.0 / 35.0) * N5 - (399572.0 / 14175.0) * N6;
const DELTA5: f64 = (4174.0 / 315.0) * N5 - (144838.0 / 6237.0) * N6;
const DELTA6: f64 = (601676.0 / 22275.0) * N6;

const DEG_TO_RAD: f64 = PI / 180.0;
const RAD_TO_DEG: f64 = 180.0 / PI;

const MAX_ABS_LAT_DEG: f64 = 85.0;
const MAX_ABS_DLON_DEG: f64 = 45.0;
const MAX_ABS_EASTING_M: f64 = 6_000_000.0;
const MAX_ABS_MERIDIAN_ARC_M: f64 = 10_000_000.0;
const INV_DOMAIN_EPS_DEG: f64 = 1.0e-6;

#[derive(Copy, Clone, Debug)]
pub struct ZoneParams {
    pub lon0_deg: f64,
    pub s_bar_origin: f64,
}

pub fn origin_deg(zone: u8) -> Option<(f64, f64)> {
    let pair = match zone {
        1 => (33.0, 129.5),
        2 => (33.0, 131.0),
        3 => (36.0, 132.0 + 10.0 / 60.0),
        4 => (33.0, 133.5),
        5 => (36.0, 134.0 + 20.0 / 60.0),
        6 => (36.0, 136.0),
        7 => (36.0, 137.0 + 10.0 / 60.0),
        8 => (36.0, 138.5),
        9 => (36.0, 139.0 + 50.0 / 60.0),
        10 => (40.0, 140.0 + 50.0 / 60.0),
        11 => (44.0, 140.25),
        12 => (44.0, 142.25),
        13 => (44.0, 144.25),
        14 => (26.0, 142.0),
        15 => (26.0, 127.5),
        16 => (26.0, 124.0),
        17 => (26.0, 131.0),
        18 => (20.0, 136.0),
        19 => (26.0, 154.0),
        _ => return None,
    };
    Some(pair)
}

#[inline]
fn wrap_delta_lon_deg(dlon_deg: f64) -> f64 {
    if dlon_deg > 180.0 {
        dlon_deg - 360.0
    } else if dlon_deg <= -180.0 {
        dlon_deg + 360.0
    } else {
        dlon_deg
    }
}

fn meridian_arc(phi_rad: f64) -> f64 {
    let (s2, c2) = (2.0 * phi_rad).sin_cos();
    let s4 = 2.0 * s2 * c2;
    let c4 = c2 * c2 - s2 * s2;
    let s6 = s4 * c2 + c4 * s2;
    let c6 = c4 * c2 - s4 * s2;
    let s8 = s6 * c2 + c6 * s2;
    let c8 = c6 * c2 - s6 * s2;
    let s10 = s8 * c2 + c8 * s2;

    MERIDIAN_SCALE
        * (MERIDIAN_A0 * phi_rad
            + MERIDIAN_A1 * s2
            + MERIDIAN_A2 * s4
            + MERIDIAN_A3 * s6
            + MERIDIAN_A4 * s8
            + MERIDIAN_A5 * s10)
}

pub fn zone_params(zone: u8) -> Option<ZoneParams> {
    let (lat0_deg, lon0_deg) = origin_deg(zone)?;
    Some(ZoneParams {
        lon0_deg,
        s_bar_origin: meridian_arc(lat0_deg * DEG_TO_RAD),
    })
}

pub fn forward_batch(zone: u8, input: &[GeoCoord], output: &mut [ProjectedCoord]) -> i32 {
    if input.len() != output.len() {
        return -5;
    }
    let Some(params) = zone_params(zone) else {
        return -1;
    };
    for (src, dst) in input.iter().zip(output.iter_mut()) {
        if !src.lat_deg.is_finite() || !src.lon_deg.is_finite() || !src.height_m.is_finite() {
            return -2;
        }
        if src.lat_deg < -90.0
            || src.lat_deg > 90.0
            || src.lon_deg < -180.0
            || src.lon_deg > 180.0
        {
            return -3;
        }
        let dlon_deg = wrap_delta_lon_deg(src.lon_deg - params.lon0_deg);
        if src.lat_deg.abs() > MAX_ABS_LAT_DEG || dlon_deg.abs() > MAX_ABS_DLON_DEG {
            return -4;
        }

        let phi = src.lat_deg * DEG_TO_RAD;
        let dl = dlon_deg * DEG_TO_RAD;

        let sin_phi = phi.sin();
        let t = (sin_phi.atanh() - ECCENTRICITY * (ECCENTRICITY * sin_phi).atanh()).sinh();
        let (sin_dl, cos_dl) = dl.sin_cos();

        let xi_p = t.atan2(cos_dl);
        let eta_p = (sin_dl / t.hypot(cos_dl)).asinh();

        let (s1, c1) = (2.0 * xi_p).sin_cos();
        let sh1 = (2.0 * eta_p).sinh();
        let ch1 = (1.0 + sh1 * sh1).sqrt();

        let s2 = 2.0 * s1 * c1;
        let c2 = c1 * c1 - s1 * s1;
        let sh2 = 2.0 * sh1 * ch1;
        let ch2 = ch1 * ch1 + sh1 * sh1;

        let s3 = s2 * c1 + c2 * s1;
        let c3 = c2 * c1 - s2 * s1;
        let sh3 = sh2 * ch1 + ch2 * sh1;
        let ch3 = ch2 * ch1 + sh2 * sh1;

        let s4 = s3 * c1 + c3 * s1;
        let c4 = c3 * c1 - s3 * s1;
        let sh4 = sh3 * ch1 + ch3 * sh1;
        let ch4 = ch3 * ch1 + sh3 * sh1;

        let s5 = s4 * c1 + c4 * s1;
        let c5 = c4 * c1 - s4 * s1;
        let sh5 = sh4 * ch1 + ch4 * sh1;
        let ch5 = ch4 * ch1 + sh4 * sh1;

        let xi = xi_p
            + ALPHA1 * s1 * ch1
            + ALPHA2 * s2 * ch2
            + ALPHA3 * s3 * ch3
            + ALPHA4 * s4 * ch4
            + ALPHA5 * s5 * ch5;
        let eta = eta_p
            + ALPHA1 * c1 * sh1
            + ALPHA2 * c2 * sh2
            + ALPHA3 * c3 * sh3
            + ALPHA4 * c4 * sh4
            + ALPHA5 * c5 * sh5;

        *dst = ProjectedCoord {
            x: A_BAR * eta,
            y: A_BAR * xi - params.s_bar_origin,
            z: src.height_m,
        };
    }
    0
}

pub fn inverse_batch(zone: u8, input: &[ProjectedCoord], output: &mut [GeoCoord]) -> i32 {
    if input.len() != output.len() {
        return -5;
    }
    let Some(params) = zone_params(zone) else {
        return -1;
    };
    for (src, dst) in input.iter().zip(output.iter_mut()) {
        if !src.x.is_finite() || !src.y.is_finite() || !src.z.is_finite() {
            return -2;
        }
        let y_meridian = src.y + params.s_bar_origin;
        if src.x.abs() > MAX_ABS_EASTING_M || y_meridian.abs() > MAX_ABS_MERIDIAN_ARC_M {
            return -4;
        }

        let xi = y_meridian / A_BAR;
        let eta = src.x / A_BAR;

        let (s1, c1) = (2.0 * xi).sin_cos();
        let sh1 = (2.0 * eta).sinh();
        let ch1 = (1.0 + sh1 * sh1).sqrt();

        let s2 = 2.0 * s1 * c1;
        let c2 = c1 * c1 - s1 * s1;
        let sh2 = 2.0 * sh1 * ch1;
        let ch2 = ch1 * ch1 + sh1 * sh1;

        let s3 = s2 * c1 + c2 * s1;
        let c3 = c2 * c1 - s2 * s1;
        let sh3 = sh2 * ch1 + ch2 * sh1;
        let ch3 = ch2 * ch1 + sh2 * sh1;

        let s4 = s3 * c1 + c3 * s1;
        let c4 = c3 * c1 - s3 * s1;
        let sh4 = sh3 * ch1 + ch3 * sh1;
        let ch4 = ch3 * ch1 + sh3 * sh1;

        let s5 = s4 * c1 + c4 * s1;
        let c5 = c4 * c1 - s4 * s1;
        let sh5 = sh4 * ch1 + ch4 * sh1;
        let ch5 = ch4 * ch1 + sh4 * sh1;

        let xi_p = xi
            - BETA1 * s1 * ch1
            - BETA2 * s2 * ch2
            - BETA3 * s3 * ch3
            - BETA4 * s4 * ch4
            - BETA5 * s5 * ch5;
        let eta_p = eta
            - BETA1 * c1 * sh1
            - BETA2 * c2 * sh2
            - BETA3 * c3 * sh3
            - BETA4 * c4 * sh4
            - BETA5 * c5 * sh5;

        let (sin_xi_p, cos_xi_p) = xi_p.sin_cos();
        let sinh_eta_p = eta_p.sinh();
        let cosh_eta_p = (1.0 + sinh_eta_p * sinh_eta_p).sqrt();

        let sin_chi = (sin_xi_p / cosh_eta_p).clamp(-1.0, 1.0);
        let chi = sin_chi.asin();

        let (cs1, cc1) = (2.0 * chi).sin_cos();
        let cs2 = 2.0 * cs1 * cc1;
        let cc2 = cc1 * cc1 - cs1 * cs1;
        let cs3 = cs2 * cc1 + cc2 * cs1;
        let cc3 = cc2 * cc1 - cs2 * cs1;
        let cs4 = cs3 * cc1 + cc3 * cs1;
        let cc4 = cc3 * cc1 - cs3 * cs1;
        let cs5 = cs4 * cc1 + cc4 * cs1;
        let cc5 = cc4 * cc1 - cs4 * cs1;
        let cs6 = cs5 * cc1 + cc5 * cs1;

        let phi = chi
            + DELTA1 * cs1
            + DELTA2 * cs2
            + DELTA3 * cs3
            + DELTA4 * cs4
            + DELTA5 * cs5
            + DELTA6 * cs6;

        let lat_deg = phi * RAD_TO_DEG;
        let dlon_deg = sinh_eta_p.atan2(cos_xi_p) * RAD_TO_DEG;
        if lat_deg.abs() > MAX_ABS_LAT_DEG + INV_DOMAIN_EPS_DEG
            || dlon_deg.abs() > MAX_ABS_DLON_DEG + INV_DOMAIN_EPS_DEG
        {
            return -4;
        }
        let lon_deg = wrap_delta_lon_deg(params.lon0_deg + dlon_deg);

        *dst = GeoCoord {
            lat_deg,
            lon_deg,
            height_m: src.z,
        };
    }
    0
}

/// Optional C-ABI exports used when compiled as `librust_plane.so` for stripped size comparison.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_plane_forward_batch(
    zone_num: u8,
    input_ptr: *const GeoCoord,
    input_len: usize,
    output_ptr: *mut ProjectedCoord,
    output_len: usize,
) -> i32 {
    if input_len == 0 && output_len == 0 {
        return 0;
    }
    if input_ptr.is_null() || output_ptr.is_null() {
        return -2;
    }
    let input = unsafe { std::slice::from_raw_parts(input_ptr, input_len) };
    let output = unsafe { std::slice::from_raw_parts_mut(output_ptr, output_len) };
    forward_batch(zone_num, input, output)
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_plane_inverse_batch(
    zone_num: u8,
    input_ptr: *const ProjectedCoord,
    input_len: usize,
    output_ptr: *mut GeoCoord,
    output_len: usize,
) -> i32 {
    if input_len == 0 && output_len == 0 {
        return 0;
    }
    if input_ptr.is_null() || output_ptr.is_null() {
        return -2;
    }
    let input = unsafe { std::slice::from_raw_parts(input_ptr, input_len) };
    let output = unsafe { std::slice::from_raw_parts_mut(output_ptr, output_len) };
    inverse_batch(zone_num, input, output)
}
