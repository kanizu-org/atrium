# Reading STEP text, the format of IFC: Blood and plain Rust

A STEP file holds numbered records that point at each other. It is how nearly every IFC file is written. [`SPEC.md`](SPEC.md) is the job, and [`../README.md`](../README.md) says how the scores work.

- **Blood:** [`packages/plasma/step.blood`](../../packages/plasma/step.blood)
- **Plain Rust:** [`rust/src/lib.rs`](rust/src/lib.rs)
- **Kanizu:** no column, because it has no STEP reader.

Measured on 2026-12-26 with Blood 0.0.23 and Rust 1.100.1, on a shared 4-core cloud machine (Intel Xeon at 2.10 GHz, Linux). Neighbours on that machine come and go, so trust the ratios more than the times.

## In short

- **Results:** both versions pass the same 38 cases, and a third reader and IfcOpenShell agree with them.
- **Speed:** Blood takes 0.7 to 1.0 times as long as plain Rust. This is the first part where it is ahead on nearly everything, and it was so before any tuning.
- **Agents:** every agent got it right in both languages. Writing from nothing took 2.2 times the tokens in Blood, and changing existing code 1.1 times.
- **Not shown:** a real IFC file from a real program. All files here are made up.

## Results

38 cases in both languages. They hold 203 small files, a file cut off at 455 places, and one with each byte swapped for 13 others in turn, 7,294 in all. The expected answers come from a third reader, in Python. IfcOpenShell 0.9.0 agrees with that reader on all 5,058 values of two IFC files, one of them written by IfcOpenShell itself. It can't confirm the error cases, which rest on the spec alone. The cases catch all 16 planted bugs in both languages.

```sh
python3 compare/step/cases.py --check    # needs ifcopenshell
```

## Speed

Milliseconds to read a whole file into records, one thread, fastest of 15. Lowest and highest of three whole runs.

| File | Size | Values | Blood | Plain Rust | Blood ÷ Rust |
|---|---:|---:|---:|---:|---:|
| Points and faces | 4.0 MB | 260,000 | 25.9–26.6 | 34.3–36.5 | 0.73–0.77 |
| One big mesh | 2.3 MB | 192,004 | 9.6–10.0 | 12.3–13.0 | 0.77–0.79 |
| Walls and properties | 2.9 MB | 202,500 | 17.9–19.0 | 18.8–19.4 | 0.92–1.01 |
| Text in other scripts | 2.9 MB | 150,000 | 15.8–16.2 | 19.7–20.0 | 0.79–0.82 |

Library, stripped: Blood 201,560 bytes, plain Rust 370,184 bytes.

**The tuning.** As first written, Blood took 0.72 to 0.82 times as long as Rust. In Rust, sharing one pile for the values of open lists made the file of walls a third faster. In Blood, reading short numbers by hand and skipping blanks sooner both made it slower, so Blood stays as first written.

**Why Blood is ahead.** This job makes a great many small texts and lists. About 30% of the instructions in the first Rust version went to asking the system for memory and giving it back. Blood keeps texts of up to 23 bytes inside the value and brings its own allocator, which probably explains most of the difference. I didn't measure that part by itself.

**What the agents wrote is as fast.** The six versions that agents wrote from the spec, with no word about tuning, were timed the same way. Paired up, Blood took 0.58 to 0.87 times as long as Rust. On walls and properties, all three Blood versions beat mine.

```sh
./compare/step/run.sh                       # speed and size
python3 compare/ease/times.py step          # the build and test times below
```

## Code: writing it from the spec

Three fresh agents in each language, same model and same words. Tokens are beyond the 124,106 that an idle agent used.

