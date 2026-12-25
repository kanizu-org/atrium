---
id: A-12
title: marrow finds which area holds each point, on several threads, scored against Rust
status: claimed
waits_on:
agent: Claude Code, 2026-12-25T21:35:00Z
---

# A-12: Points in areas

## Why

Checked at `94aafad`: `marrow` plans a spatial index and has none. "Which zone, parcel, room or district is this point in?" is one of the most common GIS questions, asked for millions of points at once.

As a comparison it brings an index in one flat block of memory and, for the first time, work shared between threads. Kanizu does this with the `rstar` crate and not with its own code, so there is no Kanizu column.

## Do

1. **Spec first:** `compare/join/SPEC.md`, following [`compare/README.md`](../../compare/README.md).
2. **`packages/marrow`:** `index.blood`: a packed index over boxes, and for a set of areas with holes, the area that holds each point, using as many threads as the caller asks for.
3. **Plain Rust** of the same spec in `compare/join/rust`, standard library only.
4. **Score both** as `compare/README.md` says, and write `compare/join/README.md`.

## Leave alone

- Lines and nearest-neighbour searches.
- An index that can be changed after it is built.

## Done when

- Answers agree with Shapely on 100,000 made-up points, and are the same for any number of threads.
- The scores, with three agent tries per language, are in `compare/join/README.md`.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
./compare/join/run.sh
```

## Ask Daniel first if

- Threads would have to be started without the caller choosing how many.
