# Scoring Atrium's parts

Atrium is partly a question: is Blood a good language for GIS and BIM code that agents write? This page says how a part is scored, so that every part is scored the same way, whoever builds it.

Each part is scored in up to three versions:

| Version | What it is | What it tells you |
|---|---|---|
| **Blood** | The Atrium package | |
| **Plain Rust** | The same written spec, with Rust's standard library only | The language. Same job, same method, same tests |
| **Kanizu** | [Kanizu](https://github.com/kanizu-org/kanizu)'s own code for the job, compiled unchanged from a fixed commit | Whether the part is any use beside real code |

A part can also stand beside a library that many people use, such as GEOS.

Kanizu is compared on results, speed and size only. Its code is older, does more and leans on large libraries, so timing its build or counting its lines beside a small package would say nothing about Blood. Plain Rust carries the ease-of-use scores.

## Parts so far

| Part | Job for a GIS or BIM user | Scores |
|---|---|---|
| `transfuse` plane zones | Latitude and longitude to map metres and back | [`plane/`](plane/README.md), from before this page: no counted ease-of-use scores |
| `marrow` label points | Where a label, room tag or pin fits in a polygon | [`label/`](label/README.md) |
| `marrow` points in areas | Which parcel, room or district holds each point, on several threads | [`join/`](join/README.md) |
| `plasma` WKB geometry | Read and write OGC ISO WKB and PostGIS EWKB geometry | [`wkb/`](wkb/README.md) |
| `plasma` STEP text | Read the text format of IFC into records, with any mistake located to the byte | [`step/`](step/README.md) |
| `capillary` shortest paths | Shortest paths, nearest targets and closed links in a weighted network | [`route/`](route/README.md) |
| `fibrin` triangles | Cut a floor slab, roof or lake with holes into triangles | [`mesh/`](mesh/README.md) |
| `marrow` areas that fit together | Close narrow gaps and settle overlaps between parcels, zones or rooms | [`cover/`](cover/README.md), with GEOS beside it |
| `platelet` safe saving | Replace a group of files, such as a Shapefile, so that a crash can't leave half of it | [`save/`](save/README.md) |
| `transfuse` lengths on a sphere | Great-circle length of tracks and network links, for any radius | [`distance/`](distance/README.md), speed and results only |

[`blind/`](blind/README.md) is a test of its own: agents write the first six parts again without ever running their code.

## All parts side by side

This table preserves the December 2026 scores. Its counts include small timing differences and predate the distance comparison. For new measurements, use the [workloads, seeds and reporting rules](WORKLOADS.md).

How Blood compares with plain Rust. 1 means the same, and below 1 means that Blood takes less. The speeds were measured again for this table on 2026-12-26, all on one shared 4-core cloud machine (Intel Xeon at 2.30 GHz) with Blood 0.0.23 and Rust 1.100.1. Each is the middle of three whole runs, from the best job of the part to the worst.

| Part | Time | Library size | Tokens to write it | Tokens to change it | Compiler stops while writing, Blood and Rust | Agents right |
|---|---:|---:|---:|---:|---:|---:|
| Plane zones | 1.29–1.37 | 0.27 | not scored | not scored | not scored | not scored |
| Label points | 1.04–1.87 | 0.36 | 1.7 | 1.1 | 3, 3, 3 and 0, 0, 0 | 12 of 12 |
| WKB geometry | 0.85–1.21 | 0.42 | not recorded | not recorded | 0, 2, 2 and 0, 1, 0 | 12 of 12 |
| Shortest paths | 0.66–1.28 | 0.37 | not recorded | not recorded | 1, 0, 1 and 1, 0, 0 | 12 of 12 |
| STEP text | 0.75–0.96 | 0.54 | 2.2 | 1.1 | 6, 3, 3 and 0, 0, 0 | 12 of 12 |
| Points in areas | 0.86–1.06 | 1.29 | 2.4 | 1.4 | 7, 1, 7 and 0, 2, 0 | 12 of 12 |
| Triangles | 1.06–1.14 | 0.41 | 1.7 | 1.5 | 2, 6, 1 and 1, 1, 0 | 18 of 18 |
| Areas that fit together | 1.06–1.21 | 0.64 (program) | not scored | 1.2 | not scored | 18 of 18 |
| Safe saving | not timed | not measured | 2.0 | not scored | 7, 3, 5, 5, 8, 7 and 2, 1, 2, 0, 1, 1 | 12 of 12 |

The last two rows were measured later the same day, on a machine at 2.10 GHz.

**Where Blood keeps up.** Of the 57 jobs timed in the first seven parts, 20 were faster in Blood and 51 took at most a quarter longer than in Rust. It is ahead where a job makes many small texts and lists, such as reading STEP, and level where memory sets the pace, such as indexes, networks and threads.

**Where it falls behind.** Long loops over floats: conversion between coordinate systems, and label points in polygons with hundreds of corners or more. The first versions were also less even. Before tuning, single jobs took up to 2.5 times (boxes), 4.1 times (label points) and 2.0 times (triangles) as long. Three causes explain most of that, and each was a small thing to fix once found: `.min` and `.max` on floats, sorting with a comparison of floats, and a list of small structs that is filled and emptied all the time. The same code cost Rust far less or nothing.

**How agents did.** All 120 tries were right. In 42 of them the task was made harder on purpose:

| Harder task | Tries | Right | Tokens, Blood ÷ Rust |
|---|---:|---:|---:|
| [Write six parts without ever running the code](blind/README.md) | 12 | 12 | 2.5 |
| [Save files so that a power cut can't break them](save/README.md), judged in about 12,000 made-up power cuts or more for each try | 12 | 12 | 2.0 |
| [Find a hidden fault in five files](cover/README.md) from a user's complaint | 12 | 12 | 1.2 |
| [Make a change that runs through five files](cover/README.md) | 6 | 6 | 1.2 |

So nothing here shows that this model makes more mistakes in one of the two that get through. What differs is the way there. Writing a part in Blood took about twice the tokens, with 12 to 99 looks at the documentation where Rust had none, and more stops by the compiler. Changing or repairing code that is already there cost 1.1 to 1.5 times as much. Nearly all of the agents' own tests caught every planted bug. In four parts the agents' own tests found faults in the versions that were written first for this repository.

**What this can't tell yet.**

- **A small difference in mistakes.** Nobody has made one that got through, and each harder task had only 3 to 6 tries in each language. A difference of one try in ten could still be there. All tasks had a careful spec, too.
- **Large code.** The largest part has five files and about 1,400 lines. Nothing here shows how either language does with many packages, many people or years of changes.
- **Other models, and later ones.** Models know Rust well and Blood hardly at all. The gap in tokens may be mostly that.
- **Real data and other machines.** Only areas that fit together were tried on real maps, and all timing was on Linux on Intel processors. No Windows, Mac, phone or browser.
- **Kanizu.** Only label points, WKB and shortest paths have code in Kanizu that could be timed. Their `run.sh` need access to its repository.

## What gets scored

Counted scores come out of a script. Judged ones are someone's opinion and are marked so.

| | Score | How | Kind |
|---|---|---|---|
| **Results** | Acceptance cases passed | The same cases in both languages, checked against an independent library | Counted |
| **Speed** | Time per item, on one thread unless the part is about more | Same input, [median and range over three runs](WORKLOADS.md) of `run.sh` | Counted |
| **Size** | Stripped shared library | `run.sh` | Counted |
| **Code** | Hidden cases passed, times the compiler stopped the agent before its tests first passed, tokens, tool calls, lines of code | `ease/trial.py`, task `write`: a fresh agent writes the part from the spec | Counted |
| **Build** | Seconds to check and lint, with an empty cache and after an edit | `ease/times.py` | Counted |
| **Test** | Seconds to run the tests, and how many planted bugs the agent's own tests catch | `ease/times.py` and `ease/trial.py` | Counted |
| **Understand** | Questions answered right from reading alone, then hidden cases passed on a change to code the agent has never seen, with its tokens and tool calls | `ease/trial.py`, task `change` | Counted. Choosing the questions is a judgement |
| **Notes** | What got in the way | Written by whoever built the part | Judged |

## Keeping it fair

- **One spec.** `SPEC.md` is written before either version and names the method. Both versions get the same tests and the same planted bugs.
- **Both written plainly, then one round of tuning each.** Say what the tuning was and give the numbers from before it.
- **Same checks on.** Blood keeps overflow checks in release builds, so Rust gets `overflow-checks = true`, and both build for the same CPU.
- **Same agent, same words.** Both languages use the same model, prompt and files. Only the language's name, file names, commands and one line of help differ. Agents never see the finished code, the hidden cases or each other.
- **Three or more tries per language.** One try says little. Give every try, not only the average.
- **Models know Rust well and Blood hardly at all.** This can't be evened out, and it is part of the answer to "how easy is it for agents today?". It is not an answer to "how good is the language?". So Blood agents may read `blood guide`, those lookups are counted, and the `change` task, where the code is already there to learn from, is reported apart from `write`.
- **Don't add the scores up.** There is no fair exchange rate between a second and a token.

## Score a new part

1. Write `compare/PART/SPEC.md` and `part.json` ([`label/`](label/) is the pattern). In `part.json`, `keep` names the files of a shared package that belong to the part, and `words` fills `{name}` in the pages for the change.
2. Write the acceptance cases and check them against an independent library. If ordinary tests can't show the mistakes, write a program that looks for them, name it as `judge` in `part.json`, and leave `acceptance` out. `ease/trial.py` runs it with the language and the code, and says what it has to print ([`save/`](save/) is the pattern).
3. Write both versions. Plant 10 or more small bugs, the same in both, in `mutants.py`. The acceptance cases must catch all of them.
4. Write `starter/`, and `change/` with a change, questions and their answers.
   A part can also have the task `hunt`: find a fault from a user's complaint. Its faults are in `hunt/faults.py`, and `trial.py new PART hunt LANGUAGE FOLDER --fault NAME` plants one. A part of several files lists them in `source`, and the packages it depends on in `needs`. [`cover/`](cover/) is the pattern for both.
5. Document the input distribution and seed in [WORKLOADS.md](WORKLOADS.md). Keep timing details separate from the `SPEC.md` that agents get in the writing trials. Run speed and build scores with nothing else running. Save each speed log separately.

   ```sh
   ./compare/PART/run.sh > speed-1.txt
   ./compare/PART/run.sh > speed-2.txt
   ./compare/PART/run.sh > speed-3.txt
   python3 compare/ease/times.py PART
   ```

6. Set up the agent tries outside this repository:

   ```sh
   python3 compare/ease/trial.py new PART write blood /tmp/tries/write-blood-1
   ```

   Start a fresh agent with only this: "Your working folder is FOLDER. Read TASK.md there and do what it says. Work only in that folder." When all are done:

   ```sh
   python3 compare/ease/trial.py score /tmp/tries/*
   ```

   Tokens and tool calls come from the agent's own app. Take away the tokens an agent uses to reply "done" to an empty task, because some apps load a lot before the work starts.
7. Put the scores in `compare/PART/README.md` with the date, versions and machine, and the raw lines in `compare/PART/results/`.
