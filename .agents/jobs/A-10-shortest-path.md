---
id: A-10
title: capillary finds shortest paths in a network, scored against Rust and Kanizu
status: claimed
waits_on: A-8
agent: Antigravity, 2026-12-25T15:32:24Z
---

# A-10: Shortest paths

Good for Antigravity. It doesn't need A-9.

## Why

Checked at `b2d75f7`: `capillary`, the routing package, has no code yet. Shortest paths serve street networks, walking routes inside buildings, pipes and cables, evacuation distances and "how far is the nearest exit" checks.

As a comparison it brings what the first two don't: a large structure that stays in memory, many steps that jump around in it, and a cost the caller decides. Kanizu's is in [`network/route.rs`](https://github.com/kanizu-org/kanizu/blob/a847127/crates/kanizu-core/src/network/route.rs) (`Graph::shortest_from` and `shortest`).

## Do

1. **Spec first:** `compare/route/SPEC.md`, following [`compare/README.md`](../../compare/README.md).
2. **`packages/capillary`:** a graph of numbered nodes and links, one-way or two-way, each with a cost of zero or more. From one or more starts, find the cheapest path to one target, to the nearest of several, and the cost to every node. Links can be closed for one search without building the graph again.
3. **Plain Rust** of the same spec in `compare/route/rust`, standard library only.
4. **Score all of it** as `compare/README.md` says, and write `compare/route/README.md`.

Things to get right:

- A cost is a plain number. Metres, seconds and wheelchair rules are the caller's, and nothing here knows about stairs or lifts.
- When two paths cost the same, always give the same one, and say in the spec which.
- Negative and NaN costs are errors, and so are links to nodes that don't exist.
- Kanizu's version works on its own network type, with floor changes and access rules. Read what it would take to run it unchanged. If it needs most of Kanizu, say so and leave its column out. Don't copy or rewrite it.

## Leave alone

- Turn costs, timetables, live positions, and free movement across open floors.
- Building a network from floor plans.

## Done when

- Costs agree with an independent library, such as SciPy's `dijkstra`, on 1,000 made-up networks, including ones in separate pieces.
- A grid of 1,000,000 nodes can be searched, and its time and memory are in the scores.
- The scores, with three agent tries per language, are in `compare/route/README.md`.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
./compare/route/run.sh
```

## Ask Daniel first if

- The path should follow a network format from a standard, such as IndoorGML, from the start.
- Your app can't start fresh agents for the `write` and `change` tries. Then finish the rest and say so.
