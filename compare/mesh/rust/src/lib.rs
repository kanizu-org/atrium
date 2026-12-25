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
pub fn triangulate(points: &[GridPoint], ring_ends: &[usize]) -> Result<Vec<Triangle>, MeshError> {
    check_rings(points, ring_ends)?;
    let order = insertion_order(points);
    if order.windows(2).any(|pair| points[pair[0]] == points[pair[1]]) {
        return Err(MeshError::DuplicatePoint);
    }
    let mut mesh = Mesh::new(points);
    for corner in order {
        mesh.add_corner(corner as u32);
    }
    let mut start = 0;
    for (ring, &end) in ring_ends.iter().enumerate() {
        for i in start..end {
            let next = if i + 1 == end { start } else { i + 1 };
            mesh.keep_edge(i as u32, next as u32, ring as u32)?;
        }
        start = end;
    }
    mesh.make_delaunay();
    mesh.inside()
}

fn check_rings(points: &[GridPoint], ring_ends: &[usize]) -> Result<(), MeshError> {
    let mut start = 0;
    for &end in ring_ends {
        if end < start || end - start < 3 {
            return Err(MeshError::BadRings);
        }
        start = end;
    }
    // Triangles name corners by 32-bit numbers inside, and there are twice as many of them.
    if start == 0 || start != points.len() || start > (1 << 30) {
        return Err(MeshError::BadRings);
    }
    let fits = |c: i32| (-MAX_GRID..=MAX_GRID).contains(&c);
    if !points.iter().all(|p| fits(p.x) && fits(p.y)) {
        return Err(MeshError::CoordinateOutOfRange);
    }
    Ok(())
}

/// Positions of all points along a Hilbert curve, so that each lies near the one before it.
fn insertion_order(points: &[GridPoint]) -> Vec<usize> {
    let mut order: Vec<(u64, usize)> = (0..).zip(points).map(|(i, &p)| (hilbert(p), i)).collect();
    order.sort_unstable();
    order.into_iter().map(|(_, i)| i).collect()
}

/// How far along a Hilbert curve through the whole grid a point lies.
fn hilbert(p: GridPoint) -> u64 {
    let mut x = (i64::from(p.x) + (1 << 29)) as u32;
    let mut y = (i64::from(p.y) + (1 << 29)) as u32;
    let mut along = 0;
    for bit in (0..30).rev() {
        let (right, up) = (x >> bit & 1, y >> bit & 1);
        along = along << 2 | u64::from((3 * right) ^ up);
        if up == 0 {
            if right == 1 {
                (x, y) = (!x, !y);
            }
            (x, y) = (y, x);
        }
    }
    along
}

/// Twice the area of the triangle: above 0 when it turns left, 0 when it is flat.
fn turn(a: GridPoint, b: GridPoint, c: GridPoint) -> i64 {
    // Differences stay below 2^31, so products stay below 2^61.
    let d = |p: GridPoint, q: GridPoint| (i64::from(p.x) - i64::from(q.x), i64::from(p.y) - i64::from(q.y));
    let ((ux, uy), (vx, vy)) = (d(b, a), d(c, a));
    ux * vy - uy * vx
}

/// Whether `d` lies inside the circle through `a`, `b` and `c`, which turn left.
fn in_circle(a: GridPoint, b: GridPoint, c: GridPoint, d: GridPoint) -> bool {
    let from_d = |p: GridPoint| (i64::from(p.x) - i64::from(d.x), i64::from(p.y) - i64::from(d.y));
    let ((ax, ay), (bx, by), (cx, cy)) = (from_d(a), from_d(b), from_d(c));
    let term = |x: i64, y: i64, area: i64| i128::from(x * x + y * y) * i128::from(area);
    term(ax, ay, bx * cy - by * cx) + term(bx, by, cx * ay - cy * ax) + term(cx, cy, ax * by - ay * bx) > 0
}

const NONE: u32 = u32::MAX;

/// One triangle. Side `i` lies opposite corner `i`, from corner `i + 1` to corner `i + 2`.
#[derive(Clone, Copy)]
struct Cell {
    corners: [u32; 3],
    /// The triangle on the other side.
    beyond: [u32; 3],
    /// The ring that a side belongs to, or `NONE`.
    ring: [u32; 3],
}

