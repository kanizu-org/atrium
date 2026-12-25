# Points in areas: Blood and plain Rust

"Which zone, parcel, room or district is this point in?" for a great many points at once. [`SPEC.md`](SPEC.md) is the job, and [`../README.md`](../README.md) says how the scores work. This is the first part that shares its work between threads.

- **Blood:** [`packages/marrow/index.blood`](../../packages/marrow/index.blood)
- **Plain Rust:** [`rust/src/lib.rs`](rust/src/lib.rs)
- **Kanizu:** no column, because it uses the `rstar` crate here and no code of its own.

Measured on 2026-12-26 with Blood 0.0.23 and Rust 1.100.1, on a shared 4-core cloud machine (Intel Xeon at 2.30 GHz, Linux). Neighbours on that machine come and go, and times moved by a third between runs, so trust the ratios more than the times.

## In short

- **Results:** both versions pass the same 25 tests and agree with Shapely.
- **Speed:** finding points takes about the same time in both, on 1, 2 and 4 threads. Blood is 15 to 25% faster with plain boxes.
- **Agents:** every agent got it right in both languages. Writing from nothing took 2.4 times the tokens in Blood, and changing existing code 1.4 times.
- **The agents were more careful than I was.** Their tests, in both languages, found a rounding mistake in both of my versions.

## Results

25 tests in both languages, on hand-made areas and made-up maps, with 1 to 64 threads. Shapely 2.2.0 agrees on 400 searches among 5,000 boxes and on 126,875 points, leaving out those that lie exactly on an edge, where Shapely has a rule of its own. The tests catch all 16 planted bugs in both languages.

```sh
python3 compare/join/cases.py --check    # needs shapely and numpy
```

## Speed

Fastest of 15. Lowest and highest of three whole runs.

| Input | Step | Threads | Blood | Plain Rust | Blood ÷ Rust |
|---|---|---:|---:|---:|---:|
| 40,000 parcels | build, ns per corner | 1 | 14.4–19.8 | 16.5–23.9 | 0.83–0.92 |
| | find, ns per point | 1 | 545–723 | 522–729 | 0.99–1.04 |
| | | 2 | 269–281 | 285–309 | 0.91–0.97 |
| | | 4 | 124–160 | 138–151 | 0.90–1.06 |
| 400 districts with 400 corners each | build, ns per corner | 1 | 8.9–9.4 | 8.9–9.4 | 0.99–1.03 |
| | find, ns per point | 1 | 263 | 242–249 | 1.06–1.09 |
| | | 2 | 139–169 | 134–180 | 0.94–1.03 |
| | | 4 | 86–101 | 77–91 | 0.97–1.31 |
| 200,000 boxes | build, ns per box | 1 | 51–100 | 63–117 | 0.75–0.86 |
| | search, ns per search | 1 | 1,006–1,720 | 1,202–2,200 | 0.78–0.85 |

Library, stripped: Blood 501,056 bytes, plain Rust 389,816 bytes. This is the first part where Blood's is the larger one. It brings Blood's thread pool along.

**First tuning.** As first written, Blood took 1.50 times as long to index parcels and 2.5 times as long to index plain boxes, and 0.96 to 1.15 times to find points. Nearly all of the building was sorting by a float with a tie break. Both versions now sort plain whole numbers instead. Indexing boxes became 4 times faster in Blood and 1.5 times in Rust.

**Second change, after the agents.** This part had more than the one round that the rules allow. While fixing the mistake below I also took over two ideas that the agents had: put a small box around every 16 edges, and pass over any box that can't hold a lower number than the area already found. Finding points in districts became about 3 times faster in both languages. The ratios between them hardly moved: before this change, finding points took 0.94 to 1.16 times as long in Blood.

**What the agents wrote.** Their six versions were timed the same way, untuned. Paired up, Blood took 0.53 to 1.33 times as long to find points and 0.30 to 1.75 times to build. Different ideas matter more than the language here.

```sh
./compare/join/run.sh                       # speed and size
python3 compare/ease/times.py join          # the build and test times below
```

## Code: writing it from the spec

Three fresh agents in each language, same model and same words. Tokens are beyond the 124,106 that an idle agent used.