| | Blood 1 | Blood 2 | Blood 3 | Rust 1 | Rust 2 | Rust 3 |
|---|---:|---:|---:|---:|---:|---:|
| Hidden cases passed, of 38 | 38 | 38 | 38 | 38 | 38 | 38 |
| Compiler stops before the tests first passed | 6 | 3 | 3 | 0 | 0 | 0 |
| Test failures before the tests first passed | 1 | 1 | 1 | 1 | 3 | 3 |
| Tokens | 108,773 | 131,765 | 132,308 | 57,481 | 54,687 | 60,069 |
| Tool calls | 24 | 26 | 28 | 7 | 6 | 7 |
| Documentation lookups | 34 | 38 | 40 | 0 | 0 | 0 |
| Minutes | 8.0 | 9.6 | 9.2 | 6.4 | 7.4 | 8.1 |
| Lines of code | 539 | 483 | 469 | 517 | 537 | 557 |

The finished versions in this repository are 565 lines in Blood and 501 in Rust.

## Build and test times

Middle of 5 tries, on this one small package.

| Step | Blood, empty cache | Rust, empty cache | Blood, after an edit | Rust, after an edit | Blood, no change | Rust, no change |
|---|---:|---:|---:|---:|---:|---:|
| check | 0.59 s | 0.20 s | 0.04 s | 0.08 s | 0.01 s | 0.02 s |
| test | 1.51 s | 1.03 s | 0.54 s | 0.44 s | 0.01 s | 0.16 s |
| optimized tests | 2.33 s | 1.27 s | 1.47 s | 1.14 s | 0.35 s | 0.07 s |
| lint | 0.60 s | 0.21 s | 0.13 s | 0.10 s | 0.01 s | 0.04 s |

## Test: do the agents' own tests catch bugs?

| | Blood 1 | Blood 2 | Blood 3 | Rust 1 | Rust 2 | Rust 3 |
|---|---:|---:|---:|---:|---:|---:|
| Tests written | 31 | 28 | 25 | 52 | 50 | 42 |
| Lines of tests | 594 | 617 | 575 | 901 | 1,118 | 1,255 |
| Tests that fail on the finished code | 0 | 0 | 0 | 0 | 0 | 0 |
| Planted bugs caught, of 16 | 15 | 16 | 16 | 16 | 16 | 16 |

## Understand: reading and changing code

Three more agents in each language read the finished code, answered ten questions before running anything, then [let the caller pick the types to keep](change/CHANGE.md).

| | Blood 1 | Blood 2 | Blood 3 | Rust 1 | Rust 2 | Rust 3 |
|---|---:|---:|---:|---:|---:|---:|
| Questions right, of 10 | 10 | 10 | 10 | 10 | 10 | 10 |
| Hidden cases for the change, of 8 | 8 | 8 | 8 | 8 | 8 | 8 |
| Compiler stops before the tests first passed | 0 | 1 | 1 | 0 | 0 | 0 |
| Tokens | 29,110 | 28,984 | 30,398 | 26,998 | 26,744 | 26,612 |
| Tool calls | 4 | 6 | 7 | 4 | 4 | 5 |

## What each language's library got wrong or right

- **Rust's own number parser gives a wrong answer** for a number with a million zeros and an exponent to match, such as `0.000…025E1000001`. Blood's gets it right. All three Rust agents found this and worked round it. I hadn't, and only their tests showed me. Both versions and the cases now cover it.
- **Blood's normal hash table is not safe with input from strangers.** Its documentation says so: someone could pick record numbers that make it very slow. The safe one needs random numbers, which a plain reader shouldn't ask for. My first version used the normal one. All three Blood agents read the page and used a sorted list, and so do both finished versions now.

## What went wrong

- The Rust agents' tests also found that two files with the same content but different blanks weren't equal in my Rust version. That is fixed.
- In Blood, all files of a package share one set of names. Two agents had a helper in their tests with the same name as one of mine, so their tests couldn't run against my code until I renamed it. Rust's tests live in a crate of their own and can't clash like that.
- The `change` agents worked on the code from before the fixes above.

## What this can't show yet

- **Real files.** Exporters write odd things that a made-up file doesn't.
- **What the records mean.** Nothing here knows the IFC schema, so a wall is just a name with values.
- **Three tries, one model, one small part**, as with the other parts. The questions are still too easy to tell the languages apart.
