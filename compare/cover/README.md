# Making areas fit together: Blood and plain Rust

Parcels, zones, land cover and the rooms of a floor should cover the ground once. Drawn data rarely does: two people draw the same border a centimetre apart, or each area is simplified on its own. This part finds every overlap and every narrow gap, and gives back areas that fit. [`SPEC.md`](SPEC.md) is the job, [`DATA.md`](DATA.md) lists the maps, and [`../README.md`](../README.md) says how the scores work.

- **Blood:** the five `cover*.blood` files in [`packages/marrow`](../../packages/marrow), 1,385 lines of code
- **Plain Rust:** [`rust/`](rust), 1,225 lines
- **Beside them:** [GEOS](https://libgeos.org), the C++ library under PostGIS, QGIS and Shapely, which has a cleaner of its own since version 3.14

It is the first part made of several files, so it also carries two harder tasks for agents: find a hidden fault, and make a change that runs through all of it.

## Speed

`run.sh` on 2026-12-26, on a shared 4-core cloud machine (Intel Xeon at 2.10 GHz), with Blood 0.0.23, Rust 1.100.1 and GEOS 3.14.1 through Shapely 2.2.0. Best of 5, on one thread, and for GEOS best of 3, or one run where that takes over 20 seconds. Blood and Rust gave the same result to the last digit on every map.

| Map | Corners | Blood | Rust | Blood ÷ Rust | GEOS, own snapping |
|---|---:|---:|---:|---:|---:|
| 2,000 made-up parcels | 8,000 | 0.036 s | 0.034 s | 1.06 | 1.58 s |
| 40,000 made-up parcels | 160,000 | 1.04 s | 0.98 s | 1.06 | 53 s |
| Provinces of the world, simplified one by one | 372,916 | 0.87 s | 0.74 s | 1.17 | 16.3 s |
| Provinces of the world, as they come | 1,286,623 | 2.25 s | 1.86 s | 1.21 | 3.7 s |
| Urban areas of the world | 1,140,979 | 2.24 s | 1.85 s | 1.21 | 2.3 s |

GEOS works on floats and takes any coordinates. Blood and Rust work on whole numbers, and putting floats on that grid isn't in these times.

The program that ran these is 404,376 bytes in Blood and 628,128 in Rust, stripped.

## What comes out, beside GEOS

GEOS first pulls corners together that lie within a snapping distance. Left alone it chooses a very small one. `far` counts areas with a corner that ended up farther from their old border than twice the widest gap allowed, which is what a long thin spike looks like. All results are free of overlaps.

| Map | | Areas lost | Farthest corner | `far` |
|---|---|---:|---:|---:|
| 40,000 parcels, gaps up to 100 mm | Blood and Rust | 0 | 40 mm | 0 |
| | GEOS, own snapping | 0 | 150,545 mm | 8,033 |
| | GEOS, snapping 30 mm | 0 | 49,988 mm | 688 |
| | GEOS, snapping 100 mm, 2.3 s | 0 | 55 mm | 0 |
| Simplified provinces, gaps up to 0.005° | Blood and Rust | 0 | 0.015° | 18 |
| | GEOS, own snapping | 0 | 0.497° | 52 |
| | GEOS, snapping 0.001°, 11 s | 1 | 0.447° | 29 |
| | GEOS, snapping 0.005°, 2.2 s | 24 | 0.022° | 22 |

- Where every error is about the same size, as in the parcels, GEOS does as well once its snapping distance is set by hand to the widest gap.
- Where areas are small beside the gaps, as with islands and enclaves, no setting did both: small distances leave spikes, and large ones swallow areas.
- This version has no such distance to choose. It takes the widest gap to close and a rule for overlaps.
- It has been out for a day, and GEOS has decades of use behind it.

## Agents: finding a hidden fault

A finished package of five files with one fault in it, and a complaint in a user's words, such as "in almost all of them the result is fine, but now and then two areas still lie over each other in one spot". All ordinary tests pass and the lints are silent. The agent has to find the fault, repair it and add a test. One fresh agent for each of six faults and each language. Tokens are beyond the 127,550 that an idle agent used.

| Fault | Fixed, Blood and Rust | Lines changed, Blood and Rust | Tokens, Blood | Tokens, Rust |
|---|---:|---:|---:|---:|
| `stale-meeting` | yes, yes | 1 and 1 | 90,172 | 83,585 |
| `one-edge-erased` | yes, yes | 5 and 7 | 85,581 | 62,778 |
| `meeting-too-early` | yes, yes | 3 and 3 | 81,782 | 64,878 |
| `three-is-none` | yes, yes | 9 and 2 | 54,937 | 49,647 |
| `passes-over` | yes, yes | 2 and 2 | 60,506 | 51,783 |
| `endless-walls` | yes, yes | 3 and 2 | 64,182 | 64,851 |
| **Average** | **12 of 12** | | **72,860** | **62,920** |

All 12 broke nothing else (96 of 96 hidden tests), and each agent's own new test catches the fault. Blood took 1.16 times the tokens, the smallest gap of any task so far. The tries stopped after 12, as planned below.

## Agents: a change through several files

[`change/CHANGE.md`](change/CHANGE.md): some areas are locked, and the others have to fit in with them. Three fresh agents in each language.

| | Blood 1 | Blood 2 | Blood 3 | Rust 1 | Rust 2 | Rust 3 |
|---|---:|---:|---:|---:|---:|---:|
| Hidden tests passed, of 105 | 105 | 105 | 105 | 105 | 105 | 105 |
| Questions right, of 10 | 10 | 10 | 10 | 10 | 10 | 10 |
| Compiler stops before the tests first passed | 1 | 1 | 1 | 0 | 0 | 0 |
| Documentation lookups | 14 | 19 | 13 | 0 | 0 | 0 |
| Tokens | 103,580 | 106,450 | 101,676 | 83,504 | 89,132 | 79,999 |

Blood took 1.23 times the tokens.

**The version has changed since.** These 18 tries were made on an earlier one, which shared out gaps by the longest side. Measuring it on 40,000 parcels showed spikes of up to 125 m, so now each part of a gap goes to the border that it stays closest to. The faults and the change are the same, but the hidden tests and question 7 differ a little from what the agents were scored on.

## Build and test times

Middle of 5 tries, on the packages that this part needs.

| Step | Blood, empty cache | Rust, empty cache | Blood, after an edit | Rust, after an edit | Blood, no change | Rust, no change |
|---|---:|---:|---:|---:|---:|---:|
| check | 0.94 s | 0.38 s | 0.05 s | 0.09 s | 0.01 s | 0.02 s |
| test | 2.36 s | 2.48 s | 0.96 s | 1.02 s | 0.70 s | 0.67 s |
| optimized tests | 3.79 s | 3.28 s | 1.60 s | 2.99 s | 0.55 s | 0.23 s |
| lint | 1.05 s | 0.43 s | 0.19 s | 0.14 s | 0.01 s | 0.04 s |

## How it was checked

- [`check.py`](check.py) does the whole method again, slowly and with exact fractions. Its answers are the 76 acceptance tests, and it agrees with Blood and Rust on 5,986 of 5,986 random maps. For 14 more, whether a gap is narrow enough hangs on the last digit of a float, so those weren't compared.
- It also tests what the spec promises on the result itself, and refuses all 42 results that were spoiled on purpose.
- Blood and Rust gave the same result on 80,000 random maps.

## What it can't do

- **Floats.** Coordinates go to a grid of whole numbers first.
- **Heights.** Everything is flat.
- **Know what a gap means.** A shaft or a column in a room is closed when it is narrower than `max_gap`.
- **Indoor maps.** None with an open licence could be fetched from here, so rooms are only covered by made-up ones.

## Run it

```sh
./compare/cover/run.sh                       # speed and the results beside GEOS, about half an hour
python3 compare/cover/cases.py --check       # the acceptance cases before the referee
python3 compare/cover/check.py               # the referee's own proof
python3 compare/cover/tasks.py --hunt        # that every fault can be found, and only by the hidden tests
python3 compare/cover/tasks.py --change      # that the change can be made
python3 compare/ease/times.py cover          # the build and test times
```

## The plan for the agent tries, written before the first one

- **`hunt`:** one hidden fault behind a user's complaint, in a finished package of several files. Six faults, the same in both languages. First one fresh agent for each fault and language, so 12.
- **Main score:** the share of tries that remove the fault and break nothing, by the hidden tests. Languages are compared within each fault.
- **One look.** After the first 12, only the number of perfect tries is read. If it is 11 or more, the task can't separate the languages and stops. Otherwise a second agent for each fault and language follows, and the answer at 24 is final.
- **`change`:** locked areas, a change across several files, with three fresh agents for each language.
- **Also counted:** whether the agent's own new test catches the fault, lines changed, tokens, and questions answered.
