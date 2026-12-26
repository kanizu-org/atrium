//! Makes areas fit together: finds every overlap and every narrow gap between them, and gives each
//! to one of its neighbours. `../SPEC.md` with the standard library and other parts of Atrium.

mod faces;
mod gaps;
mod nodes;
mod outline;

pub use fibrin_mesh::GridPoint;
pub use marrow_join::Point2;

use faces::{Faces, OUTSIDE, find_faces, find_owners};
use gaps::{Gap, find_gaps};
use nodes::{Borders, NONE, Net, build_net};
use outline::trace_outlines;

/// The farthest from zero that a coordinate may be.
pub const MAX_GRID: i32 = fibrin_mesh::MAX_GRID;

/// The largest `max_gap`.
pub const MAX_GAP: i64 = 1_000_000_000;

/// How to clean areas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoverOptions {
    /// A gap is filled when the largest circle in it is at most this wide, in steps of the grid.
    pub max_gap: i64,
    pub overlaps: OverlapRule,
}

/// Who gets a place that several areas claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverlapRule {
    /// The area with the lowest number.
    First,
    /// The one with the smallest surface as it came in, then the one with the lowest number.
    Smallest,
    /// The one with the largest surface as it came in, then the one with the lowest number.
    Largest,
}

/// A place where areas don't fit together.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoverProblem {
    pub kind: ProblemKind,
    /// The areas that overlap here, or those along the border of the gap. Rising.
    pub areas: Vec<usize>,
    /// Twice its surface.
    pub double_area: i64,
    /// Its lowest corner: the leftmost one, then the lowest of those.
    pub at: GridPoint,
    /// The areas that got a part of it. Rising, and empty when nothing was changed.
    pub given_to: Vec<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ProblemKind {
    Overlap,
    Gap,
}

/// Areas that fit together, in the form and with the numbers of those that came in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CleanCover {
    pub points: Vec<GridPoint>,
    pub ring_ends: Vec<usize>,
    /// An area that lost everything ends where the one before it does.
    pub area_ends: Vec<usize>,
    /// What was wrong before.
    pub problems: Vec<CoverProblem>,
}

/// What is wrong with the input. When several apply, the first one here is the answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoverError {
    /// A ring with fewer than 3 points, an area without rings, or lists that don't fit together.
    InvalidRings,
    /// A coordinate is beyond `MAX_GRID` on either side of zero, or isn't a number.
    CoordinateOutOfRange,
    /// `max_gap` is below 0 or above `MAX_GAP`, `cell` isn't above zero and finite, or `origin`
    /// isn't finite.
    InvalidOption,
}

impl std::fmt::Display for CoverError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for CoverError {}

/// Moves points to a grid with steps of `cell`, which has `origin` at zero: to the nearest whole
/// step, halves up.
pub fn to_grid(points: &[Point2], origin: Point2, cell: f64) -> Result<Vec<GridPoint>, CoverError> {
    if !points.iter().all(|p| p.x.is_finite() && p.y.is_finite()) {
        return Err(CoverError::CoordinateOutOfRange);
    }
    if !(cell.is_finite() && cell > 0.0 && origin.x.is_finite() && origin.y.is_finite()) {
        return Err(CoverError::InvalidOption);
    }
    let step = |v: f64, zero: f64| {
        let steps = ((v - zero) / cell + 0.5).floor();
        let fits = steps.abs() <= f64::from(MAX_GRID);
        if fits { Ok(steps as i32) } else { Err(CoverError::CoordinateOutOfRange) }
    };
    points.iter().map(|p| Ok(GridPoint { x: step(p.x, origin.x)?, y: step(p.y, origin.y)? })).collect()
}

/// Finds the overlaps between areas, and the gaps between them that are at most `max_gap` wide.
///
/// - `points`: the corners of all rings. A ring closes by itself and may turn either way.
/// - `ring_ends`: for each ring, the position in `points` just after its last corner.
/// - `area_ends`: for each area, the position in `ring_ends` just after its last ring.
///
/// A place is inside an area when an odd number of its rings go around it.
pub fn cover_check(
    points: &[GridPoint],
    ring_ends: &[usize],
    area_ends: &[usize],
    max_gap: i64,
) -> Result<Vec<CoverProblem>, CoverError> {
    check_input(points, ring_ends, area_ends, max_gap)?;
    let net = build_net(points, ring_ends, area_ends);
    let faces = find_faces(&net);
    let mut problems = find_overlaps(&net, &faces, |_| Vec::new());
    for gap in find_gaps(&net, &faces, max_gap) {
        problems.push(describe_gap(&net, &faces, &gap, Vec::new()));
    }
    sort_problems(&mut problems);
    Ok(problems)
}

