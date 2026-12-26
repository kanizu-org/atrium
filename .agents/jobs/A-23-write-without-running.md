---
id: A-23
title: Agents write six parts without running them, to see which language leads to fewer mistakes
status: done
waits_on:
agent: Claude Code, 2026-12-26T05:50:00Z
---

# A-23: Right first time

## Why

Checked at `2b2d914`: all 78 agent tries in `compare/` were right in the end, in both languages. So nothing showed which language leads to fewer mistakes.

## Do

1. Add the task `blind` to `compare/ease/trial.py`: the same as `write`, but the agent may only check and lint. A wrapper refuses every command that would run code.
2. Write the plan and the rule for stopping before the first try, in `compare/blind/README.md`.
3. Run the tries and write down every one.

## Leave alone

The specs and hidden tests of the six parts.

## Done when

- `compare/blind/README.md` says what came out, with every try in `results/`.

## Checks

`python3 compare/ease/trial.py new label blind blood FOLDER` makes a folder in which `./blood test` is refused and `./blood check` works.

## Ask Daniel first if

A new crate or another version of Blood would be needed.
