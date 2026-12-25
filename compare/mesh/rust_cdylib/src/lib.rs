//! The plain Rust version behind a C function, to compare library sizes with Blood's.

use std::slice::from_raw_parts;

use fibrin_mesh::{GridPoint, MeshError, triangulate};

/// Many polygons, one after the other. `ring_ends` counts from the first corner of each polygon.
pub struct Polygons<'a> {
    pub points: &'a [GridPoint],
    pub ring_ends: &'a [usize],
    pub polygon_points: &'a [usize],
    pub polygon_rings: &'a [usize],
}

/// Cuts all of them and counts the triangles.
pub fn cut_all(all: &Polygons) -> Result<usize, MeshError> {
    let (mut count, mut point, mut ring) = (0, 0, 0);
    for (&points_end, &rings_end) in all.polygon_points.iter().zip(all.polygon_rings) {
        count += triangulate(&all.points[point..points_end], &all.ring_ends[ring..rings_end])?.len();
        (point, ring) = (points_end, rings_end);
    }
    Ok(count)
}

/// # Safety
/// Each pointer must be valid for the length after it, and `out_count` for one number.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rust_mesh_triangulate(
    points: *const GridPoint,
    points_len: usize,
    ring_ends: *const usize,
    ring_ends_len: usize,
    polygon_points: *const usize,
    polygon_rings: *const usize,
    polygons_len: usize,
    out_count: *mut usize,
) -> i32 {
    let all = unsafe {
        Polygons {
            points: from_raw_parts(points, points_len),
            ring_ends: from_raw_parts(ring_ends, ring_ends_len),
            polygon_points: from_raw_parts(polygon_points, polygons_len),
            polygon_rings: from_raw_parts(polygon_rings, polygons_len),
        }
    };
    match cut_all(&all) {
        Ok(count) => {
            unsafe { *out_count = count };
            0
        }
        Err(_) => -1,
    }
}
