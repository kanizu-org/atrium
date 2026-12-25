//! An index over boxes, and which area holds each of many points, on several threads.

use std::sync::Mutex;

/// Corners and queries.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point2 {
    pub x: f64,
    pub y: f64,
}

/// A box. It may be a single point or a line.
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

/// How many boxes share one parent in the tree.
const NODE: usize = 16;

/// How many points one thread takes at a time.
const CHUNK: usize = 4096;

impl Box2 {
    fn is_valid(&self) -> bool {
        [self.min_x, self.min_y, self.max_x, self.max_y].iter().all(|c| c.is_finite())
            && self.min_x <= self.max_x
            && self.min_y <= self.max_y
    }

    fn touches(&self, other: &Box2) -> bool {
        self.min_x <= other.max_x
            && other.min_x <= self.max_x
            && self.min_y <= other.max_y
            && other.min_y <= self.max_y
    }

    fn around(boxes: &[Box2]) -> Box2 {
        boxes[1..].iter().fold(boxes[0], |a, b| Box2 {
            min_x: a.min_x.min(b.min_x),
            min_y: a.min_y.min(b.min_y),
            max_x: a.max_x.max(b.max_x),
            max_y: a.max_y.max(b.max_y),
        })
    }
}

/// Finds the boxes that touch a box. It can't be changed once it is built.
#[derive(Debug, Clone)]
pub struct BoxIndex {
    /// The given boxes, near ones side by side, then a box around each `NODE` of those, and so on
    /// up to a last level of at most `NODE`.
    boxes: Vec<Box2>,
    /// Where each level ends in `boxes`.
    level_ends: Vec<usize>,
    /// The number of each box of the first level.
    ids: Vec<usize>,
}

impl BoxIndex {
    pub fn build(boxes: &[Box2]) -> Result<BoxIndex, IndexError> {
        if !boxes.iter().all(Box2::is_valid) {
            return Err(IndexError::InvalidBox);
        }
        // Upright strips from left to right, each sorted from bottom to top. Halving before adding
        // keeps the middle of huge boxes finite.
        let mut order: Vec<(f64, f64, usize)> = (0..)
            .zip(boxes)
            .map(|(i, b)| (b.min_x / 2.0 + b.max_x / 2.0, b.min_y / 2.0 + b.max_y / 2.0, i))
            .collect();
        let nodes = boxes.len().div_ceil(NODE);
        let strip = ((nodes as f64).sqrt().ceil() as usize * NODE).max(1);
        order.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.2.cmp(&b.2)));
        for part in order.chunks_mut(strip) {
            part.sort_unstable_by(|a, b| a.1.total_cmp(&b.1).then(a.2.cmp(&b.2)));
        }

        let ids: Vec<usize> = order.iter().map(|o| o.2).collect();
        let mut all: Vec<Box2> = ids.iter().map(|&i| boxes[i]).collect();
        let mut level_ends = vec![all.len()];
        let mut start = 0;
        while all.len() - start > NODE {
            let parents: Vec<Box2> = all[start..].chunks(NODE).map(Box2::around).collect();
            start = all.len();
            all.extend(parents);
            level_ends.push(all.len());
        }
        Ok(BoxIndex { boxes: all, level_ends, ids })
    }

    /// Numbers of all boxes that share a point with `area`, rising.
    pub fn search(&self, area: Box2) -> Vec<usize> {
        let mut found = Vec::new();
        if area.is_valid() {
            self.visit(&area, |id| found.push(id));
        }
        found.sort_unstable();
        found
    }

    /// Calls `found` with the number of each box that touches `area`, in any order.
    fn visit(&self, area: &Box2, mut found: impl FnMut(usize)) {
        self.visit_node(self.level_ends.len() - 1, 0, area, &mut found);
    }

    /// Looks at the boxes of `level` from its `first` on, up to `NODE` of them.
    fn visit_node(&self, level: usize, first: usize, area: &Box2, found: &mut impl FnMut(usize)) {
        let start = if level == 0 { 0 } else { self.level_ends[level - 1] };
        let from = start + first;
        let to = (from + NODE).min(self.level_ends[level]);
        for (i, b) in (first..).zip(&self.boxes[from..to]) {
            if !b.touches(area) {
                continue;
            }
            if level == 0 {
                found(self.ids[i]);
            } else {
                self.visit_node(level - 1, i * NODE, area, found);
            }
        }
    }
}

