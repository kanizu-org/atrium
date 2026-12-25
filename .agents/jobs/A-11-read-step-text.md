---
id: A-11
title: plasma reads STEP files, the text format of IFC, scored against Rust
status: claimed
waits_on:
agent: Claude Code, 2026-12-25T21:35:00Z
---

# A-11: Read STEP files

## Why

Checked at `94aafad`: `plasma` is planned to read IFC, the open format every BIM tool exports, and has only WKB. An IFC file is a STEP file (ISO 10303-21): plain text with millions of numbered records that point at each other. Reading that text comes before anything that knows what a wall is.

As a comparison it brings what the first three parts don't: text in many languages, escapes, small strings, and looking records up by number. Kanizu has no STEP reader, so there is no Kanizu column.

## Do

1. **Spec first:** `compare/step/SPEC.md`, following [`compare/README.md`](../../compare/README.md).
2. **`packages/plasma`:** `step.blood`: read a whole file into its header and numbered records, find a record by number, list the records of a type, and list the numbers that are pointed at but missing.
3. **Plain Rust** of the same spec in `compare/step/rust`, standard library only.
4. **Score both** as `compare/README.md` says, and write `compare/step/README.md`.

## Leave alone

- What the records mean. Walls, units and placements are for the IFC layer on top.
- Writing STEP files, and the ANCHOR, REFERENCE and SIGNATURE sections.

## Done when

- Records, strings and numbers agree with IfcOpenShell on made-up files, including Japanese and German text.
- Every error says where in the file it is.
- The scores, with three agent tries per language, are in `compare/step/README.md`.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
./compare/step/run.sh
```

## Ask Daniel first if

- The IFC layer would need another shape for the records.
