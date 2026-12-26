//! Great-circle lengths of polylines on a sphere of any radius, following `../SPEC.md`.
//!
//! Each segment's central angle comes from the spherical case of Vincenty's formula,
//! `atan2(sqrt(x² + y²), z)`, which keeps its precision from a millimetre to opposite sides of
//! the sphere. A polyline's angles are added in vertex order with Neumaier's compensated sum, and
//! the sum is multiplied by the radius once. This is the tuned version; [`plain`] is the first one, kept for timing.

pub mod plain;

/// Geographic coordinates in decimal degrees, latitude first, on any datum. `height_m` is
/// ignored here. The layout matches Blood's `transfuse.GeoCoord`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GeoCoord {
    pub lat_deg: f64,
    pub lon_deg: f64,
    pub height_m: f64,
}

/// Errors, in the order they are checked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GreatCircleError {
    /// `radius_m` is NaN, infinite, zero or below zero.
    InvalidRadius,
    /// `lengths` doesn't have one entry for each entry of `ends`.
    BufferLengthMismatch { input_len: usize, output_len: usize },
    /// An end is below the one before it, or the last end isn't the number of points. With no
    /// ends there must be no points.
    BadEnds,
    /// The point at `index` has a latitude outside `[-90, 90]` or a longitude outside
    /// `[-540, 540]`, NaN or infinite. `index` is the lowest such index.
    InvalidCoordinate { index: usize },
    /// A length is too large for `f64`. Only a radius near `f64::MAX` can cause it.
    LengthOverflow,
}

pub(crate) const RAD_PER_DEG: f64 = std::f64::consts::PI / 180.0;

pub(crate) fn check_radius(radius_m: f64) -> Result<(), GreatCircleError> {
    if radius_m > 0.0 && radius_m.is_finite() {
        Ok(())
    } else {
        Err(GreatCircleError::InvalidRadius)
    }
}

/// Adds `angle` to Neumaier's compensated sum `sum + carry`, so that a short step after a long
/// way isn't lost.
#[inline(always)]
pub(crate) fn add(sum: &mut f64, carry: &mut f64, angle: f64) {
    let next = *sum + angle;
    *carry += if sum.abs() >= angle.abs() {
        (*sum - next) + angle
    } else {
        (angle - next) + *sum
    };
    *sum = next;
}

/// False for NaN too, because every comparison with NaN is false.
pub(crate) fn valid(p: GeoCoord) -> bool {
    p.lat_deg >= -90.0 && p.lat_deg <= 90.0 && p.lon_deg >= -540.0 && p.lon_deg <= 540.0
}

pub(crate) fn check_ends(
    points: &[GeoCoord],
    ends: &[usize],
    lengths: &[f64],
) -> Result<(), GreatCircleError> {
    if ends.len() != lengths.len() {
        return Err(GreatCircleError::BufferLengthMismatch {
            input_len: ends.len(),
            output_len: lengths.len(),
        });
    }
    let mut start = 0;
    for &end in ends {
        if end < start {
            return Err(GreatCircleError::BadEnds);
        }
        start = end;
    }
    if start != points.len() {
        return Err(GreatCircleError::BadEnds);
    }
    Ok(())
}

/// Sum of the central angles, in radians, of `points[start..end]`. Each vertex's latitude goes
/// through `sin_cos` once, and is checked as the loop reaches it.
fn angle(points: &[GeoCoord], start: usize, end: usize) -> Result<f64, GreatCircleError> {
    if start == end {
        return Ok(0.0);
    }
    let first = points[start];
    if !valid(first) {
        return Err(GreatCircleError::InvalidCoordinate { index: start });
    }
    let (mut sin1, mut cos1) = (first.lat_deg * RAD_PER_DEG).sin_cos();
    let mut lon1 = first.lon_deg;
    let (mut sum, mut carry) = (0.0, 0.0);
    for (i, &p) in points.iter().enumerate().take(end).skip(start + 1) {
        if !valid(p) {
            return Err(GreatCircleError::InvalidCoordinate { index: i });
        }
        let (sin2, cos2) = (p.lat_deg * RAD_PER_DEG).sin_cos();
        let (sin_dl, cos_dl) = ((p.lon_deg - lon1) * RAD_PER_DEG).sin_cos();
        let x = cos2 * sin_dl;
        let y = cos1 * sin2 - sin1 * cos2 * cos_dl;
        let z = sin1 * sin2 + cos1 * cos2 * cos_dl;
        add(&mut sum, &mut carry, (x * x + y * y).sqrt().atan2(z));
        (sin1, cos1, lon1) = (sin2, cos2, p.lon_deg);
    }
    Ok(sum + carry)
}

/// Length in metres of the polyline `points` over the surface of a sphere of radius `radius_m`
/// metres: the sum of the shortest distances between neighbouring vertices.
///
/// Latitude must be in `[-90, 90]` and longitude in `[-540, 540]` degrees, positive to the north
/// and the east. No or one point gives 0, and two equal neighbours add exactly 0.
pub fn great_circle_length(points: &[GeoCoord], radius_m: f64) -> Result<f64, GreatCircleError> {
    check_radius(radius_m)?;
    let length = angle(points, 0, points.len())? * radius_m;
    if !length.is_finite() {
        return Err(GreatCircleError::LengthOverflow);
    }
    Ok(length)
}

/// Lengths in metres of many polylines at once, as [`great_circle_length`] gives them.
///
/// Polyline `i` is `points[ends[i - 1]..ends[i]]`, with the first starting at 0, and its length
/// goes to `lengths[i]`. A polyline may be empty. On error, `lengths` holds no useful values.
pub fn great_circle_lengths(
    points: &[GeoCoord],
    ends: &[usize],
    radius_m: f64,
    lengths: &mut [f64],
) -> Result<(), GreatCircleError> {
    check_radius(radius_m)?;
    check_ends(points, ends, lengths)?;
    // An overflow waits until every point has been checked, as bad points come first.
    let mut overflow = false;
    let mut start = 0;
    for (length, &end) in lengths.iter_mut().zip(ends) {
        *length = angle(points, start, end)? * radius_m;
        overflow |= !length.is_finite();
        start = end;
    }
    if overflow {
        return Err(GreatCircleError::LengthOverflow);
    }
    Ok(())
}
