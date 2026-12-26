//! Step 1: every corner and every crossing becomes a node, and every edge runs through the nodes
//! whose pixels it passes. Also holds the sweep, which the next step uses too.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use fibrin_mesh::GridPoint;

/// No slot, no line, no area.
pub const NONE: usize = usize::MAX;

/// A place on the grid. Sorts from left to right, then upward.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Spot {
    pub x: i64,
    pub y: i64,
}

/// Added to a coordinate, so that it fits in 32 bits without a sign.
const SHIFT: i64 = 1 << 31;

impl Spot {
    pub fn of(p: GridPoint) -> Spot {
        Spot { x: p.x.into(), y: p.y.into() }
    }

    /// One number that sorts as the place does. Such numbers sort much faster than places.
    fn key(self) -> u64 {
        ((self.x + SHIFT) as u64) << 32 | (self.y + SHIFT) as u64
    }

    fn from_key(key: u64) -> Spot {
        Spot { x: (key >> 32) as i64 - SHIFT, y: (key & 0xffff_ffff) as i64 - SHIFT }
    }

    fn flipped(self) -> Spot {
        Spot { x: self.y, y: self.x }
    }
}

/// Twice the area of `a`, `b`, `c`: above zero when they turn left. At most 2.1 * 10^18.
pub fn turn(a: Spot, b: Spot, c: Spot) -> i64 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

/// A list of area numbers, rising, for each of many things.
#[derive(Default)]
pub struct AreaLists {
    areas: Vec<usize>,
    ends: Vec<usize>,
}

impl AreaLists {
    pub fn get(&self, i: usize) -> &[usize] {
        let start = if i == 0 { 0 } else { self.ends[i - 1] };
        &self.areas[start..self.ends[i]]
    }

    /// Adds the list of all areas that are in `areas` an odd number of times. Sorts `areas`.
    pub fn push_odd(&mut self, areas: &mut [usize]) {
        areas.sort_unstable();
        for same in areas.chunk_by(|a, b| a == b) {
            if same.len() % 2 == 1 {
                self.areas.push(same[0]);
            }
        }
        self.ends.push(self.areas.len());
    }
}

/// A straight piece of border between two nodes.
#[derive(Clone, Copy)]
pub struct Side {
    /// The end that comes first from left to right.
    pub low: usize,
    pub high: usize,
}

impl Side {
    /// Between two nodes, whichever comes first.
    pub fn between(a: usize, b: usize) -> Side {
        Side { low: a.min(b), high: a.max(b) }
    }

    /// One number that sorts as the side does.
    fn key(self) -> u64 {
        (self.low as u64) << 32 | self.high as u64
    }

    fn from_key(key: u64) -> Side {
        Side { low: (key >> 32) as usize, high: (key & 0xffff_ffff) as usize }
    }
}

/// Sides, and for each one the areas that it is a border of.
#[derive(Default)]
pub struct Borders {
    pub sides: Vec<Side>,
    pub areas: AreaLists,
}

impl Borders {
    /// Adds a side with all areas that are in `areas` an odd number of times, if there are any.
    pub fn push(&mut self, side: Side, areas: &mut [usize]) {
        self.areas.push_odd(areas);
        if self.areas.get(self.sides.len()).is_empty() {
            self.areas.ends.pop();
        } else {
            self.sides.push(side);
        }
    }
}

/// All borders, as sides that meet only in nodes.
///
/// Each side counts as two arrows: `2 * side` from its low to its high end, and `2 * side + 1`
/// back.
pub struct Net {
    /// From left to right, then upward. Some may be on no side.
    pub nodes: Vec<Spot>,
    pub borders: Borders,
}

impl Net {
    /// The node that an arrow leaves from.
    pub fn tail(&self, arrow: usize) -> usize {
        let side = self.borders.sides[arrow >> 1];
        if arrow & 1 == 0 { side.low } else { side.high }
    }

    pub fn head(&self, arrow: usize) -> usize {
        self.tail(arrow ^ 1)
    }
}

