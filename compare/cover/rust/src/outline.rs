//! Step 5: the outlines of everything that each area got.

use crate::faces::Faces;
use crate::nodes::{NONE, Net};

/// The rings of all areas, as nodes, in the form of the input.
#[derive(Default)]
pub struct Outlines {
    pub nodes: Vec<usize>,
    pub ring_ends: Vec<usize>,
    pub area_ends: Vec<usize>,
}

/// Takes faces that are inside of one area at most, and never on both sides of a border.
pub fn trace_outlines(net: &Net, faces: &Faces, areas: usize) -> Outlines {
    let mut rings = Vec::with_capacity(areas);
    let mut path: Vec<usize> = Vec::new();
    // For each node, its place on the path, or `NONE`.
    let mut place = vec![NONE; net.nodes.len()];
    for (number, face) in faces.loops.iter().map(|l| l.face).enumerate() {
        let Some(&area) = faces.inside.get(face).first() else { continue };
        for arrow in faces.arrows(number) {
            let node = net.tail(arrow);
            if place[node] != NONE {
                // Back at a node of the path: what lies between is a ring of its own.
                rings.push((area, cut_ring(&mut path, place[node], &mut place)));
            }
            place[node] = path.len();
            path.push(node);
        }
        rings.push((area, cut_ring(&mut path, 0, &mut place)));
    }

    rings.sort_unstable();
    let mut outlines = Outlines::default();
    for (area, ring) in rings {
        outlines.area_ends.resize(area, outlines.ring_ends.len());
        outlines.nodes.extend(ring);
        outlines.ring_ends.push(outlines.nodes.len());
    }
    outlines.area_ends.resize(areas, outlines.ring_ends.len());
    outlines
}

/// Takes the path from `start` on as a ring, which then starts at its lowest node.
fn cut_ring(path: &mut Vec<usize>, start: usize, place: &mut [usize]) -> Vec<usize> {
    let mut ring = path.split_off(start);
    for &node in &ring {
        place[node] = NONE;
    }
    let lowest = (0..ring.len()).min_by_key(|&i| ring[i]).unwrap_or(0);
    ring.rotate_left(lowest);
    ring
}
