//! Minimal `super` types so Kanizu's `crates/kanizu-core/src/network/route.rs` compiles unchanged.

#![allow(dead_code)]

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NodeId(pub u64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EdgeId(pub u64);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Ordinal(pub i32);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Connector {
    #[default]
    Elevator,
    Escalator,
    Stairs,
    Ramp,
    MovingWalkway,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InFloorSteps {
    pub kind: Connector,
}

#[derive(Debug, Clone)]
pub struct Node {
    pub at: [f64; 2],
    pub floor: Ordinal,
}

#[derive(Debug, Clone)]
pub struct Edge {
    pub from: NodeId,
    pub to: NodeId,
    pub via: Vec<[f64; 3]>,
    pub one_way: bool,
    pub accessible: bool,
    pub width_limited: bool,
    pub connector: Option<Connector>,
    pub in_floor_steps: Option<InFloorSteps>,
    pub cost: f64,
}

#[derive(Debug, Clone, Default)]
pub struct Network {
    pub nodes: BTreeMap<NodeId, Node>,
    pub edges: BTreeMap<EdgeId, Edge>,
}

pub mod route {
    include!(concat!(env!("OUT_DIR"), "/route.rs"));
}
