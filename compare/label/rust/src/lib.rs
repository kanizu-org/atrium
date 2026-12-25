//! The plain Rust side of the label point comparison: `../SPEC.md` with the standard library only.

use std::cmp::Ordering;
use std::collections::BinaryHeap;
use std::f64::consts::SQRT_2;

/// Products of three coordinates up to this size still fit in an `f64`.
const MAX_COORDINATE: f64 = 1.0e100;

/// A distance this small beside the coordinates is only rounding: the points lie on a line.
const ROUNDING: f64 = 1.0e-15;

/// Long, thin outlines start from at most this many cells along their longer side.
const MAX_START_CELLS: f64 = 64.0;

const MIN_CELL_LIMIT: u64 = 100;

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

/// A square with its centre at `(x, y)`, `half` its side, and the centre's signed distance.
#[derive(Clone, Copy)]
struct Cell {
    x: f64,
    y: f64,
    half: f64,
    distance: f64,
    /// No point in the square can be farther from the edges than this.
    potential: f64,
}

impl Ord for Cell {
    fn cmp(&self, other: &Self) -> Ordering {
        self.potential.total_cmp(&other.potential)
    }
}

impl PartialOrd for Cell {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Cell {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for Cell {}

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
    if !options.tolerance.is_finite()
        || options.tolerance <= 0.0
        || options.max_cells < MIN_CELL_LIMIT
    {
        return Err(LabelError::InvalidOptions);
    }
    check_rings(points, ring_ends)?;

    let outer = &points[..ring_ends[0]];
    let (min, max) = bounds(outer);
    let width = max.x - min.x;
    let height = max.y - min.y;
    let longer = width.max(height);
    let shorter = width.min(height);
    if longer <= 0.0 {
        return Err(LabelError::NoInterior);
    }
    let mid_x = min.x + width * 0.5;
    let mid_y = min.y + height * 0.5;

    let mut best = make_cell(points, ring_ends, mid_x, mid_y, 0.0);
    let mut examined: u64 = 1;
    if let Some(c) = centroid(outer) {
        let cell = make_cell(points, ring_ends, c.x, c.y, 0.0);
        examined += 1;
        if cell.distance > best.distance {
            best = cell;
        }
    }

    // One row of squares along the longer side covers the whole bounding box: rounding the
    // count down makes each square at least as wide as the box.
    let count = if shorter > 0.0 {
        (longer / shorter).floor().min(MAX_START_CELLS)
    } else {
        MAX_START_CELLS
    };
    let half = longer / count * 0.5;
    let mut open = BinaryHeap::new();
    for i in 0..count as u64 {
        let along = half * (2.0 * i as f64 + 1.0);
        let cell = if width >= height {
            make_cell(points, ring_ends, min.x + along, mid_y, half)
        } else {
            make_cell(points, ring_ends, mid_x, min.y + along, half)
        };
        examined += 1;
        if cell.distance > best.distance {
            best = cell;
        }
        open.push(cell);
    }

    // Highest potential among the squares that are never split.
    let mut left_out = f64::NEG_INFINITY;
    let mut stopped = false;
    while let Some(cell) = open.pop() {
        if cell.potential <= best.distance + options.tolerance {
            left_out = left_out.max(cell.potential);
            break;
        }
        if examined + 4 > options.max_cells {
            left_out = left_out.max(cell.potential);
            stopped = true;
            break;
        }
        let h = cell.half * 0.5;
        for (dx, dy) in [(-h, -h), (h, -h), (-h, h), (h, h)] {
            let child = make_cell(points, ring_ends, cell.x + dx, cell.y + dy, h);
            examined += 1;
            if child.distance > best.distance {
                best = child;
            }
            if child.potential > best.distance + options.tolerance {
                open.push(child);
            } else {
                left_out = left_out.max(child.potential);
            }
        }
    }

