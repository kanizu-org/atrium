---
id: A-3
title: A repeatable comparison of the plane conversion in Blood, Rust and PROJ
status: claimed
waits_on: A-2
agent: Antigravity, 2026-12-25T12:45:47Z
---

# A-3: Compare the conversion with Kanizu

Good for a cloud agent.

## Why

Kanizu converts these coordinates through PROJ ([`convert_points`](https://github.com/kanizu-org/kanizu/blob/7c9c0ca7/crates/kanizu-core/src/gis/proj.rs)). Comparing A-2 with that alone would mix two questions: series against PROJ, and Blood against Rust. A third version, the same series in plain Rust, separates them.

## Do

1. Make a folder `compare/plane/`, outside `packages/`, with a small Rust program and a script that runs everything.
2. Make the points with a fixed seed: 10,000 per zone, within 2° of each origin. Give all three versions the same points.
3. Run three versions, forward and inverse, on one thread:
   - Atrium's batch functions, through a C library made with `blood build --emit cdylib --emit-header`. The exports go in a small package of their own under `compare/plane/`, so `transfuse` stays pure Blood.
   - The same series in plain Rust, written from the formula.
   - PROJ, called as Kanizu calls it: one kept transformation, one point at a time.
4. Write the results and how to repeat them in `compare/plane/README.md`.

The only new dependency is the Rust crate `proj`, at the version in Kanizu's `Cargo.toml`. It may need to build PROJ from source.

## Measure

- **Accuracy:** the largest distance from PROJ in each zone, and the largest round-trip error.
- **Speed:** points per second, as the median of at least 10 runs after a warm-up. Give the CPU, versions and build flags. Build Rust with overflow checks on and for the same CPU as Blood (`x86-64-v3` by default), and time PROJ's first set-up separately.
- **Size:** each library, stripped. Count PROJ's `proj.db`.
- **Effort:** what was hard to write in Blood, in a few sentences.

## Leave alone

- Kanizu's repository. Nothing there changes.
- `packages/transfuse`. If it has a bug, report it in the PR.

## Done when

- One command repeats all the numbers.
- The README says what the numbers mean for Kanizu, and what they don't show.

## Checks

```sh
blood check
blood test
```

Then the comparison itself, twice, to see that the numbers hold.

## Ask Daniel first if

- The comparison needs any other dependency.
