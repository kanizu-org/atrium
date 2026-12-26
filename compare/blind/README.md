# Right first time: writing without running

In every part so far, all agents got everything right in the end, in both languages. So their final scores can't tell which language leads to fewer mistakes. Here agents wrote the same six parts from the same specs, but could only check and lint. They never ran their code. Then the hidden tests counted what was wrong.

**Nothing was.** All 12 tries passed every hidden test, in both languages. Blood took 2.5 times the tokens.

## Results

Measured on 2026-12-26 with Blood 0.0.23 and Rust 1.100.1. All agents were the same model. Tokens are beyond the 127,550 that an idle agent used. The raw lines are in [`results/`](results/2026-12-26-agents.jsonl).

| Part | Hidden tests passed, Blood and Rust | Rounds stopped by the compiler, Blood and Rust | Lines of code, Blood and Rust | Tokens, Blood | Tokens, Rust | Blood ÷ Rust |
|---|---:|---:|---:|---:|---:|---:|
| Label points | 43 and 43 of 43 | 0 and 0 | 415 and 500 | 73,976 | 33,712 | 2.2 |
| WKB geometry | 73 and 73 of 73 | 0 and 0 | 440 and 465 | 73,657 | 24,340 | 3.0 |
| Shortest paths | 30 and 30 of 30 | 1 and 0 | 331 and 338 | 72,547 | 23,922 | 3.0 |
| STEP text | 38 and 38 of 38 | 1 and 0 | 628 and 566 | 113,239 | 35,170 | 3.2 |
| Points in areas | 25 and 25 of 25 | 0 and 0 | 436 and 473 | 86,704 | 38,322 | 2.3 |
| Triangles | 25 and 25 of 25 | 0 and 0 | 496 and 575 | 110,197 | 58,982 | 1.9 |
| **Average** | | | | **88,387** | **35,741** | **2.5** |

- Agents looked at Blood's documentation 23 to 67 times for each part, and never at Rust's. That is most of the difference in tokens.
- Two Blood agents tried to run their code once, on triangles and STEP text, and were refused.
- The tries stopped after 12, as planned below.

## What it says, and doesn't

- With a careful spec of a few pages, the compiler and a good reading of one's own code are enough for parts of this size, in both languages.
- One try for each part and language would show a large difference in mistakes, not a small one. If Blood code failed in 1 try of 5, six tries in a row would still be right about 1 time in 4.
- The model may have seen the specs' methods many times. Work without a clear spec could end differently.

## The plan, written before the first try

- **Parts:** the six with agent scores: label points, WKB, shortest paths, STEP text, points in areas and triangles.
- **Tries:** four fresh agents for each part and language, so 48. All get the same model and the same words. See [`../ease/blind.md`](../ease/blind.md).
- **Main score:** the share of tries in each language that fail at least one hidden test. Languages are compared within each part, by shuffling the labels within a part.
- **Also counted:** hidden tests failed, rounds in which the compiler stopped the agent, tokens, and how many hidden tests the first version that compiled would have failed.
- **One look.** After 48 tries the main score is read once. If the shuffle gives a chance between 1 in 100 and 1 in 5, four more tries for each part and language are run, and the answer at 96 is final.
- **Too easy?** After the first 12 tries, one for each part and language, only the number of perfect tries is read, not the split between languages. If 10 or more are perfect, this test can't separate the languages, and the rest isn't run.

**Changed since:** the first version that compiled isn't scored. Several Blood agents ran a check on the empty starter first, so that number said nothing.