pub fn build_net(points: &[GridPoint], ring_ends: &[usize], area_ends: &[usize]) -> Net {
    let (lines, areas) = collect_edges(points, ring_ends, area_ends);
    let mut keys: Vec<u64> = points.iter().map(|&p| Spot::of(p).key()).collect();
    add_crossings(&lines, &mut keys);
    keys.sort_unstable();
    keys.dedup();

    let node_at = |spot: Spot| keys.binary_search(&spot.key()).expect("every corner is a node");
    let mut edges = Borders { sides: Vec::with_capacity(lines.len()), areas: AreaLists::default() };
    let mut owners = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        owners.clear();
        owners.extend_from_slice(areas.get(i));
        edges.push(Side { low: node_at(line.a), high: node_at(line.b) }, &mut owners);
    }
    let nodes: Vec<Spot> = keys.iter().map(|&key| Spot::from_key(key)).collect();
    let borders = split_edges(&edges, &nodes);
    Net { nodes, borders }
}

/// The edges that came in, each place once, and the areas that have them an odd number of times.
/// Those that no area has still make nodes.
fn collect_edges(points: &[GridPoint], ring_ends: &[usize], area_ends: &[usize]) -> (Vec<Line>, AreaLists) {
    let mut found = Vec::with_capacity(points.len());
    let (mut ring, mut from) = (0, 0);
    for (area, &area_end) in area_ends.iter().enumerate() {
        for &to in &ring_ends[ring..area_end] {
            let mut last = Spot::of(points[to - 1]).key();
            for &p in &points[from..to] {
                let next = Spot::of(p).key();
                if last != next {
                    found.push((last.min(next), last.max(next), area));
                }
                last = next;
            }
            from = to;
        }
        ring = area_end;
    }
    found.sort_unstable();

    let mut lines = Vec::with_capacity(found.len());
    let mut areas = AreaLists::default();
    let mut owners = Vec::new();
    for same in found.chunk_by(|a, b| (a.0, a.1) == (b.0, b.1)) {
        lines.push(Line { a: Spot::from_key(same[0].0), b: Spot::from_key(same[0].1) });
        owners.clear();
        owners.extend(same.iter().map(|&(_, _, area)| area));
        areas.push_odd(&mut owners);
    }
    (lines, areas)
}

/// Makes every edge run through the nodes whose pixels it passes. Sides in the same place become
/// one, and an area that has two of them has none.
///
/// A part of an edge lies a little beside it, so it may pass a pixel that the edge doesn't. It
/// stays as it is: the parts meet only in nodes all the same.
fn split_edges(edges: &Borders, nodes: &[Spot]) -> Borders {
    let node_of = |pass: u64| (pass & 0xffff_ffff) as usize;
    let mut parts = Vec::with_capacity(2 * edges.sides.len());
    for run in find_passes(&edges.sides, nodes).chunk_by_mut(|a, b| *a >> 32 == *b >> 32) {
        let number = (run[0] >> 32) as usize;
        let side = edges.sides[number];
        if nodes[side.low].y > nodes[side.high].y {
            // It goes down, so it passes nodes above each other the other way around.
            for column in run.chunk_by_mut(|&m, &n| nodes[node_of(m)].x == nodes[node_of(n)].x) {
                column.reverse();
            }
        }
        for pair in run.windows(2) {
            parts.push((Side::between(node_of(pair[0]), node_of(pair[1])).key(), number));
        }
    }

    parts.sort_unstable();
    let mut borders = Borders::default();
    let mut owners = Vec::new();
    for same in parts.chunk_by(|a, b| a.0 == b.0) {
        owners.clear();
        for &(_, number) in same {
            owners.extend_from_slice(edges.areas.get(number));
        }
        borders.push(Side::from_key(same[0].0), &mut owners);
    }
    borders
}

/// Adds the nodes of all places where two edges cross, except where that is a corner anyway.
fn add_crossings(edges: &[Line], keys: &mut Vec<u64>) {
    let (uprights, lines): (Vec<Line>, Vec<Line>) = edges.iter().partition(|e| e.a.x == e.b.x);
    let stops: Vec<Spot> = uprights.iter().map(|e| e.a).collect();
    sweep(&lines, &stops, &mut CrossingFinder { lines: &lines, uprights: &uprights, keys });
}

