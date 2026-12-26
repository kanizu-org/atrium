# Cutting polygons into triangles: Blood and plain Rust

Nothing can draw a floor slab, a roof or a lake with islands until it is cut into triangles. [`SPEC.md`](SPEC.md) is the job, and [`../README.md`](../README.md) says how the scores work. This part was picked to be hard: it needs exact sums wider than 64 bits, and a mesh that changes while it is being walked.

- **Blood:** [`packages/fibrin/triangulate.blood`](../../packages/fibrin/triangulate.blood)
- **Plain Rust:** [`rust/src/lib.rs`](rust/src/lib.rs)
- **Kanizu:** no column, because it uses the `spade` crate here and no code of its own.

Measured on 2026-12-26 with Blood 0.0.23 and Rust 1.100.1, on a shared 4-core cloud machine (Intel Xeon at 2.30 GHz, Linux). Neighbours on that machine come and go, so trust the ratios more than the times.

## In short

- **Results:** both versions pass the same 25 tests, which check every triangle exactly.
- **Speed:** Blood takes 1.02 to 1.17 times as long as plain Rust.
- **Agents:** every agent got it right in both languages. Writing from nothing took 1.7 times the tokens in Blood, and changing existing code 1.5 times.
- **The agents did better than I did.** My own versions passed all the tests and were still far too slow on some ordinary shapes. All six agents avoided that. The finished versions are now one agent's method.

## Results

25 tests in both languages. Where four corners lie on one circle, several answers are right, so the tests don't hold a list of triangles. They check the four rules of the spec exactly, for every triangle and side, on polygons of up to 100,000 corners. The same rules accept the triangles that Shapely 2.2.0 (GEOS 3.14.1) makes for 42 of these polygons, and refuse them after one is left out, turned round or flipped. On one nearly flat strip GEOS itself breaks the last rule. The tests catch all 13 planted bugs in both languages.

The Rust version also cut 2.4 million small random polygons without breaking a rule. That run isn't part of the tests.

```sh
python3 compare/mesh/cases.py --check    # needs shapely
```

## The version that wasn't good enough

I wrote both versions first, as for every part. They added the corners one by one, repaired the mesh by flipping sides, and passed every test. Then the agents' own tests ran against them, and some ran out of time. 100,000 corners nearly in line, closed by one long edge, took more than a minute and a half. The spec asks for seconds there in so many words, and my tests had no such shape.

All six agents who wrote the part had thought of this and used methods that stay fast whatever the shape. All three Blood versions also pass each other's tests. So the finished Blood version is now the shortest of those three, nearly as its agent wrote it, and the Rust version is the same method written again in Rust. The planted bugs, the questions and the tries at changing the code were done over for it.

Two things follow for reading the scores. The finished Blood version is no longer independent of the tries, and Blood 1's tests were scored on its own method.

## Speed

Nanoseconds per corner, one thread, fastest of 15. Lowest and highest of three whole runs.

| Shapes | Polygons | Corners | Blood | Plain Rust | Blood ÷ Rust |
|---|---:|---:|---:|---:|---:|
| An island with a ragged shore | 1 | 65,536 | 738–996 | 687–945 | 1.05–1.08 |
| Floor slabs with shafts | 5,000 | 85,222 | 155–246 | 147–230 | 1.03–1.07 |
| A sheet with holes in a grid | 1 | 40,004 | 405–530 | 347–464 | 1.02–1.17 |

Library, stripped: Blood 138,000 bytes, plain Rust 338,904 bytes.

**The tuning.** As first written, this method took 1.12 to 1.21 times as long in Blood. Both versions now keep the three numbers of an arrow side by side, and Blood's 128-bit sum does without a branch. That brought a few percent.

**One line can cost a lot in Blood.** The version that I gave up taught more about speed than this one. At first it took 1.71 to 2.02 times as long in Blood, although both languages ran about as many instructions. Nearly all of it came from a list whose entries were a struct of two numbers. Blood wrote the two one by one and read them back as one block, and the processor has to wait each time that happens. Packing both into one whole number closed the gap completely, to 0.88 to 1.01 times Rust's time. Rust got the same change and gained about 5%.

**What the agents wrote.** Their six versions were timed the same way, untuned. Paired up, Blood took 0.41 to 2.02 times as long as Rust. The method matters more than the language.

```sh
./compare/mesh/run.sh                       # speed and size
python3 compare/ease/times.py mesh          # the build and test times below
```

## Code: writing it from the spec

Three fresh agents in each language, same model and same words. Tokens are beyond the 124,106 that an idle agent used.

