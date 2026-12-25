//! Cuts polygons with holes into triangles, exactly: a constrained Delaunay triangulation.

/// A corner on a whole-number grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GridPoint {
    pub x: i32,
    pub y: i32,
}

/// Positions of three corners, counter-clockwise.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Triangle {
    pub a: usize,
    pub b: usize,
    pub c: usize,
}

/// What is wrong with a polygon. When several apply, the first one here is the answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeshError {
    /// No ring, a ring with fewer than 3 corners, or `ring_ends` that don't fit.
    BadRings,
    /// A coordinate is beyond `MAX_GRID` on either side of zero.
    CoordinateOutOfRange,
    /// Two corners are in the same place.
    DuplicatePoint,
    /// Two edges share a point that isn't a corner of both.
    CrossingEdges,
    /// A hole isn't inside the outline, or is inside another hole.
    HoleOutside,
}

impl std::fmt::Display for MeshError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for MeshError {}

/// The farthest from zero that a coordinate may be.
pub const MAX_GRID: i32 = 500_000_000;

/// Cuts the first ring, without the others, into triangles.
///
/// `ring_ends` holds, for each ring, the position in `points` just after its last corner. All
/// edges are kept, no points are added, and the triangles are as far from slivers as that allows.
pub fn triangulate(_points: &[GridPoint], _ring_ends: &[usize]) -> Result<Vec<Triangle>, MeshError> {
    // Not written yet.
    Err(MeshError::BadRings)
}
