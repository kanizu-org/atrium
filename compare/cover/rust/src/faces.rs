//! Steps 2 and 3: the pieces between the borders, the areas that each one is inside of, and who
//! gets the pieces that several areas claim.

use std::cmp::Ordering;

use crate::OverlapRule;
use crate::nodes::{AreaLists, Line, NONE, Net, Order, Share, Spot, Visitor, sweep, turn};

/// The number of the endless face, which is no piece.
pub const OUTSIDE: usize = 0;

/// The pieces that the borders cut the plane into. An arrow belongs to the face on its left.
pub struct Faces {
    /// For each arrow, the next one around the same face.
    pub after: Vec<usize>,
    /// For each arrow, the loop that it is part of.
    pub loop_of: Vec<usize>,
    pub loops: Vec<Loop>,
    pub faces: Vec<Face>,
    /// For each face, the areas that it is inside of.
    pub inside: AreaLists,
}

/// Arrows that follow each other around a face. A face has one loop around it, and one more around
/// each group of borders that lies in it.
#[derive(Clone, Copy)]
pub struct Loop {
    /// One of the arrows that leave its lowest node.
    pub first: usize,
    /// Above zero when it goes around its face, below when it goes around borders in it.
    pub double_area: i64,
    pub face: usize,
}

#[derive(Clone, Copy)]
pub struct Face {
    pub double_area: i64,
    /// The loop around it. `NONE` for the endless one.
    pub outline: usize,
}

impl Faces {
    pub fn of_arrow(&self, arrow: usize) -> usize {
        self.loops[self.loop_of[arrow]].face
    }

    /// The arrows of a loop, from its first one on.
    pub fn arrows(&self, number: usize) -> impl Iterator<Item = usize> {
        let first = self.loops[number].first;
        std::iter::successors(Some(first), move |&arrow| {
            Some(self.after[arrow]).filter(|&next| next != first)
        })
    }
}

/// Orders the directions from `center` to `a` and to `b` counter-clockwise, from just after
/// straight down.
pub fn by_direction(center: Spot, a: Spot, b: Spot) -> Ordering {
    (a < center).cmp(&(b < center)).then_with(|| 0.cmp(&turn(center, a, b)))
}

pub fn find_faces(net: &Net) -> Faces {
    let after = arrows_after(net);
    let (loop_of, mut loops) = find_loops(net, &after);

    // Every connected group of borders has one loop around it on the outside. The groups come from
    // left to right, so that the one around another comes first.
    let mut groups: Vec<usize> = (0..loops.len()).filter(|&l| loops[l].double_area < 0).collect();
    groups.sort_unstable_by_key(|&l| net.tail(loops[l].first));
    let arrows_below = find_arrows_below(net, &groups, &loops);

    let mut faces = vec![Face { double_area: 0, outline: NONE }];
    let mut inside = AreaLists::default();
    inside.push_odd(&mut []);
    let mut waiting = Vec::new();
    let mut areas = Vec::new();
    for (&group, &below) in groups.iter().zip(&arrows_below) {
        let face = if below == NONE { OUTSIDE } else { loops[loop_of[below]].face };
        loops[group].face = face;
        faces[face].double_area += loops[group].double_area;
        waiting.push(group);
        // Across a border, exactly the areas that it belongs to change.
        while let Some(from) = waiting.pop() {
            let first = loops[from].first;
            let mut arrow = first;
            loop {
                let next = loop_of[arrow ^ 1];
                if loops[next].face == NONE {
                    areas.clear();
                    areas.extend_from_slice(inside.get(loops[from].face));
                    areas.extend_from_slice(net.borders.areas.get(arrow >> 1));
                    inside.push_odd(&mut areas);
                    loops[next].face = faces.len();
                    faces.push(Face { double_area: loops[next].double_area, outline: next });
                    waiting.push(next);
                }
                arrow = after[arrow];
                if arrow == first {
                    break;
                }
            }
        }
    }
    faces[OUTSIDE].double_area = 0;
    Faces { after, loop_of, loops, faces, inside }
}

