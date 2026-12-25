//! Plain-Rust implementation of `compare/route/SPEC.md`, standard library only.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

const UNREACHED: u32 = u32::MAX;

/// One link in a weighted network, joining node `from` to node `to`.
#[derive(Copy, Clone, Debug)]
pub struct Link {
    pub from: u32,
    pub to: u32,
    pub cost: f64,
    pub one_way: bool,
}

/// Errors returned when building a `Network` or running a shortest-path query.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum RouteError {
    InvalidCost { link: u32 },
    NodeOutOfRange { node: u32 },
    LinkOutOfRange { link: u32 },
    TooLarge,
}

/// A canonical shortest path from `start` to `target`.
#[derive(Clone, Debug, PartialEq)]
pub struct Path {
    pub start: u32,
    pub target: u32,
    pub cost: f64,
    pub nodes: Vec<u32>,
    pub links: Vec<u32>,
}

#[derive(Copy, Clone)]
struct HalfEdge {
    to: u32,
    link: u32,
    cost: f64,
}

#[derive(Copy, Clone, PartialEq)]
struct HeapEntry {
    cost: f64,
    hops: u32,
    start: u32,
    node: u32,
}

impl Eq for HeapEntry {}

impl Ord for HeapEntry {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .total_cmp(&self.cost)
            .then_with(|| other.hops.cmp(&self.hops))
            .then_with(|| other.start.cmp(&self.start))
            .then_with(|| other.node.cmp(&self.node))
    }
}

impl PartialOrd for HeapEntry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Copy, Clone)]
struct NodeState {
    dist: f64,
    hops: u32,
    start: u32,
    parent_node: u32,
    parent_link: u32,
}

impl NodeState {
    const UNREACHED_STATE: Self = Self {
        dist: f64::INFINITY,
        hops: UNREACHED,
        start: UNREACHED,
        parent_node: UNREACHED,
        parent_link: UNREACHED,
    };
}

/// An immutable weighted directed/undirected network stored in compressed sparse row (CSR) form.
pub struct Network {
    nodes: u32,
    links: u32,
    offsets: Vec<u32>,
    edges: Vec<HalfEdge>,
}

/// All-nodes shortest-path tree produced by `Network::shortest_from`.
pub struct ShortestTree {
    nodes: u32,
    states: Vec<NodeState>,
}

fn validate_nodes(ids: &[u32], node_count: u32) -> Result<(), RouteError> {
    for &id in ids {
        if id >= node_count {
            return Err(RouteError::NodeOutOfRange { node: id });
        }
    }
    Ok(())
}

fn build_closed_bitset(closed: &[u32], link_count: u32) -> Result<Vec<u64>, RouteError> {
    for &c in closed {
        if c >= link_count {
            return Err(RouteError::LinkOutOfRange { link: c });
        }
    }
    if closed.is_empty() {
        return Ok(Vec::new());
    }
    let words = (link_count as usize).div_ceil(64);
    let mut bits = vec![0u64; words];
    for &c in closed {
        let idx = (c as usize) >> 6;
        let mask = 1u64 << (c & 63);
        bits[idx] |= mask;
    }
    Ok(bits)
}

#[inline]
fn is_closed(bits: &[u64], link: u32) -> bool {
    let idx = (link as usize) >> 6;
    let mask = 1u64 << (link & 63);
    (bits[idx] & mask) != 0
}

fn reconstruct_path(target: u32, states: &[NodeState]) -> Option<Path> {
    let st = states[target as usize];
    if st.hops == UNREACHED {
        return None;
    }
    let hop_count = st.hops as usize;
    let mut nodes = Vec::with_capacity(hop_count + 1);
    let mut links = Vec::with_capacity(hop_count);
    let mut cur = target;
    nodes.push(cur);
    for _ in 0..hop_count {
        let s = states[cur as usize];
        links.push(s.parent_link);
        cur = s.parent_node;
        nodes.push(cur);
    }
    nodes.reverse();
    links.reverse();
    Some(Path {
        start: st.start,
        target,
        cost: st.dist,
        nodes,
        links,
    })
}

