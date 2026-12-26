//! Cuts polygons with holes into triangles, exactly: a constrained Delaunay triangulation.

/// A corner on a whole-number grid.
#[repr(C)]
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
///
/// How it works: triangulate all corners as if there were no rings (divide and conquer), put the
/// ring edges in one by one in a random order, and collect the triangles between the rings. Each
/// step takes about `n log n` time whatever the shape, and every sum in it is exact.
pub fn triangulate(points: &[GridPoint], ring_ends: &[usize]) -> Result<Vec<Triangle>, MeshError> {
    cut(points, ring_ends, false)
}

/// Like `triangulate`, for rings that may touch themselves and each other in corners, as the border
/// around a piece of a map does. They must not cross there, which isn't checked.
///
/// Where corners are in the same place, a triangle names the first of them. Never fails with
/// `DuplicatePoint`.
pub fn triangulate_touching(points: &[GridPoint], ring_ends: &[usize]) -> Result<Vec<Triangle>, MeshError> {
    cut(points, ring_ends, true)
}

fn cut(points: &[GridPoint], ring_ends: &[usize], may_touch: bool) -> Result<Vec<Triangle>, MeshError> {
    check_ring_ends(points.len(), ring_ends)?;
    let fits = |c: i32| (-MAX_GRID..=MAX_GRID).contains(&c);
    if !points.iter().all(|p| fits(p.x) && fits(p.y)) {
        return Err(MeshError::CoordinateOutOfRange);
    }

    // From here on a corner goes by its place from left to right.
    let mut corners: Vec<Corner> = (0..)
        .zip(points)
        .map(|(source, p)| Corner { x: p.x.into(), y: p.y.into(), source })
        .collect();
    corners.sort_unstable();
    let mut place = vec![0; corners.len()];
    let mut places = 0;
    for i in 0..corners.len() {
        let c = corners[i];
        if places > 0 && (corners[places - 1].x, corners[places - 1].y) == (c.x, c.y) {
            if !may_touch {
                return Err(MeshError::DuplicatePoint);
            }
        } else {
            corners[places] = c;
            places += 1;
        }
        place[c.source] = places - 1;
    }
    corners.truncate(places);
    // Two of them can't hold a triangle, and `join_all` needs that many.
    if places < 3 {
        return Err(MeshError::CrossingEdges);
    }

    let mut web = EdgeWeb::new(corners);
    web.join_all(0, places);

    let mut sides = ring_sides(&place, ring_ends);
    shuffle(&mut sides);
    for side in &sides {
        web.add_side(side)?;
    }

    let start = web.first_inner_edge(&place[..ring_ends[0]]);
    web.collect(start, ring_ends.len())
}

fn check_ring_ends(count: usize, ring_ends: &[usize]) -> Result<(), MeshError> {
    let mut start = 0;
    for &end in ring_ends {
        if end > count || end < start || end - start < 3 {
            return Err(MeshError::BadRings);
        }
        start = end;
    }
    if ring_ends.is_empty() || start != count {
        return Err(MeshError::BadRings);
    }
    Ok(())
}

/// One edge of a ring, between two places from left to right.
#[derive(Clone, Copy)]
struct RingSide {
    from_place: usize,
    to_place: usize,
    ring: usize,
}

fn ring_sides(place: &[usize], ring_ends: &[usize]) -> Vec<RingSide> {
    let mut sides = Vec::with_capacity(place.len());
    let mut start = 0;
    for (ring, &end) in ring_ends.iter().enumerate() {
        let places = &place[start..end];
        for (i, &from_place) in places.iter().enumerate() {
            let to_place = places[if i + 1 == places.len() { 0 } else { i + 1 }];
            sides.push(RingSide { from_place, to_place, ring });
        }
        start = end;
    }
    sides
}

fn shuffle(sides: &mut [RingSide]) {
    // SplitMix64. Only the speed depends on it, so it may start the same each time.
    let mut state = 20_251_225_u64;
    for i in (1..sides.len()).rev() {
        state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        sides.swap(i, ((z ^ (z >> 31)) % (i as u64 + 1)) as usize);
    }
}

/// Sorts from left to right, then upward.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Corner {
    x: i64,
    y: i64,
    source: usize,
}

/// Twice the area of `a`, `b`, `c`: above zero when they turn left. At most 2 * 10^18.
fn turn(a: Corner, b: Corner, c: Corner) -> i64 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

/// Whether `d` lies strictly inside the circle through `a`, `b`, `c`, which turn left.
///
/// The sum stays below 1.2 * 10^37, and there is room for 1.7 * 10^38.
fn circle_holds(a: Corner, b: Corner, c: Corner, d: Corner) -> bool {
    let from_d = |p: Corner| (p.x - d.x, p.y - d.y);
    let ((ax, ay), (bx, by), (cx, cy)) = (from_d(a), from_d(b), from_d(c));
    let term = |x: i64, y: i64, area: i64| i128::from(x * x + y * y) * i128::from(area);
    term(ax, ay, bx * cy - by * cx) + term(bx, by, cx * ay - cy * ax) + term(cx, cy, ax * by - ay * bx) > 0
}