/// For each arrow, the next one around the face on its left.
fn arrows_after(net: &Net) -> Vec<usize> {
    // The arrows that leave each node, sorted by node first.
    let count = 2 * net.borders.sides.len();
    let mut ends = vec![0; net.nodes.len() + 1];
    for arrow in 0..count {
        ends[net.tail(arrow) + 1] += 1;
    }
    for i in 1..ends.len() {
        ends[i] += ends[i - 1];
    }
    let mut free = ends.clone();
    let mut leaving = vec![0; count];
    for arrow in 0..count {
        let tail = net.tail(arrow);
        leaving[free[tail]] = arrow;
        free[tail] += 1;
    }

    let mut after = vec![0; count];
    for (node, range) in ends.windows(2).enumerate() {
        let around = &mut leaving[range[0]..range[1]];
        let head = |arrow: usize| net.nodes[net.head(arrow)];
        around.sort_unstable_by(|&a, &b| by_direction(net.nodes[node], head(a), head(b)));
        // Whoever arrives here goes on with the next arrow clockwise.
        let Some(&(mut previous)) = around.last() else { continue };
        for &arrow in around.iter() {
            after[arrow ^ 1] = previous;
            previous = arrow;
        }
    }
    after
}

fn find_loops(net: &Net, after: &[usize]) -> (Vec<usize>, Vec<Loop>) {
    let mut loop_of = vec![NONE; after.len()];
    let mut loops = Vec::new();
    for start in 0..after.len() {
        if loop_of[start] != NONE {
            continue;
        }
        let origin = net.nodes[net.tail(start)];
        let (mut first, mut double_area) = (start, 0_i64);
        let mut arrow = start;
        while loop_of[arrow] == NONE {
            loop_of[arrow] = loops.len();
            if net.tail(arrow) < net.tail(first) {
                first = arrow;
            }
            // The sum fits in the end, even if it doesn't on the way.
            let part = turn(origin, net.nodes[net.tail(arrow)], net.nodes[net.head(arrow)]);
            double_area = double_area.wrapping_add(part);
            arrow = after[arrow];
        }
        loops.push(Loop { first, double_area, face: NONE });
    }
    (loop_of, loops)
}

/// For the lowest node of each group, an arrow of another group that has the node in the face on
/// its left. `NONE` where the node lies outside.
fn find_arrows_below(net: &Net, groups: &[usize], loops: &[Loop]) -> Vec<usize> {
    let mut arrows = vec![NONE; groups.len()];
    // Most data hangs together.
    if groups.len() < 2 {
        return arrows;
    }
    let spots = |side: usize| (net.nodes[net.tail(2 * side)], net.nodes[net.head(2 * side)]);
    let is_upright = |side: usize| spots(side).0.x == spots(side).1.x;
    let sides: Vec<usize> = (0..net.borders.sides.len()).filter(|&s| !is_upright(s)).collect();
    let lines: Vec<Line> = sides.iter().map(|&s| Line { a: spots(s).0, b: spots(s).1 }).collect();
    let stops: Vec<Spot> = groups.iter().map(|&l| net.nodes[net.tail(loops[l].first)]).collect();
    sweep(&lines, &stops, &mut NestFinder { sides: &sides, stops: &stops, arrows: &mut arrows });
    arrows
}

struct NestFinder<'a> {
    /// The side of each line.
    sides: &'a [usize],
    stops: &'a [Spot],
    arrows: &'a mut [usize],
}

impl Visitor for NestFinder<'_> {
    fn meets(&mut self, _: usize, _: Share) {}

    fn stop(&mut self, order: &Order, stop: usize) {
        // Its own group doesn't get in the way, because all of it starts here or later.
        let slot = order.around(self.stops[stop]).0;
        if slot != NONE {
            // From the low to the high end, the upper face is on the left.
            self.arrows[stop] = 2 * self.sides[order.line(slot)];
        }
    }
}

/// For each face, the area that keeps it. `NONE` for gaps and the endless one.
pub fn find_owners(faces: &Faces, areas: usize, rule: OverlapRule) -> Vec<usize> {
    let mut surface = vec![0; areas];
    for (face, Face { double_area, .. }) in faces.faces.iter().enumerate() {
        for &area in faces.inside.get(face) {
            surface[area] += double_area;
        }
    }
    let pick = |inside: &[usize]| match rule {
        OverlapRule::First => inside.first().copied(),
        OverlapRule::Smallest => inside.iter().copied().min_by_key(|&area| (surface[area], area)),
        OverlapRule::Largest => inside.iter().copied().min_by_key(|&area| (-surface[area], area)),
    };
    (0..faces.faces.len()).map(|face| pick(faces.inside.get(face)).unwrap_or(NONE)).collect()
}
