//! The first version, written plainly and kept for timing: every vertex is checked in a pass of
//! its own, and each segment takes `sin_cos` of both its latitudes. Same output, bit for bit.

use crate::{GeoCoord, GreatCircleError, RAD_PER_DEG, add, check_ends, check_radius, valid};

/// Central angle in radians between two valid points.
fn central_angle(a: GeoCoord, b: GeoCoord) -> f64 {
    let (sin1, cos1) = (a.lat_deg * RAD_PER_DEG).sin_cos();
    let (sin2, cos2) = (b.lat_deg * RAD_PER_DEG).sin_cos();
    let (sin_dl, cos_dl) = ((b.lon_deg - a.lon_deg) * RAD_PER_DEG).sin_cos();
    let x = cos2 * sin_dl;
    let y = cos1 * sin2 - sin1 * cos2 * cos_dl;
    let z = sin1 * sin2 + cos1 * cos2 * cos_dl;
    (x * x + y * y).sqrt().atan2(z)
}

/// Same contract as [`crate::great_circle_lengths`].
pub fn great_circle_lengths(
    points: &[GeoCoord],
    ends: &[usize],
    radius_m: f64,
    lengths: &mut [f64],
) -> Result<(), GreatCircleError> {
    check_radius(radius_m)?;
    check_ends(points, ends, lengths)?;
    if let Some(index) = points.iter().position(|&p| !valid(p)) {
        return Err(GreatCircleError::InvalidCoordinate { index });
    }
    let mut overflow = false;
    let mut start = 0;
    for (length, &end) in lengths.iter_mut().zip(ends) {
        let (mut sum, mut carry) = (0.0, 0.0);
        for i in start + 1..end {
            add(
                &mut sum,
                &mut carry,
                central_angle(points[i - 1], points[i]),
            );
        }
        *length = (sum + carry) * radius_m;
        overflow |= !length.is_finite();
        start = end;
    }
    if overflow {
        return Err(GreatCircleError::LengthOverflow);
    }
    Ok(())
}
