---
id: A-8
title: marrow finds label points, with a repeatable way to score Blood against Rust and Kanizu
status: claimed
waits_on:
agent: Claude Code, 2026-12-25T13:55:00Z
---

# A-8: Label points, and a way to score parts

## Why

Checked at `b7f1f5f`: Atrium has one comparison, [`compare/plane`](../../compare/plane/README.md). It measures accuracy, speed and size well, but its only word on how the work went for an agent is one author's impression. There is nothing yet from `marrow`, the geometry kernel.

A label point is the spot inside a polygon that is farthest from any edge. Map labels, room tags on a floor plan, map pins and "is this room wide enough" checks all need it, in every country and unit. Kanizu has one in [`polylabel.rs`](https://github.com/kanizu-org/kanizu/blob/a847127/crates/kanizu-core/src/editing/polylabel.rs), so there is something real to measure against.

## Do

1. `compare/README.md`: how every part is scored against Rust and Kanizu, on speed and on how easily agents code, build, test and understand it.
2. `packages/marrow`: label points for polygons with holes, in any plane unit.
3. `compare/label`: the same spec in plain Rust, Kanizu's own code beside both, and the scores.
4. Job files for the next parts.

## Leave alone

- `packages/transfuse` and `compare/plane`.
- Kanizu's code. The comparison compiles it from a checkout and never copies it in.

## Done when

- One command repeats the speed comparison, and another repeats the counted ease-of-use scores.
- Both versions pass the same acceptance cases, checked against GEOS.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
./compare/label/run.sh
```

## Ask Daniel first if

- Kanizu itself would have to change.
