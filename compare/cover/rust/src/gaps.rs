//! Step 4: which empty pieces are narrow gaps, and how a gap is shared out among its neighbours.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use fibrin_mesh::{GridPoint, triangulate_touching};
use marrow_join::{Box2, BoxIndex, Point2};
use marrow_label::{LabelOptions, label_point};

use crate::faces::{Faces, OUTSIDE};
use crate::nodes::{Borders, NONE, Net, Side, Spot, turn};

/// How close `label_point` has to get to the largest circle, and how long it may look.
const TOLERANCE: f64 = 0.25;
const MAX_CELLS: u64 = 100_000;

/// How often the triangles of a gap are cut in two at most, to find out how far from the border
/// they get. The second one is for each triangle.
const MAX_CUTS: usize = 10_000;
const MORE_CUTS: usize = 20;

/// What rounding can add to a distance.
const ROUNDING: f64 = 0.0005;

/// An empty piece with a border on all sides.
pub struct Gap {
    pub face: usize,
    /// The arrows around it, one ring after another, with the outline first. The gap is on their
    /// left.
    border: Vec<usize>,
    /// Where each ring ends in `border`.
    ring_ends: Vec<usize>,
    mesh: Mesh,
}

/// A gap cut into triangles.
///
/// The sides of the triangle `t` are `3 * t`, `3 * t + 1` and `3 * t + 2`, each from its corner to
/// the next one. After those of all triangles come the arrows of the border.
struct Mesh {
    /// Nodes, counter-clockwise, the lowest one first.
    triangles: Vec<[usize; 3]>,
    /// For each side, the same one seen from the other side of it.
    other_side: Vec<usize>,
}

/// The gaps that are at most `max_gap` wide.
pub fn find_gaps(net: &Net, faces: &Faces, max_gap: i64) -> Vec<Gap> {
    if max_gap == 0 {
        return Vec::new();
    }
    let empty = |face: usize| face != OUTSIDE && faces.inside.get(face).is_empty();
    // The loop around each empty face comes before those around the borders in it.
    let mut loops: Vec<(usize, bool, usize, usize)> = (0..)
        .zip(&faces.loops)
        .filter(|(_, l)| empty(l.face))
        .map(|(i, l)| (l.face, l.double_area < 0, net.tail(l.first), i))
        .collect();
    loops.sort_unstable();

    let mut gaps = Vec::new();
    for rings in loops.chunk_by(|a, b| a.0 == b.0) {
        let mut border = Vec::new();
        let mut ring_ends = Vec::new();
        for &(_, _, _, ring) in rings {
            border.extend(faces.arrows(ring));
            ring_ends.push(border.len());
        }
        // Never skips one: the border of a piece can always be cut into triangles.
        let Some(mesh) = cut(net, &border, &ring_ends) else { continue };
        let gap = Gap { face: rings[0].0, border, ring_ends, mesh };
        if gap.is_narrow(net, max_gap) {
            gaps.push(gap);
        }
    }
    gaps
}

impl Gap {
    /// The areas along the border, rising.
    pub fn neighbours(&self, net: &Net) -> Vec<usize> {
        let sides = self.border.iter().map(|arrow| net.borders.areas.get(arrow >> 1));
        let mut areas: Vec<usize> = sides.flatten().copied().collect();
        areas.sort_unstable();
        areas.dedup();
        areas
    }

    fn is_narrow(&self, net: &Net, max_gap: i64) -> bool {
        // The triangles settle it for most gaps. Without them, the search in a gap of 1 cm by 1 km
        // would run out of cells, and the one in a gap with many corners would take long.
        let width = max_gap as f64;
        if let Some(answer) = self.mesh.is_within(net, &self.border, width / 2.0) {
            return answer;
        }

        let corners = self.border.iter().map(|&arrow| place(net.nodes[net.tail(arrow)]));
        let points: Vec<_> = corners.map(|p| marrow_label::Point2 { x: p.x, y: p.y }).collect();
        let options = LabelOptions { tolerance: TOLERANCE, max_cells: MAX_CELLS };
        // `gap` tells how much larger a circle can be. It is only above the tolerance where the search
        // ran out of cells.
        label_point(&points, &self.ring_ends, options).is_ok_and(|found| {
            2.0 * (found.distance + found.gap) <= width
                || found.gap <= TOLERANCE && 2.0 * (found.distance - ROUNDING) <= width
        })
    }

