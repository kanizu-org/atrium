//! An index over boxes, and which area holds each of many points, on several threads.

/// Corners and queries.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point2 {
    pub x: f64,
    pub y: f64,
}

/// A box. It may be a single point or a line.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Box2 {
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
}

/// What is wrong with the input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexError {
    /// A box has a coordinate that is NaN or infinite, or a minimum above its maximum.
    InvalidBox,
    /// The lists of rings and areas don't fit together, or a ring has fewer than 3 points.
    InvalidRings,
    /// A corner is NaN, or beyond `MAX_CORNER` on either side of zero.
    InvalidCoordinate,
    /// `workers` is 0 or above `MAX_WORKERS`.
    InvalidWorkers,
}

impl std::fmt::Display for IndexError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for IndexError {}

pub const MAX_CORNER: f64 = 1e100;
pub const MAX_WORKERS: usize = 64;

/// Finds the boxes that touch a box. It can't be changed once it is built.
#[derive(Debug, Clone)]
pub struct BoxIndex {
    // Private fields are up to you.
}

impl BoxIndex {
    /// Makes an index over boxes. The number of a box is its position in `boxes`. See SPEC.md.
    pub fn build(_boxes: &[Box2]) -> Result<BoxIndex, IndexError> {
        // Not written yet.
        Err(IndexError::InvalidBox)
    }

    /// Numbers of all boxes that share a point with `area`, rising. Boxes that only touch count.
    pub fn search(&self, _area: Box2) -> Vec<usize> {
        Vec::new()
    }
}

/// Finds the area that holds a point. It can't be changed once it is built.
#[derive(Debug, Clone)]
pub struct AreaIndex {
    // Private fields are up to you.
}

impl AreaIndex {
    /// Makes an index over areas. See SPEC.md.
    pub fn build(
        _points: &[Point2],
        _ring_ends: &[usize],
        _area_ends: &[usize],
    ) -> Result<AreaIndex, IndexError> {
        // Not written yet.
        Err(IndexError::InvalidRings)
    }

    /// The number of the area that holds each point, the lowest one if there are several. Uses
    /// at most `workers` threads.
    pub fn locate(
        &self,
        _points: &[Point2],
        _workers: usize,
    ) -> Result<Vec<Option<usize>>, IndexError> {
        // Not written yet.
        Err(IndexError::InvalidWorkers)
    }
}