struct CrossingFinder<'a> {
    lines: &'a [Line],
    uprights: &'a [Line],
    keys: &'a mut Vec<u64>,
}

impl Visitor for CrossingFinder<'_> {
    fn meets(&mut self, line: usize, along: Share) {
        let Line { a, b } = self.lines[line];
        let spot = Spot { x: a.x + along.rounded(b.x - a.x), y: a.y + along.rounded(b.y - a.y) };
        self.keys.push(spot.key());
    }

    fn stop(&mut self, order: &Order, stop: usize) {
        let upright = self.uprights[stop];
        let mut slot = order.around(upright.a).1;
        while slot != NONE {
            let Line { a, b } = self.lines[order.line(slot)];
            if turn(a, b, upright.b) < 0 {
                break;
            }
            let along = Share { part: upright.a.x - a.x, of: b.x - a.x };
            let spot = Spot { x: upright.a.x, y: a.y + along.rounded(b.y - a.y) };
            self.keys.push(spot.key());
            slot = order.above(slot);
        }
    }
}

/// All pairs of a side and a node whose pixel it passes, with both of its ends among them: the
/// side in the high half of the number, the node in the low half. Sorted, each once.
fn find_passes(sides: &[Side], nodes: &[Spot]) -> Vec<u64> {
    let mut passes = Vec::with_capacity(3 * sides.len());
    for (number, side) in (0..).zip(sides) {
        passes.push(number << 32 | side.low as u64);
        passes.push(number << 32 | side.high as u64);
    }

    // On a line that rises or falls by at most 1 for each step to the right, the pixels that it
    // passes in a column lie next to each other. So the flat sides go from left to right, and the
    // steep ones upward, with `x` and `y` changing places.
    let line = |&number: &usize| Line { a: nodes[sides[number].low], b: nodes[sides[number].high] };
    let is_flat = |number: &usize| {
        let Line { a, b } = line(number);
        (b.y - a.y).abs() <= b.x - a.x
    };
    let (flat, steep): (Vec<usize>, Vec<usize>) = (0..sides.len()).partition(is_flat);
    let lines: Vec<Line> = flat.iter().map(line).collect();
    sweep(&lines, nodes, &mut PassFinder { lines: &lines, sides: &flat, nodes, passes: &mut passes });

    let lines: Vec<Line> = steep.iter().map(|number| line(number).flipped()).collect();
    let nodes: Vec<Spot> = nodes.iter().map(|&node| node.flipped()).collect();
    let mut finder = PassFinder { lines: &lines, sides: &steep, nodes: &nodes, passes: &mut passes };
    sweep(&lines, &nodes, &mut finder);

    passes.sort_unstable();
    passes.dedup();
    passes
}

struct PassFinder<'a> {
    lines: &'a [Line],
    /// The number of the side that each line stands for.
    sides: &'a [usize],
    nodes: &'a [Spot],
    passes: &'a mut Vec<u64>,
}

impl Visitor for PassFinder<'_> {
    fn meets(&mut self, _: usize, _: Share) {}

    fn stop(&mut self, order: &Order, stop: usize) {
        // Where it passes the middle of the column, a flat line is at most 1 away from the node.
        let node = self.nodes[stop];
        let highest = Spot { x: node.x, y: node.y + 1 };
        let mut slot = order.around(Spot { x: node.x, y: node.y - 1 }).1;
        while slot != NONE {
            let i = order.line(slot);
            let line = self.lines[i];
            if turn(line.a, line.b, highest) < 0 {
                break;
            }
            if line.passes_pixel(node) {
                self.passes.push((self.sides[i] as u64) << 32 | stop as u64);
            }
            slot = order.above(slot);
        }
    }
}

/// A line to sweep over. `a` lies to the left of `b`.
#[derive(Clone, Copy)]
pub struct Line {
    pub a: Spot,
    pub b: Spot,
}

impl Line {
    /// With `x` and `y` changing places.
    fn flipped(self) -> Line {
        let (a, b) = (self.a.flipped(), self.b.flipped());
        if a < b { Line { a, b } } else { Line { a: b, b: a } }
    }

