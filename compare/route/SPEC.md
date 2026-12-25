# Shortest paths in a weighted network (`capillary`)

This specification defines a general-purpose shortest-path network library for GIS and BIM workloads (street networks, building walkways, pipe/cable runs, evacuation distances, and nearest-exit queries). Both the Blood implementation (`packages/capillary/route.blood`) and the plain-Rust reference (`compare/route/rust/src/lib.rs`) implement this exact specification using only their standard libraries.

## Units and generality

A link's `cost` is a plain non-negative finite `f64` number. Whatever it represents (metres, seconds, wheelchair penalty, hydraulic loss) is the caller's concern. Nothing in this library knows about floors, stairs, lifts, CRS, or units.

## Data model

Nodes are numbered `0..node_count` as `u32`. Links are numbered `0..links.len()` as `u32`, matching their index in the slice passed to `Network::build` / `Network.build`.

- **`Link`**
  - `from: u32` — start node index (`< node_count`).
  - `to: u32` — end node index (`< node_count`).
  - `cost: f64` — non-negative finite traversal cost (`cost.is_finite() && cost >= 0.0`; `-0.0` is accepted and normalized to `+0.0`).
  - `one_way: bool` — when `true`, the link may only be traversed `from -> to`. When `false`, it may be traversed in both directions (`from -> to` and `to -> from`) with the same `cost` and the same link index.
- **`RouteError`**
  - `InvalidCost { link: u32 }` — link `link` has a negative, `NaN`, or infinite cost.
  - `NodeOutOfRange { node: u32 }` — a node index (`from`, `to`, `start`, or `target`) is `>= node_count`.
  - `LinkOutOfRange { link: u32 }` — a closed link index is `>= link_count`.
  - `TooLarge` — `node_count == u32::MAX`, `links.len() >= u32::MAX`, or the total number of directed half-edges exceeds `u32::MAX`.
- **`Path`**
  - `start: u32` — the chosen start node.
  - `target: u32` — the reached target node.
  - `cost: f64` — total path cost (`+0.0` when `start == target`).
  - `nodes: Vec<u32>` — ordered node sequence from `start` to `target` (`nodes[0] == start`, `nodes[last] == target`).
  - `links: Vec<u32>` — ordered link indices along the path (`nodes.len() == links.len() + 1`; empty when `start == target`).
- **`Network`** — immutable graph built once and queried repeatedly.
- **`ShortestTree`** — all-nodes shortest-path tree produced by `shortest_from`.

## Public operations

- `Network.build(node_count: u32, links: [Link]) -> Network fails { RouteError }` (Rust: `Network::build(node_count: u32, links: &[Link]) -> Result<Network, RouteError>`)
  - Validates `node_count` and `links.len()` against `TooLarge`, then validates every link `i` in `0..links.len()` in order:
    1. If `!link.cost.is_finite() || link.cost < 0.0`, fail with `InvalidCost { link: i }`.
    2. If `link.from >= node_count`, fail with `NodeOutOfRange { node: link.from }`.
    3. If `link.to >= node_count`, fail with `NodeOutOfRange { node: link.to }`.
  - Parallel links between the same pair of nodes and self-loops (`from == to`) are valid.
  - `node_count == 0` with `links` empty is valid (an empty network).
- `Network.node_count(net) -> u32` and `Network.link_count(net) -> u32`.
- `Network.shortest_path(net, starts: [u32], target: u32, closed: [u32]) -> Option<Path> fails { RouteError }`
  - Finds the canonical cheapest path from any node in `starts` to `target`, ignoring every link index in `closed` without rebuilding `net`. Returns `None` if `starts` is empty or `target` is unreachable.
- `Network.nearest_target(net, starts: [u32], targets: [u32], closed: [u32]) -> Option<Path> fails { RouteError }`
  - Finds the canonical cheapest path from any node in `starts` to the nearest reachable node in `targets`, ignoring links in `closed`. Returns `None` if `starts` or `targets` is empty or no target is reachable.
- `Network.shortest_from(net, starts: [u32], closed: [u32]) -> ShortestTree fails { RouteError }`
  - Computes the canonical shortest-path tree from `starts` to every reachable node, ignoring links in `closed`.
- `ShortestTree.node_count(tree) -> u32`
- `ShortestTree.cost_to(tree, target: u32) -> Option<f64> fails { RouteError }`
- `ShortestTree.path_to(tree, target: u32) -> Option<Path> fails { RouteError }`
- `ShortestTree.nearest_of(tree, targets: [u32]) -> Option<Path> fails { RouteError }`

### Query validation order

All query arguments are validated before returning `None` or searching, even when `starts` or `targets` is empty or `target` is also in `starts`:

1. Every `s` in `starts` (in slice order): `s >= node_count` -> `NodeOutOfRange { node: s }`.
2. `target` or every `t` in `targets` (in slice order): `t >= node_count` -> `NodeOutOfRange { node: t }`.
3. Every `c` in `closed` (in slice order): `c >= link_count` -> `LinkOutOfRange { link: c }`.

Duplicate IDs in `starts`, `targets`, or `closed` are permitted and idempotent. Closing a two-way link blocks both directions for that query only.

## Deterministic tie-breaking

When multiple paths have the exact same cost, the library must always return the same path, independent of link ordering or hash/heap internals.

Every candidate arrival at node `v` is ranked lexicographically by the 5-tuple (smaller wins at each position):

1. `cost: f64` — total accumulated path cost (non-negative finite `f64`).
2. `hops: u32` — number of links traversed from the start (`0` for a start node). Because every link adds `+1` hop even when its cost is `0.0`, zero-cost cycles never loop and shorter-hop zero-cost paths win.
3. `start: u32` — originating start node index.
4. `parent_node: u32` — immediate predecessor node index (for `v != start`).
5. `parent_link: u32` — link index used from `parent_node` to `v` (breaks ties among parallel links of equal cost).

Start nodes themselves are seeded at `(cost = 0.0, hops = 0, start = s)`. Because every traversal strictly increases `(cost, hops)`, Dijkstra's algorithm with a min-heap ordered by `(cost, hops, start, node)` settles every predecessor strictly before its successors, guaranteeing that the final predecessor `(parent_node, parent_link)` at every node is uniquely determined.

For `nearest_target` and `ShortestTree.nearest_of`, among all reachable targets `t` in `targets`, the winning target is the one minimizing `(cost(t), hops(t), start(t), t)` lexicographically.

## Method and scale

Store the adjacency lists in compressed sparse row (CSR) arrays (`offsets: Vec<u32>` of length `node_count + 1` and a flat `edges` array of `(to, link, cost)`), and run Dijkstra with a binary min-heap (`O((V + E) log V)`). When `closed` is non-empty, mark closed links in a temporary bitset (`Vec<u64>`) without mutating or rebuilding `Network`; when `closed` is empty, skip the bitset allocation altogether.

A 1,000,000-node grid (~2,000,000 two-way links, ~4,000,000 directed half-edges) must fit comfortably in memory and complete single-target and full-tree searches without overflow or recursion limits.