    /// Gives the gap to its neighbours, and returns those that got some of it, rising.
    ///
    /// `owners` holds the area on the left of each arrow. This fills it in along the border, and
    /// adds the new borders in the middle of the gap to `inner`.
    pub fn share_out(&self, net: &Net, owners: &mut [usize], inner: &mut Borders) -> Vec<usize> {
        let mesh = &self.mesh;
        let count = mesh.triangles.len();
        let mut taken = vec![NONE; count];
        // For each side, the border that its triangle can be reached from across it.
        let mut offers = vec![NONE; 3 * count];
        let mut waiting = BinaryHeap::new();
        // The triangle that stays closest to that border goes first. Otherwise one area could go on
        // through a long gap, past all its neighbours.
        let entry = |side: usize, arrow: usize| {
            let from_border = Reverse(mesh.reach(net, side / 3, arrow));
            let (from, to) = mesh.ends(side);
            (from_border, Reverse((from.min(to), from.max(to))), side)
        };
        for (i, &arrow) in self.border.iter().enumerate() {
            let side = mesh.other_side[3 * count + i];
            offers[side] = arrow;
            waiting.push(entry(side, arrow));
        }
        while let Some((.., side)) = waiting.pop() {
            let triangle = side / 3;
            if taken[triangle] != NONE {
                continue;
            }
            let arrow = offers[side];
            taken[triangle] = owners[arrow ^ 1];
            for &across in &mesh.other_side[3 * triangle..3 * triangle + 3] {
                if across < 3 * count && taken[across / 3] == NONE {
                    offers[across] = arrow;
                    waiting.push(entry(across, arrow));
                }
            }
        }

        for (i, &arrow) in self.border.iter().enumerate() {
            owners[arrow] = taken[mesh.other_side[3 * count + i] / 3];
        }
        for (side, &across) in mesh.other_side[..3 * count].iter().enumerate() {
            // Each side is there twice.
            if across < side && taken[across / 3] != taken[side / 3] {
                let (from, to) = mesh.ends(side);
                inner.push(Side::between(from, to), &mut [taken[across / 3], taken[side / 3]]);
            }
        }
        taken.sort_unstable();
        taken.dedup();
        taken
    }
}

fn length_squared(a: Spot, b: Spot) -> i64 {
    (b.x - a.x) * (b.x - a.x) + (b.y - a.y) * (b.y - a.y)
}

/// The squared distance from `p` to the line between `a` and `b`, rounded down.
fn squared_distance(p: Spot, a: Spot, b: Spot) -> i64 {
    let length = length_squared(a, b);
    let along = (p.x - a.x) * (b.x - a.x) + (p.y - a.y) * (b.y - a.y);
    if along <= 0 {
        length_squared(a, p)
    } else if along >= length {
        length_squared(b, p)
    } else {
        let area = i128::from(turn(a, b, p));
        (area * area / i128::from(length)) as i64
    }
}

/// Cuts a gap into triangles, always the same ones for the same shape.
fn cut(net: &Net, border: &[usize], ring_ends: &[usize]) -> Option<Mesh> {
    let points: Vec<GridPoint> = border
        .iter()
        .map(|&arrow| net.nodes[net.tail(arrow)])
        .map(|p| GridPoint { x: p.x as i32, y: p.y as i32 })
        .collect();
    let triangles = triangulate_touching(&points, ring_ends).ok()?;
    let triangles = triangles.iter().map(|t| turned([t.a, t.b, t.c].map(|i| net.tail(border[i]))));
    let mesh = Mesh::new(net, border, triangles.collect());
    Some(match mesh.settle_circles(net) {
        Some(triangles) => Mesh::new(net, border, triangles),
        None => mesh,
    })
}

/// The same triangle with its lowest corner first.
fn turned([a, b, c]: [usize; 3]) -> [usize; 3] {
    if a < b && a < c {
        [a, b, c]
    } else if b < c {
        [b, c, a]
    } else {
        [c, a, b]
    }
}

impl Mesh {
    fn new(net: &Net, border: &[usize], triangles: Vec<[usize; 3]>) -> Mesh {
        let of_triangles = triangles.iter().flat_map(|&[a, b, c]| [(a, b), (b, c), (c, a)]);
        let of_border = border.iter().map(|&arrow| (net.tail(arrow), net.head(arrow)));
        // Each side is there twice: from two triangles, or from a triangle and the border.
        let mut sides: Vec<(u64, usize)> = of_triangles
            .chain(of_border)
            .map(|(from, to)| (from.min(to) as u64) << 32 | from.max(to) as u64)
            .zip(0..)
            .collect();
        sides.sort_unstable();
        let mut other_side = vec![NONE; sides.len()];
        for &[(_, one), (_, other)] in sides.as_chunks::<2>().0 {
            other_side[one] = other;
            other_side[other] = one;
        }
        Mesh { triangles, other_side }
    }

