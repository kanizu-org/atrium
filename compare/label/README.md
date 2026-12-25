# Label points: Blood, plain Rust and Kanizu

The label point of a polygon is the inside spot farthest from any edge, where a label, room tag or pin fits best. [`SPEC.md`](SPEC.md) is the job, and [`../README.md`](../README.md) says how the scores work.

- **Blood:** [`packages/marrow/label.blood`](../../packages/marrow/label.blood)
- **Plain Rust:** [`rust/src/lib.rs`](rust/src/lib.rs)
- **Kanizu:** [`polylabel.rs`](https://github.com/kanizu-org/kanizu/blob/a84712724212526fa7f49f9ff353ae4b9a2b6fdc/crates/kanizu-core/src/editing/polylabel.rs) at `a847127`, fetched by `run.sh` and never checked in

Measured on 2026-12-25 with Blood 0.0.23 and Rust 1.100.1, on a shared 4-core cloud machine (Intel Xeon at 2.10 GHz, Linux). Neighbours on that machine come and go. A fourth run was up to 50% slower for all three versions, so trust the ratios more than the times.

## In short

- **Results:** Blood and Rust give the same distances to the last bit on all 1,202 benchmark shapes.
- **Speed:** Blood takes 1.0 to 2.0 times as long as plain Rust, after one round of tuning. Both are faster than Kanizu's version at the same tolerance.
- **Agents:** every agent got it right in both languages. Writing from nothing took 1.7 times the tokens in Blood. Those agents looked things up 21 to 25 times each, and the Rust agents never did. Changing existing code took 1.1 times.
- **Not shown:** anything about a large codebase, or about Windows.

## Results

43 cases in both languages: 23 shapes and 20 errors. The best possible distance of each shape was worked out by hand or with GEOS 3.14.1, and checked against GEOS. All pass in both. The cases catch all 13 planted bugs in both.

```sh
python3 compare/label/cases.py --check    # needs shapely
```

## Speed

Microseconds per polygon, one thread, fastest of 15. The times are the lowest and highest of three whole runs, and the ratios include the slow fourth.

| Shapes | Vertices | Tolerance | Blood | Plain Rust | Kanizu | Blood ÷ Rust |
|---|---:|---:|---:|---:|---:|---:|
| 1,000 rooms | 6 | 1 cm | 33–35 | 29–31 | 100–104 | 1.1 |
| 100 floors with columns | 86 | 1 cm | 167–171 | 144–146 | 647–662 | 1.2–1.3 |
| 50 parcels and lakes | 540 | 10 cm | 423–438 | 229–239 | 1,561–1,605 | 1.8–2.0 |
| 2 coastlines | 20,000 | 10 m | 9,010–9,247 | 4,761–5,063 | 32,155–33,338 | 1.8–2.0 |
| 50 long corridors | 4 | 5 cm | 107–115 | 103–110 | 370–393 | 1.0–1.1 |

Library, stripped: Blood 115,992 bytes, plain Rust 320,344 bytes.

**The tuning.** As first written, Blood took 1.4 to 4.1 times as long as Rust, and was worst on big outlines. Its `.min` and `.max` also put NaN and signed zeros in order, and in the inner loop that cost about 3 times. Plain comparisons there fixed most of it. The same change made Rust nearly 4 times slower on the biggest outlines, so Rust keeps its `.min` and `.clamp`.

**About Kanizu.** The times are for the same tolerance and nearly the same method. Kanizu usually asks for less: 2% of the shape's size and at most 96 steps. Its version measures each edge twice and keeps squares that can no longer win, which probably explains most of the difference. I read that from its code and didn't measure it.

```sh
./compare/label/run.sh                       # speed and size
python3 compare/ease/times.py label          # the build and test times below
```

## Code: writing it from the spec

Three fresh agents in each language, same model and same words. Tokens are beyond the 124,106 that an idle agent used.

| | Blood 1 | Blood 2 | Blood 3 | Rust 1 | Rust 2 | Rust 3 |
|---|---:|---:|---:|---:|---:|---:|
| Hidden cases passed, of 43 | 43 | 43 | 43 | 43 | 43 | 43 |
| Compiler stops before the tests first passed | 3 | 3 | 3 | 0 | 0 | 0 |
| Test failures before the tests first passed | 0 | 2 | 0 | 2 | 6 | 4 |
| Tokens | 104,962 | 87,653 | 87,998 | 57,317 | 54,233 | 54,798 |
| Tool calls | 20 | 19 | 20 | 9 | 8 | 7 |
| Documentation lookups | 22 | 21 | 25 | 0 | 0 | 0 |
| Lines of code | 243 | 245 | 233 | 299 | 325 | 328 |

The finished versions in this repository are 216 lines in Blood and 261 in Rust. Part of that gap is only layout, because Rust's formatter breaks long lines.

## Build and test times

Middle of 5 tries, on this one small package.

| Step | Blood, empty cache | Rust, empty cache | Blood, after an edit | Rust, after an edit | Blood, no change | Rust, no change |
|---|---:|---:|---:|---:|---:|---:|
| check | 0.54 s | 0.13 s | 0.06 s | 0.06 s | 0.01 s | 0.02 s |
| test | 1.89 s | 1.28 s | 1.10 s | 1.07 s | 0.01 s | 0.88 s |
| optimized tests | 1.76 s | 0.93 s | 1.12 s | 0.86 s | 0.49 s | 0.22 s |
| lint | 0.59 s | 0.18 s | 0.15 s | 0.11 s | 0.01 s | 0.05 s |

With an empty cache, Blood is slower at every step. After an edit the two are close. With nothing changed, `blood test` answers from its cache, while `cargo test` runs the tests again. This says nothing about a project of Kanizu's size, which is where build time hurts.

Installed, the Blood toolchain takes 246 MB and the Rust one here 624 MB.

## Test: do the agents' own tests catch bugs?

| | Blood 1 | Blood 2 | Blood 3 | Rust 1 | Rust 2 | Rust 3 |
|---|---:|---:|---:|---:|---:|---:|
| Tests written | 27 | 27 | 27 | 32 | 29 | 32 |
| Lines of tests | 434 | 381 | 482 | 533 | 683 | 617 |
| Tests that fail on the finished code | 0 | 2 | 0 | 2 | 1 | 2 |
| Planted bugs caught, of 13 | 12 | 12 | 12 | 12 | 12 | 12 |

All six missed the same bug, and that was my doing: see the first point under [What went wrong](#what-went-wrong).

A few of the agents' tests fail on the finished code itself, 2 of 81 in Blood and 5 of 93 in Rust. Those don't count as catching a bug.

## Understand: reading and changing code

Three more agents in each language read the finished code, answered ten questions before running anything, then [added an option](change/CHANGE.md).

| | Blood 1 | Blood 2 | Blood 3 | Rust 1 | Rust 2 | Rust 3 |
|---|---:|---:|---:|---:|---:|---:|
| Questions right, of 10 | 10 | 10 | 10 | 10 | 10 | 10 |
| Hidden cases for the change | all 6 | all 6 | all 6 | all 5 | all 5 | all 5 |
| Compiler stops before the tests first passed | 1 | 1 | 1 | 0 | 0 | 0 |
| Tokens | 31,019 | 29,225 | 26,247 | 25,295 | 25,513 | 26,374 |
| Tool calls | 6 | 8 | 4 | 5 | 3 | 4 |

Blood has one case more because its options can have default values, so leaving the new one out needed a test.

## Notes from building it (judged)

- Blood reads much like Rust, and the first version compiled after one correction.
- The compiler often reports one mistake, then the next one once that is fixed. Numbers in lists and loops often need a type such as `0.1f64`.
- `blood test` skips what hasn't changed, and a failed property test prints a command that replays it.
- Default option values made the change smaller in Blood. In Rust it broke every caller.

## What went wrong

- **My first spec had a mistake, and all six writing agents noticed it.** Rounding the first row of squares up instead of down left strips of some shapes unsearched, which broke the promise about `gap`. My own versions and cases had missed it. Each agent worked round it and left it out of its tests, because a version that kept to the spec's words would have failed. The spec, both versions and the cases are now right. The writing took longer in both languages because of it.
- **Agents' tests also found an overflow** near the largest coordinate allowed, so the limit went from 1e150 to 1e100 afterwards. The writing agents' tests were scored against code with the old limit.
- The `change` agents worked on the code from before the speed tuning and the new limit.

## What this can't show yet

- **Three tries, one model, one small part.** The token difference for writing is clear. The smaller ones may not be.
- **The questions were too easy to tell the languages apart.** Everyone got ten out of ten.
- **The agents were told to stay in their folder.** I couldn't check that from outside. Their code is their own as far as I can tell from reading it.
- **Memory safety, threads, files and text** don't come up in this part.
