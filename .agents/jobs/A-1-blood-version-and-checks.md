---
id: A-1
title: Atrium uses a current Blood and checks itself on every PR
status: claimed
waits_on:
agent: Claude, started by Daniel 2026-12-25
---

# A-1: Update Blood and add checks

This job is taken. Don't start it.

## Why

Checked at `1ca7626`: `workspace.blood` pins Blood `0.0.21`, and the repository has no automatic checks.

- Blood's [0.0.23 notes](https://github.com/anomalyco/blood/blob/v0.0.23/releases/pending/v0.0.23.md) fix wrong results from triangular pair loops in 0.0.21 and 0.0.22. Geometry code often loops over pairs this way.
- 0.0.23 also refuses projects pinned to an older version.

## Do

1. Move the pin to a published version with that fix, and update the version in `README.md` and `AGENTS.md`.
2. Run `blood check`, `blood test` and `blood lint` on every PR.

## Leave alone

- The code in `packages/`, unless the new version refuses it.

## Done when

- The three commands pass on GitHub with the new version.
- The "Held by other work" list in this folder's `README.md` is empty.