| | Blood 1 | Blood 2 | Blood 3 | Rust 1 | Rust 2 | Rust 3 |
|---|---:|---:|---:|---:|---:|---:|
| Hidden tests passed, of 25 | 25 | 25 | 25 | 25 | 25 | 25 |
| Compiler stops before the tests first passed | 2 | 6 | 1 | 1 | 1 | 0 |
| Test failures before the tests first passed | 3 | 3 | 0 | 2 | 4 | 3 |
| Tokens | 136,511 | 158,538 | 148,313 | 92,720 | 74,540 | 86,759 |
| Tool calls | 28 | 29 | 44 | 18 | 9 | 8 |
| Documentation lookups | 38 | 27 | 24 | 0 | 0 | 0 |
| Minutes | 26.2 | 19.9 | 22.0 | 29.5 | 14.5 | 15.5 |
| Lines of code | 410 | 716 | 637 | 640 | 510 | 651 |

The finished versions in this repository are 405 lines in Blood and 414 in Rust.

## Build and test times

Middle of 5 tries, on this one small package.

| Step | Blood, empty cache | Rust, empty cache | Blood, after an edit | Rust, after an edit | Blood, no change | Rust, no change |
|---|---:|---:|---:|---:|---:|---:|
| check | 0.57 s | 0.15 s | 0.04 s | 0.06 s | 0.01 s | 0.02 s |
| test | 2.49 s | 2.67 s | 1.57 s | 2.12 s | 1.53 s | 1.72 s |
| optimized tests | 2.28 s | 1.52 s | 1.01 s | 1.52 s | 0.80 s | 0.65 s |
| lint | 0.68 s | 0.20 s | 0.14 s | 0.10 s | 0.01 s | 0.04 s |

## Test: do the agents' own tests catch bugs?

| | Blood 1 | Blood 2 | Blood 3 | Rust 1 | Rust 2 | Rust 3 |
|---|---:|---:|---:|---:|---:|---:|
| Tests written | 26 | 22 | 26 | 31 | 29 | 27 |
| Lines of tests | 716 | 688 | 637 | 899 | 940 | 891 |
| Tests that fail on the finished code | 0 | 0 | 0 | 0 | 0 | 0 |
| Planted bugs caught, of 13 | 13 | 13 | 13 | 13 | 13 | 13 |

## Understand: reading and changing code

Three more agents in each language read the finished code, answered ten questions before running anything, then [added loose points inside the polygon](change/CHANGE.md), as a terrain model needs.

| | Blood 1 | Blood 2 | Blood 3 | Rust 1 | Rust 2 | Rust 3 |
|---|---:|---:|---:|---:|---:|---:|
| Questions right, of 10 | 10 | 10 | 10 | 10 | 10 | 10 |
| Hidden tests for the change, of 9 | 9 | 9 | 9 | 9 | 9 | 9 |
| Compiler stops before the tests first passed | 1 | 0 | 3 | 0 | 0 | 0 |
| Tokens | 52,763 | 45,635 | 49,281 | 34,369 | 32,092 | 33,038 |
| Tool calls | 15 | 8 | 11 | 4 | 5 | 5 |

Another three in each language had done the same with the version that I gave up, with other questions about it. They got everything right too:

| | Blood 1 | Blood 2 | Blood 3 | Rust 1 | Rust 2 | Rust 3 |
|---|---:|---:|---:|---:|---:|---:|
| Questions right, of 10 | 10 | 10 | 10 | 10 | 10 | 10 |
| Hidden tests for the change, of 9 | 9 | 9 | 9 | 9 | 9 | 9 |
| Compiler stops before the tests first passed | 1 | 0 | 0 | 1 | 0 | 0 |
| Tokens | 42,049 | 67,359 | 44,543 | 34,746 | 34,401 | 77,187 |
| Tool calls | 8 | 21 | 10 | 5 | 6 | 14 |

Three of those agents noticed that the code was slow on some shapes and said so. A fourth, Rust 3, built a faster way to add the loose points, which is why it used so many tokens.

## What went wrong

- **My tests had a gap**, as told above. No planted bug could show it, because the code was right and only slow.
- **Blood 3 saw scraps of other tries.** A search that was too wide and a list of running programs showed it parts of other agents' test helpers. It said so itself, and says it opened none of their folders.
- In Blood, all files of a package share one set of names. Again an agent's tests couldn't run against my code until I renamed something.

## What this can't show yet

- **Agents still never fail.** This part was meant to be hard enough to tell the languages apart by results. It wasn't: all 18 tries were right.
- **Steep and curved surfaces.** This is flat work, on whole numbers.
- **Three tries, one model, one small part**, as with the other parts.