    /// Whether the line has a point in the pixel of `node`: up to half a step from it, without the
    /// right and the upper side. `node.x` lies between both ends.
    fn passes_pixel(self, node: Spot) -> bool {
        // Everything is doubled, so that the sides of the pixel are whole numbers too.
        let (dx, dy) = (self.b.x - self.a.x, self.b.y - self.a.y);
        // Above zero where the line runs below `y`.
        let clear = |x: i64, y: i64| dx * (y - 2 * self.a.y) - dy * (x - 2 * self.a.x);
        let from = (2 * self.a.x).max(2 * node.x - 1);
        let to = (2 * self.b.x).min(2 * node.x + 1);
        let (bottom, top) = (2 * node.y - 1, 2 * node.y + 1);
        if dy < 0 {
            return clear(from, bottom) <= 0 && clear(to, top) > 0;
        }
        // A rising line that gets to the bottom only at the right side stays outside.
        let too_late = if dy > 0 && to == 2 * node.x + 1 { 0 } else { 1 };
        clear(from, top) > 0 && clear(to, bottom) < too_late
    }
}

/// Part of a way: `part / of`, from 0 to 1. Both fit in 62 bits.
#[derive(Clone, Copy)]
pub struct Share {
    part: i64,
    of: i64,
}

impl Share {
    /// This share of `length`, rounded down, and what is left over, as a part of `of`.
    fn times(self, length: i64) -> (i64, i64) {
        let product = i128::from(length) * i128::from(self.part);
        let of = i128::from(self.of);
        (product.div_euclid(of) as i64, product.rem_euclid(of) as i64)
    }

    /// To the nearest whole number. Halves go up.
    fn rounded(self, length: i64) -> i64 {
        let (whole, rest) = self.times(length);
        if rest >= self.of - rest { whole + 1 } else { whole }
    }

    fn rounded_up(self, length: i64) -> i64 {
        let (whole, rest) = self.times(length);
        if rest > 0 { whole + 1 } else { whole }
    }
}

/// What to do on the way of a sweep.
pub trait Visitor {
    /// Two lines cross in their middles, this far along `line`. Can come twice for the same two.
    fn meets(&mut self, line: usize, along: Share);

    /// The sweep has come to a stop. The lines in `order` all cross its column or end there. Those
    /// that start there are missing.
    fn stop(&mut self, order: &Order, stop: usize);
}

/// Moves an upright line from left to right over `lines`, and keeps the order in which they cross
/// it.
///
/// Whether two lines have changed places is only looked at where a line starts or ends, or at a
/// stop. In between, all lines go on, so the ones that must change places can do so in any order
/// as long as they are neighbours. That is why crossings never have to be compared with each
/// other, which would need numbers of 180 bits.
pub fn sweep(lines: &[Line], stops: &[Spot], visitor: &mut impl Visitor) {
    let starts = by_x(lines.iter().map(|line| line.a.x));
    let ends = by_x(lines.iter().map(|line| line.b.x));
    let stops_by_x = by_x(stops.iter().map(|stop| stop.x));
    let mut order = Order::new(lines);
    let (mut started, mut ended, mut stopped) = (0, 0, 0);
    while ended < ends.len() {
        let mut x = lines[ends[ended]].b.x;
        if let Some(&line) = starts.get(started) {
            x = x.min(lines[line].a.x);
        }
        if let Some(&stop) = stops_by_x.get(stopped) {
            x = x.min(stops[stop].x);
        }

        order.swap_until(x, visitor);
        while stopped < stops.len() && stops[stops_by_x[stopped]].x == x {
            visitor.stop(&order, stops_by_x[stopped]);
            stopped += 1;
        }
        while ended < ends.len() && lines[ends[ended]].b.x == x {
            order.remove(ends[ended], visitor);
            ended += 1;
        }
        // Two lines that cross just here may have had an end between them.
        order.swap_until(x, visitor);
        while started < starts.len() && lines[starts[started]].a.x == x {
            order.insert(starts[started], visitor);
            started += 1;
        }
    }
}