/// All corners in a square that is a little larger than the grid. Its own four corners come after
/// the given ones, and nothing that touches them is inside the polygon.
struct Mesh {
    points: Vec<GridPoint>,
    cells: Vec<Cell>,
    /// One triangle at each corner.
    at: Vec<u32>,
    /// Sides that may have to be flipped, each as 4 times its triangle plus the side.
    open: Vec<u64>,
    last: u32,
}

const AFTER: [usize; 3] = [1, 2, 0];
const BEFORE: [usize; 3] = [2, 0, 1];

/// Where `wanted` is among three numbers that hold it once. Nobody could guess which one it is,
/// and the processor can't either, so this has no branches.
fn place_of(numbers: [u32; 3], wanted: u32) -> usize {
    usize::from(numbers[1] == wanted) + 2 * usize::from(numbers[2] == wanted)
}

impl Mesh {
    fn new(points: &[GridPoint]) -> Mesh {
        let n = points.len() as u32;
        let mut points = points.to_vec();
        const FAR: i32 = 1 << 29;
        points.extend([(-FAR, -FAR), (FAR, -FAR), (FAR, FAR), (-FAR, FAR)].map(|(x, y)| GridPoint { x, y }));
        let mut at = vec![NONE; points.len()];
        at[n as usize..].copy_from_slice(&[0, 0, 0, 1]);
        let mut cells = Vec::with_capacity(2 * points.len());
        cells.push(Cell { corners: [n, n + 1, n + 2], beyond: [NONE, 1, NONE], ring: [NONE; 3] });
        cells.push(Cell { corners: [n, n + 2, n + 3], beyond: [NONE, NONE, 0], ring: [NONE; 3] });
        Mesh { points, cells, at, open: Vec::new(), last: 0 }
    }

    fn turn(&self, a: u32, b: u32, c: u32) -> i64 {
        turn(self.points[a as usize], self.points[b as usize], self.points[c as usize])
    }

    /// The side of `cell` that borders on `other`.
    fn side_to(&self, cell: u32, other: u32) -> usize {
        place_of(self.cells[cell as usize].beyond, other)
    }

    /// The triangle that holds a point, or one that has it on its border.
    fn find(&self, p: u32) -> u32 {
        let mut at = self.last;
        loop {
            let Cell { corners: [a, b, c], beyond, .. } = self.cells[at as usize];
            at = if self.turn(b, c, p) < 0 {
                beyond[0]
            } else if self.turn(c, a, p) < 0 {
                beyond[1]
            } else if self.turn(a, b, p) < 0 {
                beyond[2]
            } else {
                return at;
            };
        }
    }

    fn add_corner(&mut self, p: u32) {
        // Cut the triangle around `p` into three. When `p` lies on a side, one of them is flat,
        // and the flips below take care of it, because the corner beyond is always in its circle.
        let first = self.find(p);
        let Cell { corners: [a, b, c], beyond, .. } = self.cells[first as usize];
        let second = self.cells.len() as u32;
        let third = second + 1;
        self.cells[first as usize] = Cell { corners: [p, b, c], beyond: [beyond[0], second, third], ring: [NONE; 3] };
        self.cells.push(Cell { corners: [p, c, a], beyond: [beyond[1], third, first], ring: [NONE; 3] });
        self.cells.push(Cell { corners: [p, a, b], beyond: [beyond[2], first, second], ring: [NONE; 3] });
        for (side, new) in [(1, second), (2, third)] {
            if beyond[side] != NONE {
                let back = self.side_to(beyond[side], first);
                self.cells[beyond[side] as usize].beyond[back] = new;
            }
        }
        for (corner, cell) in [(p, first), (a, second), (b, first), (c, first)] {
            self.at[corner as usize] = cell;
        }
        self.open.extend([first, second, third].map(|c| 4 * u64::from(c)));
        self.flip_open();
        self.last = self.at[p as usize];
    }

