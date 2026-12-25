# Questions

Answer from the code alone. Use a number, one of the error variant names (such as `InvalidCost`), or `yes` or `no`.

1. How many fields does `NodeState` have?
2. A link passed to `Network.build` / `Network::build` has `cost = -1.0` and `from >= node_count`. Which error variant name is returned?
3. For a two-way self-loop (`from == to`, `one_way == false`), how many `HalfEdge` entries are stored in `edges`?
4. What is the length of `offsets` in a `Network` built with `node_count = 10`?
5. When `closed` is empty, how many `u64` words does `build_closed_bitset` allocate?
6. When `closed` is non-empty and `link_count` is `65`, how many `u64` words does `build_closed_bitset` allocate?
7. In `run_dijkstra`, when a neighbor `v` is reached with the exact same `(cost, hops, start)` as its current best state and a better `(parent_node, parent_link)`, does `run_dijkstra` push a new entry onto `heap`?
8. If `shortest_path` is called with empty `starts` and a `closed` slice containing an out-of-range link index, does it return an error?
9. Two equal-cost paths to the same node have the same `start`, `cost`, and `hops`. One comes from `parent_node = 3` via `link = 0`; the other comes from `parent_node = 2` via `link = 9`. Which `parent_node` wins?
10. Does `shortest_path` return an error if `starts` contains the same valid node index twice?
