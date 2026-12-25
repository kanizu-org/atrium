---
id: A-7
title: transfuse fits drawings in any length unit and can lock a known scale
status: claimed
waits_on:
agent: Antigravity, 2026-12-25T14:01:17Z
---

# A-7: Fit drawings in any length unit

Good for Antigravity. It doesn't need A-6, so both can run at once.

## Why

Checked at `b7f1f5f`: `packages/transfuse/align.blood` says its points are in metres, and `lock_scale` can lock the scale only to 1. Many CAD and BIM files are in millimetres or feet. Someone who knows their drawing is in millimetres wants to lock the scale to 0.001. Today they must convert every point first, and if they forget, the least-squares fit still succeeds, with a scale of 1 and large distances left over.

## Do

Work in `packages/transfuse/align.blood` and `align_tests.blood`.

1. Let the caller lock the scale to any positive value, in both `fit_similarity` and `fit_ransac`. Locking to 1 stays as easy as it is now.
2. Make a scale that is zero, negative or not finite an error.
3. In the doc comments, say that source and target may use different units, that `scale` is target units per source unit, and that the tolerance, the distances left over and the move are in target units. `apply` passes `z` through unchanged, so say that a height stays in source units.
4. Check `MIN_SPREAD_SQ`. It is a fixed distance in metres, so either make it follow the size of the data or say why one number works for every unit.

## Leave alone

- Guessing the unit. The caller states it through the scale.
- Mirroring, which stays off, and the RANSAC steps.

## Done when

- A drawing in millimetres and one in US survey feet (1200/3937 m) each fit points in metres, with the scale locked and unlocked.
- With the scale locked, the returned scale is exactly the caller's value.
- The existing tests pass without a change to their expected values.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- `lock_scale` would have to be removed or renamed.