impl Network {
    pub fn build(node_count: u32, links: &[Link]) -> Result<Self, RouteError> {
        if node_count == UNREACHED || links.len() >= u32::MAX as usize {
            return Err(RouteError::TooLarge);
        }
        let n = node_count as usize;
        let mut counts = vec![0u32; n];
        let mut total_half: u64 = 0;

        for (i, l) in links.iter().enumerate() {
            if !l.cost.is_finite() || l.cost < 0.0 {
                return Err(RouteError::InvalidCost { link: i as u32 });
            }
            if l.from >= node_count {
                return Err(RouteError::NodeOutOfRange { node: l.from });
            }
            if l.to >= node_count {
                return Err(RouteError::NodeOutOfRange { node: l.to });
            }
            counts[l.from as usize] += 1;
            total_half += 1;
            if !l.one_way && l.from != l.to {
                counts[l.to as usize] += 1;
                total_half += 1;
            }
            if total_half > u32::MAX as u64 {
                return Err(RouteError::TooLarge);
            }
        }

        let mut offsets = vec![0u32; n + 1];
        let mut acc: u64 = 0;
        for i in 0..n {
            offsets[i] = acc as u32;
            acc += counts[i] as u64;
        }
        offsets[n] = acc as u32;

        let mut edges = vec![
            HalfEdge {
                to: 0,
                link: 0,
                cost: 0.0,
            };
            total_half as usize
        ];
        let mut cursor = offsets[..n].to_vec();

        for (i, l) in links.iter().enumerate() {
            let c = if l.cost == 0.0 { 0.0 } else { l.cost };
            let lid = i as u32;
            let fi = l.from as usize;
            let pos_f = cursor[fi] as usize;
            edges[pos_f] = HalfEdge {
                to: l.to,
                link: lid,
                cost: c,
            };
            cursor[fi] += 1;
            if !l.one_way && l.from != l.to {
                let ti = l.to as usize;
                let pos_t = cursor[ti] as usize;
                edges[pos_t] = HalfEdge {
                    to: l.from,
                    link: lid,
                    cost: c,
                };
                cursor[ti] += 1;
            }
        }

        Ok(Self {
            nodes: node_count,
            links: links.len() as u32,
            offsets,
            edges,
        })
    }

    pub fn node_count(&self) -> u32 {
        self.nodes
    }

    pub fn link_count(&self) -> u32 {
        self.links
    }

    fn run_dijkstra(
        &self,
        starts: &[u32],
        closed_bits: &[u64],
        single_target: u32,
        target_bits: &[u64],
    ) -> (ShortestTree, u32) {
        let n = self.nodes as usize;
        let mut states = vec![NodeState::UNREACHED_STATE; n];
        let mut heap = BinaryHeap::with_capacity(starts.len());

        for &s in starts {
            let si = s as usize;
            if states[si].hops == UNREACHED {
                states[si] = NodeState {
                    dist: 0.0,
                    hops: 0,
                    start: s,
                    parent_node: UNREACHED,
                    parent_link: UNREACHED,
                };
                heap.push(HeapEntry {
                    cost: 0.0,
                    hops: 0,
                    start: s,
                    node: s,
                });
            }
        }

        let has_closed = !closed_bits.is_empty();
        let has_target_set = !target_bits.is_empty();
        let mut found = UNREACHED;

        while let Some(top) = heap.pop() {
            let u = top.node;
            let ui = u as usize;
            let us = states[ui];
            if top.cost != us.dist || top.hops != us.hops || top.start != us.start {
                continue;
            }
            if single_target != UNREACHED && u == single_target {
                found = u;
                break;
            }
            if has_target_set && (target_bits[ui >> 6] & (1u64 << (ui & 63))) != 0 {
                found = u;
                break;
            }
            let edge_start = self.offsets[ui] as usize;
            let edge_end = self.offsets[ui + 1] as usize;
            let next_hops = top.hops + 1;
            for &e in &self.edges[edge_start..edge_end] {
                if has_closed && is_closed(closed_bits, e.link) {
                    continue;
                }
                let reach = top.cost + e.cost;
                let vi = e.to as usize;
                let cur = states[vi];
                if cur.hops == UNREACHED {
                    states[vi] = NodeState {
                        dist: reach,
                        hops: next_hops,
                        start: top.start,
                        parent_node: u,
                        parent_link: e.link,
                    };
                    heap.push(HeapEntry {
                        cost: reach,
                        hops: next_hops,
                        start: top.start,
                        node: e.to,
                    });
                } else {
                    let key_better = if reach < cur.dist {
                        true
                    } else if reach > cur.dist {
                        false
                    } else if next_hops < cur.hops {
                        true
                    } else if next_hops > cur.hops {
                        false
                    } else {
                        top.start < cur.start
                    };
                    if key_better {
                        states[vi] = NodeState {
                            dist: reach,
                            hops: next_hops,
                            start: top.start,
                            parent_node: u,
                            parent_link: e.link,
                        };
                        heap.push(HeapEntry {
                            cost: reach,
                            hops: next_hops,
                            start: top.start,
                            node: e.to,
                        });
                    } else if reach == cur.dist
                        && next_hops == cur.hops
                        && top.start == cur.start
                        && (u < cur.parent_node
                            || (u == cur.parent_node && e.link < cur.parent_link))
                    {
                        states[vi] = NodeState {
                            dist: cur.dist,
                            hops: cur.hops,
                            start: cur.start,
                            parent_node: u,
                            parent_link: e.link,
                        };
                    }
                }
            }
        }

        (
            ShortestTree {
                nodes: self.nodes,
                states,
            },
            found,
        )
    }