/// An edge that isn't level, from its lower to its upper end.
#[derive(Debug, Clone, Copy)]
struct Edge {
    a: Point2,
    b: Point2,
}

/// Finds the area that holds a point. It can't be changed once it is built.
#[derive(Debug, Clone)]
pub struct AreaIndex {
    boxes: BoxIndex,
    edges: Vec<Edge>,
    /// Where the edges of each area end in `edges`.
    edge_ends: Vec<usize>,
}

/// Whether `ends` rises by at least `least` each time and ends at `total`.
fn fits(ends: &[usize], least: usize, total: usize) -> bool {
    let mut start = 0;
    for &end in ends {
        if end < start || end - start < least {
            return false;
        }
        start = end;
    }
    start == total
}

impl AreaIndex {
    pub fn build(
        points: &[Point2],
        ring_ends: &[usize],
        area_ends: &[usize],
    ) -> Result<AreaIndex, IndexError> {
        if !fits(ring_ends, 3, points.len()) || !fits(area_ends, 1, ring_ends.len()) {
            return Err(IndexError::InvalidRings);
        }
        if !points.iter().all(|p| p.x.abs() <= MAX_CORNER && p.y.abs() <= MAX_CORNER) {
            return Err(IndexError::InvalidCoordinate);
        }
        let mut boxes = Vec::with_capacity(area_ends.len());
        let mut edges = Vec::with_capacity(points.len());
        let mut edge_ends = Vec::with_capacity(area_ends.len());
        let (mut ring, mut from) = (0, 0);
        for &area_end in area_ends {
            let first = from;
            for &to in &ring_ends[ring..area_end] {
                let corners = &points[from..to];
                let mut last = corners[corners.len() - 1];
                for &p in corners {
                    if last.y < p.y {
                        edges.push(Edge { a: last, b: p });
                    } else if p.y < last.y {
                        edges.push(Edge { a: p, b: last });
                    }
                    last = p;
                }
                from = to;
            }
            ring = area_end;
            let corner = Box2 {
                min_x: points[first].x,
                min_y: points[first].y,
                max_x: points[first].x,
                max_y: points[first].y,
            };
            boxes.push(points[first..from].iter().fold(corner, |a, p| Box2 {
                min_x: a.min_x.min(p.x),
                min_y: a.min_y.min(p.y),
                max_x: a.max_x.max(p.x),
                max_y: a.max_y.max(p.y),
            }));
            edge_ends.push(edges.len());
        }
        Ok(AreaIndex { boxes: BoxIndex::build(&boxes)?, edges, edge_ends })
    }

    /// The number of the area that holds each point, the lowest one if there are several.
    pub fn locate(
        &self,
        points: &[Point2],
        workers: usize,
    ) -> Result<Vec<Option<usize>>, IndexError> {
        if workers == 0 || workers > MAX_WORKERS {
            return Err(IndexError::InvalidWorkers);
        }
        let mut found = vec![None; points.len()];
        let chunks = Mutex::new(points.chunks(CHUNK).zip(found.chunks_mut(CHUNK)));
        let work = || {
            // The lock is only held while taking the next chunk.
            while let Some((points, found)) = { chunks.lock().unwrap().next() } {
                for (p, answer) in points.iter().zip(found) {
                    *answer = self.locate_one(*p);
                }
            }
        };
        let helpers = workers.min(points.len().div_ceil(CHUNK)).saturating_sub(1);
        std::thread::scope(|scope| {
            for _ in 0..helpers {
                scope.spawn(work);
            }
            work();
        });
        Ok(found)
    }

    fn locate_one(&self, p: Point2) -> Option<usize> {
        let mut best = None;
        self.boxes.visit(&Box2 { min_x: p.x, min_y: p.y, max_x: p.x, max_y: p.y }, |area| {
            if best.is_none_or(|b| area < b) && self.holds(area, p) {
                best = Some(area);
            }
        });
        best
    }

    fn holds(&self, area: usize, p: Point2) -> bool {
        let start = if area == 0 { 0 } else { self.edge_ends[area - 1] };
        let mut inside = false;
        for Edge { a, b } in &self.edges[start..self.edge_ends[area]] {
            // Of the two ends, only `b` is above `p`.
            if a.y <= p.y && p.y < b.y {
                inside ^= p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x;
            }
        }
        inside
    }
}
