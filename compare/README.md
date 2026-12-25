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