    let largest = min
        .x
        .abs()
        .max(min.y.abs())
        .max(max.x.abs())
        .max(max.y.abs());
    if best.distance <= largest * ROUNDING {
        return Err(if stopped {
            LabelError::SearchLimit
        } else {
            LabelError::NoInterior
        });
    }
    Ok(LabelPoint {
        point: Point2 {
            x: best.x,
            y: best.y,
        },
        distance: best.distance,
        gap: (left_out - best.distance).max(0.0),
    })
}

fn check_rings(points: &[Point2], ring_ends: &[usize]) -> Result<(), LabelError> {
    let mut start = 0;
    for &end in ring_ends {
        if end <= start || end > points.len() {
            return Err(LabelError::BadRings);
        }
        let mut count = end - start;
        if points[start] == points[end - 1] {
            count -= 1;
        }
        if count < 3 {
            return Err(LabelError::BadRings);
        }
        start = end;
    }
    if ring_ends.is_empty() || start != points.len() {
        return Err(LabelError::BadRings);
    }
    for p in points {
        // Written so that NaN fails it too.
        if !(p.x.abs() <= MAX_COORDINATE && p.y.abs() <= MAX_COORDINATE) {
            return Err(LabelError::InvalidCoordinate);
        }
    }
    Ok(())
}

fn bounds(ring: &[Point2]) -> (Point2, Point2) {
    let mut min = ring[0];
    let mut max = ring[0];
    for p in ring {
        min.x = min.x.min(p.x);
        min.y = min.y.min(p.y);
        max.x = max.x.max(p.x);
        max.y = max.y.max(p.y);
    }
    (min, max)
}

/// Centre of area of a ring, or `None` when its area is zero.
fn centroid(ring: &[Point2]) -> Option<Point2> {
    // Offsets from the first vertex keep their precision at map coordinates in the millions.
    let origin = ring[0];
    let mut area = 0.0;
    let mut sum_x = 0.0;
    let mut sum_y = 0.0;
    let mut a = ring[ring.len() - 1];
    for &b in ring {
        let ax = a.x - origin.x;
        let ay = a.y - origin.y;
        let bx = b.x - origin.x;
        let by = b.y - origin.y;
        let cross = ax * by - bx * ay;
        area += cross;
        sum_x += (ax + bx) * cross;
        sum_y += (ay + by) * cross;
        a = b;
    }
    let x = origin.x + sum_x / (3.0 * area);
    let y = origin.y + sum_y / (3.0 * area);
    if area == 0.0 || !x.is_finite() || !y.is_finite() {
        return None;
    }
    Some(Point2 { x, y })
}

fn make_cell(points: &[Point2], ring_ends: &[usize], x: f64, y: f64, half: f64) -> Cell {
    let distance = signed_distance(points, ring_ends, x, y);
    Cell {
        x,
        y,
        half,
        distance,
        potential: distance + half * SQRT_2,
    }
}

/// Distance to the nearest edge of any ring: positive inside, negative outside.
fn signed_distance(points: &[Point2], ring_ends: &[usize], x: f64, y: f64) -> f64 {
    let mut nearest = f64::INFINITY;
    let mut inside = false;
    let mut start = 0;
    for &end in ring_ends {
        let ring = &points[start..end];
        let mut a = ring[ring.len() - 1];
        for &b in ring {
            let ex = b.x - a.x;
            let ey = b.y - a.y;
            let px = x - a.x;
            let py = y - a.y;
            if (a.y > y) != (b.y > y) && px < ex * py / ey {
                inside = !inside;
            }
            let len2 = ex * ex + ey * ey;
            let t = if len2 > 0.0 {
                ((px * ex + py * ey) / len2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let dx = px - t * ex;
            let dy = py - t * ey;
            nearest = nearest.min(dx * dx + dy * dy);
            a = b;
        }
        start = end;
    }
    if inside {
        nearest.sqrt()
    } else {
        -nearest.sqrt()
    }
}
