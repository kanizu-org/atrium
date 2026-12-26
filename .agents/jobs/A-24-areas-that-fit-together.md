---
id: A-24
title: marrow makes areas fit together, scored against Rust and beside GEOS
status: done
waits_on: A-13
agent: Claude Code, 2026-12-26T06:10:00Z
---

# A-24: Areas that fit together

## Why

Checked at `2b2d914`: parcels, zones and rooms that were drawn by hand or simplified one by one have slivers and overlaps between them, and `marrow` couldn't find or repair them. No widely used Rust library does either. It is also the first part with several files, which harder tasks for agents need.

## Do

1. Write `compare/cover/SPEC.md`, then the package files `packages/marrow/cover*.blood` and plain Rust in `compare/cover/rust`.
2. Write a slow, exact reference in Python that makes the acceptance tests, and test both versions with random maps.
3. Compare with GEOS on made-up parcels and on openly licensed real maps. Maps are downloaded and never checked in.
4. Add two tasks for agents: find a hidden fault from a user's complaint, and make a change that runs through all files.

## Leave alone

`union.blood` and `overlay.blood`, which join and cut areas and don't repair them.

## Done when

- Blood and Rust give the same result on every map.
- No area gets a long thin spike.
- `compare/cover/README.md` has the speed, the results beside GEOS and every agent try.

## Checks

See "Run it" in `compare/cover/README.md`. The real maps need the network.

## Ask Daniel first if

A map has no open licence.