/// The ring of an edge that isn't part of any.
const NO_RING: usize = usize::MAX;

/// A flat drawing of corners and the edges between them.
///
/// Every edge is stored as two arrows, `e` and `e ^ 1`, one each way. An arrow knows the corner it
/// leaves from and its neighbours around that corner. The face of an arrow is the one on its left.
struct EdgeWeb {
    corners: Vec<Corner>,
    arrows: Vec<Arrow>,
    /// For each edge, the ring that it belongs to, or `NO_RING`.
    ring: Vec<usize>,
    /// For each edge, the job that drew it. A job may only erase its own edges.
    job: Vec<usize>,
    current_job: usize,
    /// Erased edges, as arrows, whose place can be used again.
    spare: Vec<usize>,
    /// For each corner, some arrow that leaves from it.
    out: Vec<usize>,
}

#[derive(Clone, Copy)]
struct Arrow {
    /// The corner it leaves from.
    tail: usize,
    /// The next arrow counter-clockwise that leaves from the same corner.
    ccw: usize,
    /// The next arrow clockwise that leaves from the same corner.
    cw: usize,
}

/// Part of a face's border: the arrows from `first` to `last`, each followed by `after`.
#[derive(Clone, Copy)]
struct BorderRun {
    first: usize,
    last: usize,
}

impl EdgeWeb {
    fn new(corners: Vec<Corner>) -> EdgeWeb {
        let n = corners.len();
        EdgeWeb {
            corners,
            arrows: Vec::with_capacity(6 * n),
            ring: Vec::with_capacity(3 * n),
            job: Vec::with_capacity(3 * n),
            current_job: 0,
            spare: Vec::new(),
            out: vec![0; n],
        }
    }

    /// The corner that an arrow points to.
    fn head(&self, e: usize) -> usize {
        self.arrows[e ^ 1].tail
    }

    /// The arrow after `e` around the face on its left.
    fn after(&self, e: usize) -> usize {
        self.arrows[e ^ 1].cw
    }

    /// The arrow before `e` around the face on its left.
    fn before(&self, e: usize) -> usize {
        self.arrows[e].ccw ^ 1
    }

    fn turn(&self, a: usize, b: usize, c: usize) -> i64 {
        turn(self.corners[a], self.corners[b], self.corners[c])
    }

    fn circle_holds(&self, a: usize, b: usize, c: usize, d: usize) -> bool {
        circle_holds(self.corners[a], self.corners[b], self.corners[c], self.corners[d])
    }

    /// Draws an edge that touches no other yet.
    fn draw(&mut self, a: usize, b: usize) -> usize {
        let e = self.spare.pop().unwrap_or(self.arrows.len());
        if e == self.arrows.len() {
            self.arrows.push(Arrow { tail: a, ccw: e, cw: e });
            self.arrows.push(Arrow { tail: b, ccw: e ^ 1, cw: e ^ 1 });
            self.ring.push(NO_RING);
            self.job.push(0);
        }
        self.set_arrow(e, a);
        self.set_arrow(e ^ 1, b);
        self.ring[e >> 1] = NO_RING;
        self.job[e >> 1] = self.current_job;
        e
    }

    fn set_arrow(&mut self, e: usize, corner: usize) {
        self.arrows[e].tail = corner;
        self.arrows[e].ccw = e;
        self.arrows[e].cw = e;
        self.out[corner] = e;
    }

    /// Puts the lone arrow `e` just counter-clockwise of `f`, at the same corner.
    fn place_after(&mut self, e: usize, f: usize) {
        let g = self.arrows[f].ccw;
        self.arrows[f].ccw = e;
        self.arrows[e].cw = f;
        self.arrows[e].ccw = g;
        self.arrows[g].cw = e;
    }

    /// Draws an arrow from the head of `a` to the tail of `b`, across the face that both border.
    /// The new arrow's own face is the part with `b` to `a`.
    fn connect(&mut self, a: usize, b: usize) -> usize {
        let e = self.draw(self.head(a), self.arrows[b].tail);
        self.place_after(e, self.arrows[a ^ 1].cw);
        self.place_after(e ^ 1, b);
        e
    }

    fn erase(&mut self, e: usize) {
        self.lift_arrow(e);
        self.lift_arrow(e ^ 1);
        self.spare.push(e >> 1 << 1);
    }

    fn lift_arrow(&mut self, e: usize) {
        let (next, previous) = (self.arrows[e].ccw, self.arrows[e].cw);
        self.arrows[previous].ccw = next;
        self.arrows[next].cw = previous;
        self.out[self.arrows[e].tail] = next;
    }

