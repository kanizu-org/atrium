---
id: A-45
title: Large IFC files need half the memory
status: claimed
waits_on:
agent: Claude Code, 2026-12-26T10:43Z
---

# A-45: Read large IFC files in half the memory

It changes `packages/plasma/step.blood` and no other file that a job changes, so it can run beside all of them.

## Why

Checked at `8d05120`: `ifc-to-geojson` needs 11 to 15 times the size of the file, because `read_step` holds every record as nested lists. A model of 500 MB is ordinary for a hospital or a station, and would need 6 GB or more, which many laptops and most cloud machines don't have to spare.

| Model | Size | Memory | Times the size |
|---|---:|---:|---:|
| `DigitalHub.ifc` | 13.7 MB | 190 MB | 13.9 |
| `Institute.ifc` | 10.4 MB | 120 MB | 11.5 |
| `SmileyWest.ifc` | 5.8 MB | 83 MB | 14.4 |
| `LargeBuilding.ifc` | 1.2 MB | 18 MB | 15.1 |
| `Duplex.ifc` | 2.3 MB | 31 MB | 13.9 |

This is the peak of the whole program, built with `--release` and run with `--rough`, on Linux. MB are 2²⁰ bytes.

## Do

Bring the memory down to at most 7 times the size of the file for the first three models, without changing what `StepFile`, `StepEntity`, `StepRecord` and `StepValue` look like to the code that uses them.

One lead, tried and not kept: `read_list` and `read_records` fill their lists one by one, so each list ends with room to spare, and a record's list almost always has one entry. Counting the items first and asking for exactly that much brought the five models to between 8.6 and 10.1 times, with the same output and no loss of time. It scanned nested lists once for each level, which a file made to do harm could use, so it needs a better form.

Where else to look:

- Each record holds its own copy of its name, and a file has a few hundred names for a million records.
- The program holds the file's bytes while it works on the records, and sometimes a second copy.
- The index takes 24 bytes a record, and most files number their records in rising order.

Things to get right:

- Time grows in step with the size, whatever the file looks like. That includes lists nested 64 deep, one list with a million values, and a file that is one long text.
- Errors stay the same, with the same position. So does which of several errors is reported.
- Read time may not grow by more than a tenth.

## Leave alone

- The public names and types of `step.blood`, and the files that use them. If half can't be reached without changing them, go as far as you get, and say in the PR what a change would bring and cost.
- Reading only a part of the file, and reading it from disk piece by piece.
- The numbers in `compare/`. They belong to the version that they were measured with.

## Done when

- The table is there again with the new numbers, measured in the same way, with the time before and after. Say how you measured the peak.
- The output for all five models is the same to the last byte.
- 10,000 made-up files, half of them damaged, give the same records and errors as the version before.
- A made-up file of 200 MB is read. State time and memory, before and after.
- `blood test --fuzz` finds no trap in 60 seconds.

## Checks

```sh
blood check
blood test
blood test --release
blood lint
```

## Ask Daniel first if

- The types would have to change to get below 10 times.
