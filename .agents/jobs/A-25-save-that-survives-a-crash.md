---
id: A-25
title: platelet replaces a group of files all or nothing, scored against Rust
status: done
waits_on: A-23
agent: Claude Code, 2026-12-26T06:40:00Z
---

# A-25: Safe saving

## Why

Checked at `2b2d914`: a Shapefile is four to seven files and a set of 3D tiles is thousands. When a program stops while it replaces them, the user has a mix of old and new ones that looks fine. Ordinary tests don't see such mistakes, which makes it a good test of how careful agents are in each language.

## Do

1. Write `compare/save/SPEC.md`, then the new package `packages/platelet` and plain Rust in `compare/save/rust`.
2. Write a judge that records what a program does to the disk and tries what a power cut could leave at each point.
3. Prove the judge with planted mistakes, then run the agents' tries.

## Leave alone

The other packages. They work on bytes and don't touch files.

## Done when

- The judge finds no fault in either version and catches every planted one.
- `compare/save/README.md` has every agent try.

## Checks

`python3 compare/save/judge.py blood` and `rust`, about a minute each. It needs Linux and `strace`.

## Ask Daniel first if

It should also promise something on Windows or Mac.