/// The numbers of the places, from left to right.
fn by_x(places: impl Iterator<Item = i64>) -> Vec<usize> {
    let mut order: Vec<u64> = (0..).zip(places).map(|(i, x)| ((x + SHIFT) as u64) << 32 | i).collect();
    order.sort_unstable();
    order.into_iter().map(|key| (key & 0xffff_ffff) as usize).collect()
}

/// The lines that cross the sweep, from bottom to top, in a search tree.
pub struct Order<'a> {
    lines: &'a [Line],
    root: usize,
    slots: Vec<Slot>,
    /// Where each line is.
    slot_of: Vec<usize>,
    /// The next crossings, by the first whole `x` at or after them: that in the high half of the
    /// number, the lower line in the low half.
    meetings: BinaryHeap<Reverse<u64>>,
    /// For each line, its latest entry in `meetings`, and the line above that it meets there.
    /// Older entries no longer count.
    meeting: Vec<(u64, usize)>,
}

/// A place in the tree. When two lines cross, they change slots and the tree stays as it is.
#[derive(Clone, Copy)]
struct Slot {
    line: usize,
    up: usize,
    left: usize,
    right: usize,
    below: usize,
    above: usize,
}

impl<'a> Order<'a> {
    fn new(lines: &'a [Line]) -> Order<'a> {
        let empty = Slot { line: NONE, up: NONE, left: NONE, right: NONE, below: NONE, above: NONE };
        Order {
            lines,
            root: NONE,
            slots: vec![empty; lines.len()],
            slot_of: vec![NONE; lines.len()],
            meetings: BinaryHeap::new(),
            meeting: vec![(0, NONE); lines.len()],
        }
    }

    pub fn line(&self, slot: usize) -> usize {
        self.slots[slot].line
    }

    /// The next slot upward, or `NONE`.
    pub fn above(&self, slot: usize) -> usize {
        self.slots[slot].above
    }

    /// The last slot whose line is below `p`, and the first one whose line isn't. `NONE` when
    /// there is none. `p` lies in the column of the sweep.
    pub fn around(&self, p: Spot) -> (usize, usize) {
        let (mut below, mut above) = (NONE, NONE);
        let mut slot = self.root;
        while slot != NONE {
            let line = self.lines[self.slots[slot].line];
            if turn(line.a, line.b, p) > 0 {
                below = slot;
                slot = self.slots[slot].right;
            } else {
                above = slot;
                slot = self.slots[slot].left;
            }
        }
        (below, above)
    }

    /// Whether `line`, which starts here, belongs above `other`. Where both go through the same
    /// place, the way they go on decides.
    fn starts_above(&self, line: usize, other: usize) -> bool {
        let (new, old) = (self.lines[line], self.lines[other]);
        let side = turn(old.a, old.b, new.a);
        let side = if side == 0 { turn(old.a, old.b, new.b) } else { side };
        side > 0 || side == 0 && line > other
    }

    fn insert(&mut self, line: usize, visitor: &mut impl Visitor) {
        let (mut up, mut below, mut above) = (NONE, NONE, NONE);
        let mut slot = self.root;
        while slot != NONE {
            up = slot;
            if self.starts_above(line, self.slots[slot].line) {
                below = slot;
                slot = self.slots[slot].right;
            } else {
                above = slot;
                slot = self.slots[slot].left;
            }
        }

        // Each line starts once, so the slot with its number is free.
        let new = line;
        self.slots[new] = Slot { line, up, left: NONE, right: NONE, below, above };
        self.slot_of[line] = new;
        if up == NONE {
            self.root = new;
        } else if up == below {
            self.slots[up].right = new;
        } else {
            self.slots[up].left = new;
        }
        while self.slots[new].up != NONE && weight(new) > weight(self.slots[new].up) {
            self.lift(new);
        }
        self.link(below, new, visitor);
        self.link(new, above, visitor);
    }

    fn remove(&mut self, line: usize, visitor: &mut impl Visitor) {
        let slot = self.slot_of[line];
        while self.slots[slot].left != NONE && self.slots[slot].right != NONE {
            let Slot { left, right, .. } = self.slots[slot];
            self.lift(if weight(left) > weight(right) { left } else { right });
        }
        let Slot { up, left, right, below, above, .. } = self.slots[slot];
        let child = if left == NONE { right } else { left };
        self.replace_child(up, slot, child);
        self.link(below, above, visitor);
    }

    /// Turns the tree so that `slot` takes the place of the one over it.
    fn lift(&mut self, slot: usize) {
        let parent = self.slots[slot].up;
        let grandparent = self.slots[parent].up;
        let moved = if self.slots[parent].left == slot {
            let moved = self.slots[slot].right;
            self.slots[parent].left = moved;
            self.slots[slot].right = parent;
            moved
        } else {
            let moved = self.slots[slot].left;
            self.slots[parent].right = moved;
            self.slots[slot].left = parent;
            moved
        };
        if moved != NONE {
            self.slots[moved].up = parent;
        }
        self.replace_child(grandparent, parent, slot);
        self.slots[parent].up = slot;
    }

    /// Puts `new`, which may be `NONE`, where `old` hangs under `parent`.
    fn replace_child(&mut self, parent: usize, old: usize, new: usize) {
        if parent == NONE {
            self.root = new;
        } else if self.slots[parent].left == old {
            self.slots[parent].left = new;
        } else {
            self.slots[parent].right = new;
        }
        if new != NONE {
            self.slots[new].up = parent;
        }
    }

    /// Makes two slots neighbours. Either can be `NONE`.
    fn link(&mut self, below: usize, above: usize, visitor: &mut impl Visitor) {
        if below != NONE {
            self.slots[below].above = above;
        }
        if above != NONE {
            self.slots[above].below = below;
        }
        self.plan_meeting(below, above, visitor);
    }

    /// Looks whether the lines in two neighbouring slots cross further on.
    fn plan_meeting(&mut self, below: usize, above: usize, visitor: &mut impl Visitor) {
        if below == NONE || above == NONE {
            return;
        }
        let (low, high) = (self.slots[below].line, self.slots[above].line);
        let (a, b) = (self.lines[low], self.lines[high]);
        // They do if each one ends on the other side of the other. An end on the other line makes
        // no crossing, because it's a corner.
        if turn(a.a, a.b, b.b) >= 0 || turn(b.a, b.b, a.b) <= 0 {
            return;
        }
        let zero = Spot { x: 0, y: 0 };
        let way = |line: Line| Spot { x: line.b.x - line.a.x, y: line.b.y - line.a.y };
        let between = Spot { x: b.a.x - a.a.x, y: b.a.y - a.a.y };
        let along = Share { part: turn(zero, way(b), between), of: turn(zero, way(b), way(a)) };
        visitor.meets(low, along);
        let x = a.a.x + along.rounded_up(a.b.x - a.a.x);
        let entry = ((x + SHIFT) as u64) << 32 | low as u64;
        self.meeting[low] = (entry, high);
        self.meetings.push(Reverse(entry));
    }

    /// Lets all neighbours that cross at or before `x` change places.
    fn swap_until(&mut self, x: i64, visitor: &mut impl Visitor) {
        let last = ((x + SHIFT) as u64) << 32 | 0xffff_ffff;
        while let Some(&Reverse(entry)) = self.meetings.peek()
            && entry <= last
        {
            self.meetings.pop();
            let low = (entry & 0xffff_ffff) as usize;
            let below = self.slot_of[low];
            let above = self.slots[below].above;
            if above == NONE || self.meeting[low] != (entry, self.slots[above].line) {
                continue;
            }
            let high = self.slots[above].line;
            self.meeting[low].1 = NONE;
            self.slots[below].line = high;
            self.slots[above].line = low;
            self.slot_of[high] = below;
            self.slot_of[low] = above;
            self.plan_meeting(self.slots[below].below, below, visitor);
            self.plan_meeting(above, self.slots[above].above, visitor);
        }
    }
}

/// A number that looks random. The heaviest slot of each part of the tree is on top, which keeps
/// the tree flat whatever comes in.
fn weight(slot: usize) -> u64 {
    // SplitMix64. Only the speed depends on it.
    let mut z = (slot as u64).wrapping_add(1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}
