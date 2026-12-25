//! The plain Rust version behind a C function, only to compare library sizes with Blood's.

use marrow_label::{LabelOptions, LabelPoint, Point2, label_point};

/// # Safety
/// `points` and `ring_ends` must hold the given number of values, and `out` must be writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_label_point(
    points: *const Point2,
    points_len: usize,
    ring_ends: *const usize,
    ring_ends_len: usize,
    tolerance: f64,
    max_cells: u64,
    out: *mut LabelPoint,
) -> i32 {
    let (points, ring_ends) = unsafe {
        (
            std::slice::from_raw_parts(points, points_len),
            std::slice::from_raw_parts(ring_ends, ring_ends_len),
        )
    };
    match label_point(
        points,
        ring_ends,
        LabelOptions {
            tolerance,
            max_cells,
        },
    ) {
        Ok(found) => {
            unsafe { *out = found };
            0
        }
        Err(e) => -1 - e as i32,
    }
}