| | Blood 1 | Blood 2 | Blood 3 | Rust 1 | Rust 2 | Rust 3 |
|---|---:|---:|---:|---:|---:|---:|
| Hidden tests passed, of 25 | 25 | 25 | 25 | 25 | 25 | 25 |
| Compiler stops before the tests first passed | 7 | 1 | 7 | 0 | 2 | 0 |
| Test failures before the tests first passed | 0 | 0 | 0 | 1 | 4 | 1 |
| Tokens | 154,687 | 141,327 | 156,230 | 61,720 | 60,777 | 62,756 |
| Tool calls | 36 | 31 | 38 | 10 | 9 | 10 |
| Documentation lookups | 31 | 35 | 40 | 0 | 0 | 0 |
| Minutes | 20.4 | 22.3 | 19.2 | 13.3 | 15.9 | 11.6 |
| Lines of code | 470 | 404 | 463 | 382 | 421 | 419 |

The finished versions in this repository are 301 lines in Blood and 299 in Rust.

## Build and test times

Middle of 5 tries, on this one package.

| Step | Blood, empty cache | Rust, empty cache | Blood, after an edit | Rust, after an edit | Blood, no change | Rust, no change |
|---|---:|---:|---:|---:|---:|---:|
| check | 0.53 s | 0.16 s | 0.04 s | 0.06 s | 0.01 s | 0.02 s |
| test | 1.91 s | 1.47 s | 1.06 s | 0.96 s | 0.80 s | 0.73 s |
| optimized tests | 2.43 s | 1.16 s | 1.54 s | 1.10 s | 0.73 s | 0.20 s |
| lint | 0.63 s | 0.18 s | 0.13 s | 0.10 s | 0.01 s | 0.04 s |

With no change, Blood's tests still take 0.8 seconds, because it runs tests that start threads again each time.

## Test: do the agents' own tests catch bugs?

| | Blood 1 | Blood 2 | Blood 3 | Rust 1 | Rust 2 | Rust 3 |
|---|---:|---:|---:|---:|---:|---:|
| Tests written | 29 | 30 | 25 | 27 | 30 | 36 |
| Lines of tests | 755 | 748 | 701 | 663 | 973 | 1,115 |
| Tests that fail on the finished code | 0 | 0 | 0 | 0 | 0 | 0 |
| Planted bugs caught, of 16 | 16 | 16 | 16 | 16 | 16 | 16 |

## Understand: reading and changing code

Three more agents in each language read the finished code, answered ten questions before running anything, then [added a search for the nearest area](change/CHANGE.md).

| | Blood 1 | Blood 2 | Blood 3 | Rust 1 | Rust 2 | Rust 3 |
|---|---:|---:|---:|---:|---:|---:|
| Questions right, of 10 | 10 | 10 | 10 | 10 | 10 | 10 |
| Hidden tests for the change, of 13 | 13 | 13 | 13 | 13 | 13 | 13 |
| Compiler stops before the tests first passed | 2 | 2 | 1 | 0 | 0 | 0 |
| Tokens | 50,846 | 48,962 | 40,623 | 31,354 | 32,371 | 35,822 |
| Tool calls | 10 | 11 | 9 | 5 | 5 | 5 |

## The mistake that the agents' tests found

A search first asks whether the point is in the box around an area, and only then looks at its edges. My boxes ended at the outermost corners. But the spec works out where an edge crosses a height in floats, and rounding can put that place a hair to the left or right of both ends of the edge. A point in that gap is inside by the spec, and my versions missed it.

All six agents who wrote the part from the spec saw this coming, allowed for it and tested for it. My tests against Shapely left out points on edges, so they couldn't show it. Both versions are fixed, two tests and one planted bug are added, and all twelve tries were scored again with them.

## What went wrong

- **Two Blood tries saw a scrap of each other.** Tries 2 and 3 kept scratch files under the same names in the shared temporary folder, and each ran the other's helper script once. The script broke their own code on purpose to try their tests, and held no solution. The two finished versions have little in common. Later parts tell agents to keep such files in their own folder.
- **Blood fills the disk.** It keeps a folder of tens of megabytes for every place it has ever worked in. After 500 throwaway copies that was 44 GB, the disk was full, and a scoring run had to be started again. `blood cache prune` didn't find any of it. `trial.py` now gives them a cache that it throws away.
- The `change` agents worked on the code from before the fix above, and nobody was told about the mistake.

## What this can't show yet

- **More than 4 threads.** The machine has no more.
- **Real maps.** These cells are about the same size and evenly spread, which is kind to an index.
- **Three tries, one model, one small part**, as with the other parts. The questions are still too easy to tell the languages apart.
