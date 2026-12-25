//! Shortest paths in a weighted network. See SPEC.md.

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

/// An immutable weighted network. You may add private fields as needed.
pub struct Network {
    nodes: u32,
    links: u32,
}

/// All-nodes shortest-path tree produced by `Network::shortest_from`. You may add private fields as needed.
pub struct ShortestTree {
    nodes: u32,
}

impl Network {
    pub fn build(_node_count: u32, _links: &[Link]) -> Result<Self, RouteError> {
        Err(RouteError::TooLarge)
    }

    pub fn node_count(&self) -> u32 {
        self.nodes
    }

    pub fn link_count(&self) -> u32 {
        self.links
    }

    pub fn shortest_path(
        &self,
        _starts: &[u32],
        _target: u32,
        _closed: &[u32],
    ) -> Result<Option<Path>, RouteError> {
        Ok(None)
    }

    pub fn nearest_target(
        &self,
        _starts: &[u32],
        _targets: &[u32],
        _closed: &[u32],
    ) -> Result<Option<Path>, RouteError> {
        Ok(None)
    }

    pub fn shortest_from(
        &self,
        _starts: &[u32],
        _closed: &[u32],
    ) -> Result<ShortestTree, RouteError> {
        Ok(ShortestTree { nodes: self.nodes })
    }
}

impl ShortestTree {
    pub fn node_count(&self) -> u32 {
        self.nodes
    }

    pub fn cost_to(&self, _target: u32) -> Result<Option<f64>, RouteError> {
        Ok(None)
    }

    pub fn path_to(&self, _target: u32) -> Result<Option<Path>, RouteError> {
        Ok(None)
    }

    pub fn nearest_of(&self, _targets: &[u32]) -> Result<Option<Path>, RouteError> {
        Ok(None)
    }
}