    /// The nodes that a side of a triangle runs between.
    fn ends(&self, side: usize) -> (usize, usize) {
        let corners = &self.triangles[side / 3];
        (corners[side % 3], corners[(side + 1) % 3])
    }

    /// How far the farthest corner of a triangle lies from a side of the border, squared and rounded
    /// down.
    fn reach(&self, net: &Net, triangle: usize, arrow: usize) -> i64 {
        let (a, b) = (net.nodes[net.tail(arrow)], net.nodes[net.head(arrow)]);
        let corners = self.triangles[triangle].map(|node| squared_distance(net.nodes[node], a, b));
        corners.into_iter().max().unwrap_or(0)
    }

    /// Where more than three corners lie on a circle, `triangulate` may cut between them in any
    /// way. This cuts from the lowest one to all others. `None` when there is no such place.
    fn settle_circles(&self, net: &Net) -> Option<Vec<[usize; 3]>> {
        let count = self.triangles.len();
        let on_circle = |side: usize| {
            let across = self.other_side[side];
            let [a, b, c] = self.triangles[side / 3].map(|n| net.nodes[n]);
            across < 3 * count && {
                let far = self.triangles[across / 3][(across + 2) % 3];
                share_circle(a, b, c, net.nodes[far])
            }
        };
        if !(0..3 * count).any(on_circle) {
            return None;
        }

        let mut settled = Vec::with_capacity(count);
        let mut done = vec![false; count];
        let mut waiting = Vec::new();
        let mut corners = Vec::new();
        for start in 0..count {
            if done[start] {
                continue;
            }
            done[start] = true;
            waiting.push(start);
            corners.clear();
            while let Some(triangle) = waiting.pop() {
                corners.extend(self.triangles[triangle]);
                let sides = 3 * triangle..3 * triangle + 3;
                for (side, &across) in sides.clone().zip(&self.other_side[sides]) {
                    let next = across / 3;
                    if on_circle(side) && !done[next] {
                        done[next] = true;
                        waiting.push(next);
                    }
                }
            }
            corners.sort_unstable();
            corners.dedup();
            let lowest = corners[0];
            let spot = |n: usize| net.nodes[n];
            corners[1..].sort_unstable_by(|&a, &b| 0.cmp(&turn(spot(lowest), spot(a), spot(b))));
            settled.extend(corners[1..].windows(2).map(|pair| [lowest, pair[0], pair[1]]));
        }
        Some(settled)
    }

    /// Compares the largest circle in the gap with one of the radius `reach`. `None` when the two
    /// are too close to tell.
    fn is_within(&self, net: &Net, border: &[usize], reach: f64) -> Option<bool> {
        let walls = Walls::new(net, border)?;
        // Neither answer may hang on the last digit of a float.
        let (close, far) = (reach + ROUNDING, reach + 2.0 * ROUNDING);
        let mut answer = Some(true);
        let mut cuts_left = MAX_CUTS + MORE_CUTS * self.triangles.len();
        for triangle in &self.triangles {
            let mut waiting = vec![triangle.map(|node| place(net.nodes[node]))];
            // In turn, so that a wide place turns up before the cuts run out somewhere else.
            let mut next = 0;
            while let Some(&[a, b, c]) = waiting.get(next) {
                next += 1;
                let middle = Point2 { x: (a.x + b.x + c.x) / 3.0, y: (a.y + b.y + c.y) / 3.0 };
                let near = walls.near(middle, far);
                let ways = near.iter().map(|&wall| walls.way_to(wall, middle));
                let Some(way) = ways.min_by(|v, w| length_of(*v).total_cmp(&length_of(*w))) else {
                    return Some(false);
                };
                // When its corners are close enough to one side, all of the triangle is.
                let mut together = [false; 3];
                let mut is_close = false;
                for wall in near {
                    let [at_a, at_b, at_c] = [a, b, c].map(|p| length_of(walls.way_to(wall, p)) <= close);
                    is_close |= at_a && at_b && at_c;
                    together[0] |= at_a && at_b;
                    together[1] |= at_b && at_c;
                    together[2] |= at_c && at_a;
                }
                if is_close {
                    continue;
                }
                // Straight away from the nearest side is the best place to look for a wide spot. If
                // nothing is near it, there is no border on the way there, so it's in the gap.
                let more = (far + ROUNDING) / length_of(way) - 1.0;
                let spot = Point2 { x: middle.x + more * way.x, y: middle.y + more * way.y };
                if more.is_finite() && walls.near(spot, far).is_empty() {
                    return Some(false);
                }
                if cuts_left == 0 {
                    // Goes on, because a wide place in another triangle still settles it.
                    answer = None;
                    break;
                }
                cuts_left -= 1;
                waiting.extend(cut_in_two([a, b, c], together));
            }
        }
        answer
    }
}