    /// Flips sides until none that is open has a corner inside the circle beyond it.
    fn flip_open(&mut self) {
        while let Some(next) = self.open.pop() {
            let (cell, side) = ((next / 4) as u32, (next % 4) as usize);
            let here = self.cells[cell as usize];
            let other = here.beyond[side];
            if other == NONE || here.ring[side] != NONE {
                continue;
            }
            let far = self.cells[other as usize].corners[self.side_to(other, cell)];
            let [a, b, c] = here.corners.map(|k| self.points[k as usize]);
            if in_circle(a, b, c, self.points[far as usize]) {
                self.flip(cell, side);
                let (c, o) = (4 * u64::from(cell), 4 * u64::from(other));
                self.open.extend([c, c + 1, o, o + 1]);
            }
        }
    }

    /// Replaces a side by the other diagonal of the two triangles beside it. Afterwards that
    /// diagonal is side 2 of both, and the outer sides are 0 and 1.
    fn flip(&mut self, cell: u32, side: usize) {
        let here = self.cells[cell as usize];
        let other = here.beyond[side];
        let there = self.cells[other as usize];
        let back = self.side_to(other, cell);
        // `p` and `q` are the far corners. The old side runs from `a` to `b`.
        let (p, q) = (here.corners[side], there.corners[back]);
        let (a, b) = (here.corners[AFTER[side]], here.corners[BEFORE[side]]);
        let outer = |from: &Cell, i: usize| (from.beyond[i], from.ring[i]);
        // Sides q-b and b-p for one, p-a and a-q for the other.
        let (qb, bp) = (outer(&there, BEFORE[back]), outer(&here, AFTER[side]));
        let (pa, aq) = (outer(&here, BEFORE[side]), outer(&there, AFTER[back]));
        for (next, from, to) in [(qb.0, other, cell), (pa.0, cell, other)] {
            if next != NONE {
                let back = self.side_to(next, from);
                self.cells[next as usize].beyond[back] = to;
            }
        }
        self.cells[cell as usize] =
            Cell { corners: [p, q, b], beyond: [qb.0, bp.0, other], ring: [qb.1, bp.1, NONE] };
        self.cells[other as usize] =
            Cell { corners: [q, p, a], beyond: [pa.0, aq.0, cell], ring: [pa.1, aq.1, NONE] };
        for (corner, cell) in [(p, cell), (q, cell), (b, cell), (a, other)] {
            self.at[corner as usize] = cell;
        }
    }

    /// Makes the edge from `a` to `b` a side of two triangles, and marks it.
    fn keep_edge(&mut self, a: u32, b: u32, ring: u32) -> Result<(), MeshError> {
        // Sides in the way, by their corners: first the one to the right of the edge.
        let mut in_the_way = std::collections::VecDeque::new();
        if let Some((mut cell, mut side)) = self.first_crossed(a, b)? {
            loop {
                let here = &self.cells[cell as usize];
                if here.ring[side] != NONE {
                    return Err(MeshError::CrossingEdges);
                }
                let (right, left) = (here.corners[AFTER[side]], here.corners[BEFORE[side]]);
                in_the_way.push_back((right, left));
                let other = here.beyond[side];
                let back = self.side_to(other, cell);
                let far = self.cells[other as usize].corners[back];
                if far == b {
                    break;
                }
                let turn = self.turn(a, b, far);
                if turn == 0 {
                    return Err(MeshError::CrossingEdges);
                }
                // Go on through the side whose ends lie on different sides of the edge.
                (cell, side) = (other, if turn > 0 { AFTER[back] } else { BEFORE[back] });
            }
        }
        while let Some((right, left)) = in_the_way.pop_front() {
            let (cell, side) = self.side_between(right, left);
            let here = &self.cells[cell as usize];
            let other = here.beyond[side];
            let p = here.corners[side];
            let q = self.cells[other as usize].corners[self.side_to(other, cell)];
            let (from, to) = (here.corners[AFTER[side]], here.corners[BEFORE[side]]);
            // Only the diagonals of a bulging quadrilateral can be swapped.
            if self.turn(p, from, q) <= 0 || self.turn(q, to, p) <= 0 {
                in_the_way.push_back((right, left));
                continue;
            }
            self.flip(cell, side);
            let (turn_p, turn_q) = (self.turn(a, b, p), self.turn(a, b, q));
            if turn_p != 0 && turn_q != 0 && (turn_p > 0) != (turn_q > 0) {
                in_the_way.push_back(if turn_p < 0 { (p, q) } else { (q, p) });
            }
        }
        let (cell, side) = self.side_between(a, b);
        let other = self.cells[cell as usize].beyond[side];
        let back = self.side_to(other, cell);
        self.cells[cell as usize].ring[side] = ring;
        self.cells[other as usize].ring[back] = ring;
        Ok(())
    }

