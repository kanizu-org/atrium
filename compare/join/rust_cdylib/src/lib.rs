//! The plain Rust version behind C functions, to compare library sizes with Blood's.

use std::slice::{from_raw_parts, from_raw_parts_mut};
use std::time::Instant;

use marrow_join::{AreaIndex, Box2, BoxIndex, IndexError, Point2};

/// Builds an index over areas, and finds the area of each asked point, `u64::MAX` for none.
/// `ns` gets the time that the building and the finding took.
pub fn locate(
    points: &[Point2],
    ring_ends: &[usize],
    area_ends: &[usize],
    asked: &[Point2],
    workers: usize,
    found: &mut [u64],
    ns: &mut [u64],
) -> Result<(), IndexError> {
    let start = Instant::now();
    let index = AreaIndex::build(points, ring_ends, area_ends)?;
    let built = Instant::now();
    let answers = index.locate(asked, workers)?;
    ns[0] = (built - start).as_nanos() as u64;
    ns[1] = built.elapsed().as_nanos() as u64;
    for (to, answer) in found.iter_mut().zip(answers) {
        *to = answer.map_or(u64::MAX, |area| area as u64);
    }
    Ok(())
}

/// Builds an index over boxes and searches it once with each window. `sums` gets how many boxes
/// were found and the sum of their numbers.
pub fn boxes(boxes: &[Box2], windows: &[Box2], sums: &mut [u64], ns: &mut [u64]) -> Result<(), IndexError> {
    let start = Instant::now();
    let index = BoxIndex::build(boxes)?;
    let built = Instant::now();
    let (mut count, mut sum) = (0, 0);
    for &window in windows {
        let found = index.search(window);
        count += found.len() as u64;
        sum += found.iter().map(|&id| id as u64).sum::<u64>();
    }
    ns[0] = (built - start).as_nanos() as u64;
    ns[1] = built.elapsed().as_nanos() as u64;
    sums[0] = count;
    sums[1] = sum;
    Ok(())
}

/// # Safety
/// Each pointer must be valid for the length after it, and `ns` for two numbers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_join_locate(
    points: *const Point2,
    points_len: usize,
    ring_ends: *const usize,
    ring_ends_len: usize,
    area_ends: *const usize,
    area_ends_len: usize,
    asked: *const Point2,
    asked_len: usize,
    workers: usize,
    found: *mut u64,
    ns: *mut u64,
) -> i32 {
    let result = unsafe {
        locate(
            from_raw_parts(points, points_len),
            from_raw_parts(ring_ends, ring_ends_len),
            from_raw_parts(area_ends, area_ends_len),
            from_raw_parts(asked, asked_len),
            workers,
            from_raw_parts_mut(found, asked_len),
            from_raw_parts_mut(ns, 2),
        )
    };
    if result.is_ok() { 0 } else { -1 }
}

/// # Safety
/// Each pointer must be valid for the length after it, and `sums` and `ns` for two numbers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_join_boxes(
    all: *const Box2,
    all_len: usize,
    windows: *const Box2,
    windows_len: usize,
    sums: *mut u64,
    ns: *mut u64,
) -> i32 {
    let result = unsafe {
        boxes(
            from_raw_parts(all, all_len),
            from_raw_parts(windows, windows_len),
            from_raw_parts_mut(sums, 2),
            from_raw_parts_mut(ns, 2),
        )
    };
    if result.is_ok() { 0 } else { -1 }
}