    pub fn shortest_path(
        &self,
        starts: &[u32],
        target: u32,
        closed: &[u32],
    ) -> Result<Option<Path>, RouteError> {
        validate_nodes(starts, self.nodes)?;
        if target >= self.nodes {
            return Err(RouteError::NodeOutOfRange { node: target });
        }
        let closed_bits = build_closed_bitset(closed, self.links)?;
        if starts.is_empty() {
            return Ok(None);
        }
        let (tree, found) = self.run_dijkstra(starts, &closed_bits, target, &[]);
        if found == UNREACHED {
            return Ok(None);
        }
        Ok(reconstruct_path(found, &tree.states))
    }

    pub fn nearest_target(
        &self,
        starts: &[u32],
        targets: &[u32],
        closed: &[u32],
    ) -> Result<Option<Path>, RouteError> {
        validate_nodes(starts, self.nodes)?;
        validate_nodes(targets, self.nodes)?;
        let closed_bits = build_closed_bitset(closed, self.links)?;
        if starts.is_empty() || targets.is_empty() {
            return Ok(None);
        }
        let words = (self.nodes as usize).div_ceil(64);
        let mut target_bits = vec![0u64; words];
        for &t in targets {
            target_bits[(t as usize) >> 6] |= 1u64 << (t & 63);
        }
        let (tree, found) = self.run_dijkstra(starts, &closed_bits, UNREACHED, &target_bits);
        if found == UNREACHED {
            return Ok(None);
        }
        Ok(reconstruct_path(found, &tree.states))
    }

    pub fn shortest_from(
        &self,
        starts: &[u32],
        closed: &[u32],
    ) -> Result<ShortestTree, RouteError> {
        validate_nodes(starts, self.nodes)?;
        let closed_bits = build_closed_bitset(closed, self.links)?;
        let (tree, _) = self.run_dijkstra(starts, &closed_bits, UNREACHED, &[]);
        Ok(tree)
    }
}

impl ShortestTree {
    pub fn node_count(&self) -> u32 {
        self.nodes
    }

    pub fn cost_to(&self, target: u32) -> Result<Option<f64>, RouteError> {
        if target >= self.nodes {
            return Err(RouteError::NodeOutOfRange { node: target });
        }
        let st = self.states[target as usize];
        if st.hops == UNREACHED {
            Ok(None)
        } else {
            Ok(Some(st.dist))
        }
    }

    pub fn path_to(&self, target: u32) -> Result<Option<Path>, RouteError> {
        if target >= self.nodes {
            return Err(RouteError::NodeOutOfRange { node: target });
        }
        Ok(reconstruct_path(target, &self.states))
    }

    pub fn nearest_of(&self, targets: &[u32]) -> Result<Option<Path>, RouteError> {
        validate_nodes(targets, self.nodes)?;
        let mut best = UNREACHED;
        for &t in targets {
            let st = self.states[t as usize];
            if st.hops == UNREACHED {
                continue;
            }
            if best == UNREACHED {
                best = t;
            } else {
                let bs = self.states[best as usize];
                let better = if st.dist != bs.dist {
                    st.dist < bs.dist
                } else if st.hops != bs.hops {
                    st.hops < bs.hops
                } else if st.start != bs.start {
                    st.start < bs.start
                } else {
                    t < best
                };
                if better {
                    best = t;
                }
            }
        }
        if best == UNREACHED {
            return Ok(None);
        }
        Ok(reconstruct_path(best, &self.states))
    }
}