/// Gives every overlap to one area, and every gap that is at most `options.max_gap` wide to the
/// areas around it.
///
/// Takes areas as [`cover_check`] does. Neighbours have the same corners along the side that they
/// share afterwards. Borders that were there move by less than one step of the grid.
pub fn cover_clean(
    points: &[GridPoint],
    ring_ends: &[usize],
    area_ends: &[usize],
    options: CoverOptions,
) -> Result<CleanCover, CoverError> {
    check_input(points, ring_ends, area_ends, options.max_gap)?;
    let net = build_net(points, ring_ends, area_ends);
    let faces = find_faces(&net);
    let face_owners = find_owners(&faces, area_ends.len(), options.overlaps);
    let mut problems = find_overlaps(&net, &faces, |face| vec![face_owners[face]]);

    let mut owners: Vec<usize> =
        (0..2 * net.borders.sides.len()).map(|arrow| face_owners[faces.of_arrow(arrow)]).collect();
    let mut borders = Borders::default();
    for gap in find_gaps(&net, &faces, options.max_gap) {
        let given_to = gap.share_out(&net, &mut owners, &mut borders);
        problems.push(describe_gap(&net, &faces, &gap, given_to));
    }
    sort_problems(&mut problems);

    // The other new borders are those between two owners, or between one and nothing.
    for (number, &side) in net.borders.sides.iter().enumerate() {
        let (left, right) = (owners[2 * number], owners[2 * number + 1]);
        if left != right {
            let mut both = vec![left, right];
            both.retain(|&area| area != NONE);
            borders.push(side, &mut both);
        }
    }
    let net = Net { nodes: net.nodes, borders };
    let outlines = trace_outlines(&net, &find_faces(&net), area_ends.len());
    let points = outlines.nodes.iter().map(|&node| grid_point(&net, node)).collect();
    Ok(CleanCover { points, ring_ends: outlines.ring_ends, area_ends: outlines.area_ends, problems })
}

fn check_input(
    points: &[GridPoint],
    ring_ends: &[usize],
    area_ends: &[usize],
    max_gap: i64,
) -> Result<(), CoverError> {
    if !ends_fit(ring_ends, 3, points.len()) || !ends_fit(area_ends, 1, ring_ends.len()) {
        return Err(CoverError::InvalidRings);
    }
    let fits = |c: i32| (-MAX_GRID..=MAX_GRID).contains(&c);
    if !points.iter().all(|p| fits(p.x) && fits(p.y)) {
        return Err(CoverError::CoordinateOutOfRange);
    }
    if !(0..=MAX_GAP).contains(&max_gap) {
        return Err(CoverError::InvalidOption);
    }
    Ok(())
}

/// Whether `ends` rises by at least `least` each time and ends at `total`.
fn ends_fit(ends: &[usize], least: usize, total: usize) -> bool {
    let mut start = 0;
    for &end in ends {
        if end < start || end - start < least {
            return false;
        }
        start = end;
    }
    start == total
}

/// `given_to` tells who gets a face.
fn find_overlaps(net: &Net, faces: &Faces, given_to: impl Fn(usize) -> Vec<usize>) -> Vec<CoverProblem> {
    (OUTSIDE + 1..faces.faces.len())
        .filter(|&face| faces.inside.get(face).len() > 1)
        .map(|face| CoverProblem {
            kind: ProblemKind::Overlap,
            areas: faces.inside.get(face).to_vec(),
            double_area: faces.faces[face].double_area,
            at: lowest_corner(net, faces, face),
            given_to: given_to(face),
        })
        .collect()
}

fn describe_gap(net: &Net, faces: &Faces, gap: &Gap, given_to: Vec<usize>) -> CoverProblem {
    CoverProblem {
        kind: ProblemKind::Gap,
        areas: gap.neighbours(net),
        double_area: faces.faces[gap.face].double_area,
        at: lowest_corner(net, faces, gap.face),
        given_to,
    }
}

fn lowest_corner(net: &Net, faces: &Faces, face: usize) -> GridPoint {
    grid_point(net, net.tail(faces.loops[faces.faces[face].outline].first))
}

fn grid_point(net: &Net, node: usize) -> GridPoint {
    let spot = net.nodes[node];
    GridPoint { x: spot.x as i32, y: spot.y as i32 }
}

fn sort_problems(problems: &mut [CoverProblem]) {
    problems.sort_unstable_by(|a, b| {
        let by_place = (a.at, a.double_area).cmp(&(b.at, b.double_area));
        by_place.then_with(|| (&a.areas, a.kind, &a.given_to).cmp(&(&b.areas, b.kind, &b.given_to)))
    });
}
