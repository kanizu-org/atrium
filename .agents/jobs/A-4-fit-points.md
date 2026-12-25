---
id: A-4
title: transfuse fits a drawing to map points and ignores bad ones
status: claimed
waits_on: A-1
agent: Antigravity, 2026-12-25T12:31:07Z
---

# A-4: Fit drawings to map points

Good for Antigravity. It doesn't need A-2, so both can run at once.

## Why

The README plans "2D Helmert / Umeyama + RANSAC alignment" for `transfuse`, and at `1ca7626` none of it exists. Kanizu fits drawings with [`georef::fit`](https://github.com/kanizu-org/kanizu/blob/7c9c0ca7/crates/kanizu-core/src/georef.rs) and [`register::pose::fit`](https://github.com/kanizu-org/kanizu/blob/7c9c0ca7/crates/kanizu-core/src/register/pose.rs), which lowers the weight of bad points instead of dropping them. It's also a good test of Blood's services, since the random choices can be passed in and repeated.

## Do

Work in `packages/transfuse`, in new files `align.blood` and `align_tests.blood`. Input and output are plane coordinates in metres.

1. **Least-squares fit** of a move, turn and uniform scale to pairs of points, with an option to lock the scale. Return the fit, the distance left at each point and their root mean square. It never mirrors the drawing.
2. **RANSAC** on top of it: pick pairs at random, keep the fit most points agree with, then fit again on those points. The caller gives the tolerance, the number of tries and the source of randomness.
3. Say which points were left out.

## Leave alone

- `plane.blood`, which belongs to A-2.
- Matching lines or finding pairs automatically.

## Done when

- A known fit comes back from exact points to 1e-9 in turn and scale, also with coordinates around 100 km from the origin.
- With 30% bad points among 50, over 100 fixed seeds, the result matches the known fit within the tolerance.
- The same seed always gives the same answer.
- Fewer than two points, points all in one place and values that aren't finite return errors.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- A public type in `lib.blood` would have to change.
