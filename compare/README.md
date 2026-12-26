# Scoring Atrium's parts

Atrium is partly a question: is Blood a good language for GIS and BIM code that agents write? This page says how a part is scored, so that every part is scored the same way, whoever builds it.

Each part is scored in up to three versions:

| Version | What it is | What it tells you |
|---|---|---|
| **Blood** | The Atrium package | |
| **Plain Rust** | The same written spec, with Rust's standard library only | The language. Same job, same method, same tests |
| **Kanizu** | [Kanizu](https://github.com/kanizu-org/kanizu)'s own code for the job, compiled unchanged from a fixed commit | Whether the part is any use beside real code |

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

## All parts side by side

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

**Where Blood keeps up.** Of the 57 jobs timed, 20 were faster in Blood and 51 took at most a quarter longer than in Rust. It is ahead where a job makes many small texts and lists, such as reading STEP, and level where memory sets the pace, such as indexes, networks and threads.

**Where it falls behind.** Long loops over floats: conversion between coordinate systems, and label points in polygons with hundreds of corners or more. The first versions were also less even. Before tuning, single jobs took up to 2.5 times (boxes), 4.1 times (label points) and 2.0 times (triangles) as long. Three causes explain most of that, and each was a small thing to fix once found: `.min` and `.max` on floats, sorting with a comparison of floats, and a list of small structs that is filled and emptied all the time. The same code cost Rust far less or nothing.

**How agents did.** All 78 tries were right, and nearly all of their tests caught every planted bug. What differs is the way there. Writing a part in Blood took about twice the tokens, with 12 to 40 looks at the documentation where Rust had none, and more stops by the compiler. Changing code that is already there cost 1.1 to 1.5 times as much. In three parts the agents' own tests found faults in the versions that were written first for this repository.

**What this can't tell yet.**

- **Which language leads to fewer mistakes.** Nobody has made one that got through, so the parts are too small or too well specified to show it.
- **Large code.** Every part is one file of a few hundred lines. Nothing here shows how either language does with many packages, many people or years of changes.
- **Other models, and later ones.** Models know Rust well and Blood hardly at all. The gap in tokens may be mostly that.
- **Real data and other machines.** Nearly all data is made up, and all timing was on Linux on Intel processors. No Windows, Mac, phone or browser.
- **Kanizu.** Only label points, WKB and shortest paths have code in Kanizu that could be timed.

## What gets scored

Counted scores come out of a script. Judged ones are someone's opinion and are marked so.

| | Score | How | Kind |
|---|---|---|---|
| **Results** | Acceptance cases passed | The same cases in both languages, checked against an independent library | Counted |
| **Speed** | Time per item, on one thread unless the part is about more | `run.sh`: same input, versions take turns, fastest of 15 | Counted |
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

1. Write `compare/PART/SPEC.md` and `part.json` ([`label/`](label/) is the pattern). In `part.json`, `leave_out` names files of the same package that have nothing to do with the part, and `words` fills `{name}` in the pages for the change.
2. Write the acceptance cases and check them against an independent library.
3. Write both versions. Plant 10 or more small bugs, the same in both, in `mutants.py`. The acceptance cases must catch all of them.
4. Write `starter/`, and `change/` with a change, questions and their answers.
5. Run the speed and build scores with nothing else running:

   ```sh
   ./compare/PART/run.sh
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