    /// Triangulates the corners from `lo` up to `hi`, at least two, without looking at any ring.
    ///
    /// Gives back two arrows along the border with the outside: `first` leaves the leftmost corner
    /// counter-clockwise, and `last` leaves the rightmost one clockwise. (Guibas and Stolfi, 1985.)
    fn join_all(&mut self, lo: usize, hi: usize) -> BorderRun {
        if hi - lo == 2 {
            let e = self.draw(lo, lo + 1);
            return BorderRun { first: e, last: e ^ 1 };
        }
        if hi - lo == 3 {
            let a = self.draw(lo, lo + 1);
            let b = self.draw(lo + 1, lo + 2);
            self.place_after(b, a ^ 1);
            let bend = self.turn(lo, lo + 1, lo + 2);
            if bend == 0 {
                return BorderRun { first: a, last: b ^ 1 };
            }
            let c = self.connect(b, a);
            return if bend > 0 {
                BorderRun { first: a, last: b ^ 1 }
            } else {
                BorderRun { first: c ^ 1, last: c }
            };
        }

        let middle = lo + (hi - lo) / 2;
        let left = self.join_all(lo, middle);
        let right = self.join_all(middle, hi);

        // The edge below both halves. `l` and `r` face each other to begin with.
        let (mut l, mut r) = (left.last, right.first);
        loop {
            if self.turn(self.arrows[l].tail, self.head(l), self.arrows[r].tail) > 0 {
                l = self.after(l);
            } else if self.turn(self.arrows[r].tail, self.head(r), self.arrows[l].tail) < 0 {
                r = self.arrows[r ^ 1].ccw;
            } else {
                break;
            }
        }
        let base = self.connect(r ^ 1, l) ^ 1;
        let first = if self.arrows[l].tail == self.arrows[left.first].tail { base } else { left.first };
        let last = if self.arrows[r].tail == self.arrows[right.last].tail { base ^ 1 } else { right.last };
        self.zip(base);
        BorderRun { first, last }
    }

    /// Fills the face above `base` with triangles, from the bottom up.
    ///
    /// On the left of that face lie the finished triangles of one half, on its right those of the
    /// other. Edges of this job that no longer fit are erased on the way.
    fn zip(&mut self, base: usize) {
        let mut e = base;
        loop {
            let (p, q) = (self.arrows[e].tail, self.head(e));

            let mut left = self.arrows[e].ccw;
            let left_fits = self.turn(p, q, self.head(left)) > 0;
            while left_fits && self.job[left >> 1] == self.current_job {
                let next = self.arrows[left].ccw;
                if !self.circle_holds(p, q, self.head(left), self.head(next)) {
                    break;
                }
                self.erase(left);
                left = next;
            }

            let mut right = self.arrows[e ^ 1].cw;
            let right_fits = self.turn(p, q, self.head(right)) > 0;
            while right_fits && self.job[right >> 1] == self.current_job {
                let next = self.arrows[right].cw;
                if !self.circle_holds(p, q, self.head(right), self.head(next)) {
                    break;
                }
                self.erase(right);
                right = next;
            }

            let closed = self.after(right) == left ^ 1;
            if closed || !(left_fits || right_fits) {
                return;
            }

            let take_right = !left_fits
                || right_fits && self.circle_holds(p, q, self.head(left), self.head(right));
            e = if take_right {
                self.connect(left ^ 1, self.after(right))
            } else {
                self.connect(self.before(left ^ 1), right)
            };
        }
    }

    /// Makes sure that the side of a ring is an edge, and marks it.
    ///
    /// Fails if it meets another side or a corner on its way.
    fn add_side(&mut self, side: &RingSide) -> Result<(), MeshError> {
        let &RingSide { from_place: a, to_place: b, ring } = side;

        // Look around `a` for the edge itself, or for the triangle through which the side leaves.
        let mut start = self.out[a];
        loop {
            let c = self.head(start);
            if c == b {
                // Only a ring that goes back the way it came has the same side twice.
                if self.ring[start >> 1] != NO_RING {
                    return Err(MeshError::CrossingEdges);
                }
                self.ring[start >> 1] = ring;
                return Ok(());
            }
            let bend = self.turn(a, c, b);
            // The places go from left to right, so this tells whether `b` and `c` lie on the same
            // side.
            if bend == 0 && (c > a) == (b > a) {
                return Err(MeshError::CrossingEdges);
            }
            let next = self.arrows[start].ccw;
            if bend > 0 && self.turn(a, self.head(next), b) < 0 {
                break;
            }
            start = next;
            // Never true: the triangles around `a` leave no gap towards another corner.
            if start == self.out[a] {
                return Err(MeshError::CrossingEdges);
            }
        }

        // Walk to `b`. `e` is the edge being crossed, with `a` on its left.
        let mut crossed = Vec::new();
        let mut e = self.after(start);
        loop {
            if self.ring[e >> 1] != NO_RING {
                return Err(MeshError::CrossingEdges);
            }
            crossed.push(e);
            e = self.after(e ^ 1);
            let c = self.head(e);
            if c == b {
                break;
            }
            let bend = self.turn(a, b, c);
            if bend == 0 {
                return Err(MeshError::CrossingEdges);
            }
            if bend < 0 {
                e = self.after(e);
            }
        }
        let b_start = self.after(e);
        let a_start = self.arrows[start].ccw ^ 1;
        for f in crossed {
            self.erase(f);
        }

        let new_edge = self.connect(a_start, b_start);
        self.ring[new_edge >> 1] = ring;
        self.fill(new_edge);
        self.fill(new_edge ^ 1);
        Ok(())
    }