fn place(spot: Spot) -> Point2 {
    Point2 { x: spot.x as f64, y: spot.y as f64 }
}

fn length_of(way: Point2) -> f64 {
    (way.x * way.x + way.y * way.y).sqrt()
}

/// The sides of a border in floats, with an index.
struct Walls {
    ends: Vec<(Point2, Point2)>,
    index: BoxIndex,
}

impl Walls {
    /// Never `None`, because all coordinates are finite.
    fn new(net: &Net, border: &[usize]) -> Option<Walls> {
        let spot = |node: usize| place(net.nodes[node]);
        let ends: Vec<(Point2, Point2)> =
            border.iter().map(|&arrow| (spot(net.tail(arrow)), spot(net.head(arrow)))).collect();
        let around = |(a, b): &(Point2, Point2)| Box2 {
            min_x: a.x.min(b.x),
            min_y: a.y.min(b.y),
            max_x: a.x.max(b.x),
            max_y: a.y.max(b.y),
        };
        let boxes: Vec<Box2> = ends.iter().map(around).collect();
        Some(Walls { ends, index: BoxIndex::build(&boxes).ok()? })
    }

    /// The numbers of all sides that are at most `reach` away from `p`.
    fn near(&self, p: Point2, reach: f64) -> Vec<usize> {
        let mut found = self.index.search(Box2 {
            min_x: p.x - reach,
            min_y: p.y - reach,
            max_x: p.x + reach,
            max_y: p.y + reach,
        });
        found.retain(|&wall| length_of(self.way_to(wall, p)) <= reach);
        found
    }

    /// The way to `p` from the nearest place on a side.
    fn way_to(&self, wall: usize, p: Point2) -> Point2 {
        let (a, b) = self.ends[wall];
        let (way_x, way_y) = (b.x - a.x, b.y - a.y);
        let (x, y) = (p.x - a.x, p.y - a.y);
        let along = (x * way_x + y * way_y) / (way_x * way_x + way_y * way_y);
        let along = along.clamp(0.0, 1.0);
        Point2 { x: x - along * way_x, y: y - along * way_y }
    }
}

/// Cuts a triangle through the middle of one of its sides `ab`, `bc` and `ca`: the longest one
/// whose ends aren't close to the border `together`, or else the longest one.
///
/// A long and thin triangle is close to one side of the gap here and to the other one there. This
/// cuts it along its length, where cutting the longest side would take a lot of cuts.
fn cut_in_two([a, b, c]: [Point2; 3], together: [bool; 3]) -> [[Point2; 3]; 2] {
    let turned = [[a, b, c], [b, c, a], [c, a, b]];
    let length = |p: Point2, q: Point2| length_of(Point2 { x: q.x - p.x, y: q.y - p.y });
    let worth = |i: usize| (!together[i], length(turned[i][0], turned[i][1]));
    let best = (1..3).fold(0, |best, i| if worth(i) > worth(best) { i } else { best });
    let [a, b, c] = turned[best];
    let middle = Point2 { x: (a.x + b.x) / 2.0, y: (a.y + b.y) / 2.0 };
    [[a, middle, c], [middle, b, c]]
}

/// Whether `d` lies on the circle through `a`, `b` and `c`.
fn share_circle(a: Spot, b: Spot, c: Spot, d: Spot) -> bool {
    let from_d = |p: Spot| (p.x - d.x, p.y - d.y);
    let ((ax, ay), (bx, by), (cx, cy)) = (from_d(a), from_d(b), from_d(c));
    let term = |x: i64, y: i64, area: i64| i128::from(x * x + y * y) * i128::from(area);
    term(ax, ay, bx * cy - by * cx) + term(bx, by, cx * ay - cy * ax) + term(cx, cy, ax * by - ay * bx) == 0
}