    /// The first side that the edge from `a` to `b` runs through, or nothing when it is a side
    /// already. The side is seen from the triangle at `a`.
    fn first_crossed(&self, a: u32, b: u32) -> Result<Option<(u32, usize)>, MeshError> {
        let start = self.at[a as usize];
        let mut cell = start;
        loop {
            let here = &self.cells[cell as usize];
            let i = place_of(here.corners, a);
            let (right, left) = (here.corners[AFTER[i]], here.corners[BEFORE[i]]);
            if right == b || left == b {
                return Ok(None);
            }
            let (turn_right, turn_left) = (self.turn(a, b, right), self.turn(a, b, left));
            if turn_right <= 0 && turn_left >= 0 && self.turn(right, left, b) < 0 {
                // A corner exactly on the way, unless the triangle is behind `a`.
                if turn_right == 0 || turn_left == 0 {
                    return Err(MeshError::CrossingEdges);
                }
                return Ok(Some((cell, i)));
            }
            cell = here.beyond[AFTER[i]];
            assert!(cell != start, "one of the triangles around a corner looks at the other");
        }
    }

    /// The triangle and side that run between two corners.
    fn side_between(&self, a: u32, b: u32) -> (u32, usize) {
        // The corners of the large square have the most triangles, so turn around the other.
        let (a, b) = if a > b { (b, a) } else { (a, b) };
        let mut cell = self.at[a as usize];
        loop {
            let here = &self.cells[cell as usize];
            let i = place_of(here.corners, a);
            if here.corners[AFTER[i]] == b {
                return (cell, BEFORE[i]);
            }
            cell = here.beyond[AFTER[i]];
        }
    }

    /// Flips every side that isn't kept until each is Delaunay.
    fn make_delaunay(&mut self) {
        self.open.extend((0..self.cells.len() as u64).flat_map(|cell| (0..3).map(move |side| 4 * cell + side)));
        self.flip_open();
    }

    /// The triangles inside the first ring and outside the others.
    fn inside(&self) -> Result<Vec<Triangle>, MeshError> {
        #[derive(Clone, Copy, PartialEq)]
        enum Place {
            Unknown,
            Outside,
            Inside,
            Hole(u32),
        }
        let mut places = vec![Place::Unknown; self.cells.len()];
        // Whatever touches the large square is outside.
        let start = self.at[self.points.len() - 1];
        places[start as usize] = Place::Outside;
        let mut waiting = vec![start];
        let mut found = Vec::with_capacity(self.points.len());
        while let Some(cell) = waiting.pop() {
            let here = &self.cells[cell as usize];
            let place = places[cell as usize];
            if place == Place::Inside {
                let [a, b, c] = here.corners.map(|k| k as usize);
                found.push(Triangle { a, b, c });
            }
            for side in 0..3 {
                let next = here.beyond[side];
                if next == NONE || places[next as usize] != Place::Unknown {
                    continue;
                }
                places[next as usize] = match (place, here.ring[side]) {
                    (_, NONE) => place,
                    (Place::Outside, 0) => Place::Inside,
                    (Place::Inside, 0) => Place::Outside,
                    (Place::Inside, ring) => Place::Hole(ring),
                    (Place::Hole(own), ring) if ring == own => Place::Inside,
                    // From the outside or from a hole straight into another ring.
                    _ => return Err(MeshError::HoleOutside),
                };
                waiting.push(next);
            }
        }
        Ok(found)
    }
}