    /// Fills the face of `base` with triangles, after the edges that crossed `base` are gone.
    ///
    /// All corners of that face can be seen from `base`, in the order in which they come.
    fn fill(&mut self, base: usize) {
        let mut border = Vec::new();
        let mut e = self.after(base);
        while e != base {
            border.push(e);
            e = self.after(e);
        }
        // From now on no edge that is already there may be erased.
        self.current_job += 1;
        let (right, left) = border.split_at(border.len() / 2);
        self.fill_run(right);
        self.fill_run(left);
        self.zip(base);
    }

    /// Fills what lies between a part of the border and a string pulled tight below it, where
    /// "below" is towards the base. Gives back the string, which is the new border.
    fn fill_run(&mut self, border: &[usize]) -> BorderRun {
        if let &[only] = border {
            return BorderRun { first: only, last: only };
        }

        // The border runs from right to left when the base is at the bottom.
        let (right, left) = border.split_at(border.len() / 2);
        let (right, left) = (self.fill_run(right), self.fill_run(left));

        // `l` and `r` are the last arrows cut off by the string so far, on either side.
        let (mut l, mut r) = (left.first, right.last);
        if self.turn(self.head(l), self.arrows[l].tail, self.arrows[r].tail) >= 0 {
            return BorderRun { first: right.first, last: left.last };
        }
        loop {
            let (p, q) = (self.head(l), self.arrows[r].tail);
            let (next_l, next_r) = (self.after(l), self.before(r));
            let cut_left = l != left.last && self.turn(self.head(next_l), p, q) < 0;
            let cut_right = r != right.first && self.turn(p, q, self.arrows[next_r].tail) < 0;
            // When both can be cut, one of the two corners may hide the other.
            if cut_left && (!cut_right || self.turn(q, self.head(next_l), self.arrows[next_r].tail) > 0) {
                l = next_l;
            } else if cut_right {
                r = next_r;
            } else {
                break;
            }
        }
        let base = self.connect(l, r);
        let first = if r == right.first { base ^ 1 } else { right.first };
        let last = if l == left.last { base ^ 1 } else { left.last };
        self.zip(base);
        BorderRun { first, last }
    }

    /// An arrow along the outline, whose corners have the given places, with the inside on its
    /// left.
    fn first_inner_edge(&self, place: &[usize]) -> usize {
        // At the leftmost corner the outline turns the way it goes around.
        let count = place.len();
        let at = (0..count).min_by_key(|&i| place[i]).expect("a ring has corners");
        let corner = place[at];
        let next = place[(at + 1) % count];
        let previous = place[(at + count - 1) % count];
        let mut e = self.out[corner];
        while self.head(e) != next {
            e = self.arrows[e].ccw;
        }
        if self.turn(previous, corner, next) > 0 { e } else { e ^ 1 }
    }

    /// The triangles that can be reached from the face of `start` without crossing a ring.
    ///
    /// Fails if that leaves out a ring, because the ring is then outside the outline or in a hole.
    fn collect(&self, start: usize, rings: usize) -> Result<Vec<Triangle>, MeshError> {
        let mut triangles = Vec::with_capacity(self.corners.len() + 2 * rings);
        let mut done = vec![false; self.arrows.len()];
        let mut reached = vec![false; rings];
        let mut waiting = vec![start];
        while let Some(e) = waiting.pop() {
            if done[e] {
                continue;
            }
            let f = self.after(e);
            let g = self.after(f);
            let [a, b, c] = [e, f, g].map(|side| self.corners[self.arrows[side].tail].source);
            triangles.push(Triangle { a, b, c });
            for side in [e, f, g] {
                done[side] = true;
                match self.ring[side >> 1] {
                    NO_RING => waiting.push(side ^ 1),
                    ring => reached[ring] = true,
                }
            }
        }
        if reached.contains(&false) {
            return Err(MeshError::HoleOutside);
        }
        Ok(triangles)
    }
}
