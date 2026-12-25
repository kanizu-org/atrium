//! Label points of polygons. See SPEC.md.

/// A point in a plane, in whatever unit the caller's data uses.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point2 {
    pub x: f64,
    pub y: f64,
}

/// Why a polygon has no label point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelError {
    /// `tolerance` is not a finite number above zero, or `max_cells` is below 100.
    InvalidOptions,
    /// No rings, ring ends that do not rise to the number of points, or a ring with
    /// fewer than 3 vertices.
    BadRings,
    /// A coordinate is NaN, infinite, or beyond ±1e100.
    InvalidCoordinate,
    /// The search finished without finding a point clear of the edges.
    NoInterior,
    /// The search reached `max_cells` without finding a point clear of the edges.
    SearchLimit,
}

/// How far to search for a label point.
#[derive(Debug, Clone, Copy)]
pub struct LabelOptions {
    /// How close to the best possible distance the answer must be, in the unit of the points.
    pub tolerance: f64,
    /// The most cells to examine.
    pub max_cells: u64,
}

/// The inside point of a polygon that is farthest from its edges.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LabelPoint {
    pub point: Point2,
    /// Distance from `point` to the nearest edge, in the unit of the points. Above zero.
    pub distance: f64,
    /// No inside point is farther from the edges than `distance + gap`. At most the
    /// tolerance, unless the search stopped at `max_cells`.
    pub gap: f64,
}

/// Finds the inside point farthest from any edge of a polygon with holes: where a label,
/// a room tag or a pin fits best.
///
/// `points` holds the vertices of all rings, one ring after another, in any plane unit.
/// `ring_ends` holds, for each ring, the index just past its last vertex. The first ring
/// is the outside and the others are holes. A ring may run either way round, and may or
/// may not repeat its first vertex at the end. Inside follows the even-odd rule.
pub fn label_point(
    points: &[Point2],
    ring_ends: &[usize],
    options: LabelOptions,
) -> Result<LabelPoint, LabelError> {
    // Not written yet.
    Err(LabelError::NoInterior)
}
