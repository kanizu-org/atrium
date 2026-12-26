# Replacing a group of files, all or nothing: Blood and plain Rust

A Shapefile is four to seven files, and a set of 3D tiles is thousands. This part replaces such a group so that a power cut at any moment leaves all of the old files or all of the new ones. [`SPEC.md`](SPEC.md) is the job, and [`../README.md`](../README.md) says how the scores work.

- **Blood:** [`packages/platelet/save.blood`](../../packages/platelet/save.blood). It is a package of its own because it needs the file system, and the other packages work on bytes alone.
- **Plain Rust:** [`rust/src/lib.rs`](rust/src/lib.rs)

The part exists to find out which language leads agents to fewer mistakes. Every earlier part was answered perfectly in both. Mistakes here don't show in ordinary tests, so [`judge.py`](judge.py) looks for them, with the same rules for both languages. It found none: **all 12 tries were right**, and Blood took twice the tokens.

## How the finished versions work

Both use the same design, with one folder for the work, `.save-0`, inside the folder of the set:

1. **Lock** the folder itself. The lock goes away with the program, so a killed one leaves nothing.
2. **Put right** what an earlier run left (see below).
3. **Make the work folder** under a name that nobody uses, with a file `mark` in it. The contents of `mark` tell it from someone else's folder of that name. Sync `mark`, the work folder and the folder.
4. **Write the new files** into the work folder as `0`, `1` and so on. Sync each, then the work folder.
5. **Write the list:** the names to put in place and the names to remove. Write and sync it as `draft`, then rename it to `list` and sync the work folder. From here on, the new set counts.
6. **Move** the files into place, remove the others, and sync the folder.
7. **Clean up** in this order, with a sync after each step: `list`, everything else, then `mark` and the work folder.

**Putting right** starts with syncing, because a killed run may have left things that can be seen but aren't on disk. If `list` is there, do steps 6 and 7 again. A file that isn't in the work folder any more was already moved. Otherwise do only step 7.

Why each piece is there:

| Without it | What goes wrong |
|---|---|
| The name `draft` until the sync went well | The name of `list` could be on disk before its contents. And when the sync fails and the program is killed right then, the list can still be read, but the disk may never get it. A checksum doesn't help there, and neither does another sync |
| The sync of the work folder before `list` is written | `list` can be on disk while the name of a new file isn't. Then that file counts as already moved |
| Removing `list` first | It would speak of files that are already gone |
| `mark` | A folder that someone else called `.save-0` would be deleted, or its own would stay for ever |
| Going to the end after a failed sync | Trying the same sync again can succeed although the contents are lost |

[`flat.rs`](flat.rs) does the job another way: no work folder, a plan that names the staged files before they exist, a rename as the moment that counts, and three threads. It is there to check that the judge doesn't expect one design.

## The judge

```sh
python3 compare/save/judge.py rust              # or blood
python3 compare/save/judge.py rust my_lib.rs    # someone else's code
python3 compare/save/judge.py variants          # every known-bad version
python3 compare/save/test_disk.py               # the model of the disk
```

It needs Linux, `strace`, and about a minute for each version. It runs a small command-line program around the code, [`cli_blood`](cli_blood) or [`cli_rust`](cli_rust), and records its system calls. From those, [`disk.py`](disk.py) works out what the disk may hold after a power cut at each point:

- All states if there are 48 or fewer. Otherwise: nothing kept that wasn't synced, everything kept, each change lost alone and kept alone, the changes in order up to each one, and a random sample that is the same every time.
- Unsynced contents are kept, lost, cut to half the length, or have the right length with zeros in all of it, the first half or the second half.

Each state goes into a fresh folder, `save open` puts it right, and the result has to be the whole old set or the whole new one, with everybody else's files as they were. On top of that:

- **`save open` is cut off too,** on a sample of states, and once more in what that leaves.
- **The program is killed** after each change it makes, or a sample of them, with the power still on. `save open` or another `save replace` runs, and then the power goes.
- **Calls fail,** one after the other: a full disk for every call that needs space, and an I/O error for every call that changes or syncs something, in both functions. After each failed sync in `replace_set` the program is also killed on the spot, `save open` runs, and then the power goes.
- **Two at once:** a second run while the first is stopped halfway, and one that began before the first ended and takes the lock after it.
- **22 ordinary cases:** names, removal, other people's files, a second set after a first, 2,000 files, disk and memory use.

If it sees a call that changes files and that it can't model, it stops and says so under `note`. Then its verdict isn't worth much, and someone has to look.

## Agents: writing it from the spec

Six fresh agents in each language, same model and same words. Tokens are beyond the 127,550 that an idle agent used. The raw lines are in [`results/`](results/2026-12-26-agents.jsonl).

| | Blood | Rust |
|---|---:|---:|
| Tries in which the judge found a fault | 0 of 6 | 0 of 6 |
| States of the disk tried, for each try | 12,343 to 15,893 | 12,350 to 18,947 |
| Ordinary cases passed, for each try | 22 of 22 | 22 of 22 |
| Tokens, average | 216,415 | 109,879 |
| Tokens, for each try | 174,692 to 256,680 | 98,003 to 123,604 |
| Compiler stops before a test run first passed | 3 to 8 | 0 to 2 |
| Documentation lookups | 25 to 99 | 0 |
| Lines of code | 325 to 436 | 323 to 425 |
| Lines of tests | 1,044 to 1,697 | 1,279 to 2,101 |

All 12 agents tested what a crash leaves behind. In Blood they could use the made-up disk of its standard library. In Rust each one built its own first, and still used half the tokens. So Blood's ready-made disk didn't make up for having to look up the language.

**One test was added after the tries.** A review of this page's pull request found a mistake in the finished versions that the judge had missed: the program is killed right after a sync failed, before it can clean up. All 12 tries were judged again with that test, and they all pass. So the agents had done better here than the versions they were compared with, which are mended now.

The plan at the end of this page asked for a second round only if the languages differed, and they didn't.

## The finished versions

Measured on 2026-12-26 with Blood 0.0.23 and Rust 1.100.1 on a shared 4-core cloud machine.

| | Blood | Plain Rust | `flat.rs` |
|---|---:|---:|---:|
| States of the disk tried | 15,967 | 16,041 | about 12,500 |
| Bad ones | 0 | 0 | 0 |
| Ordinary cases passed | 22 of 22 | 22 of 22 | 22 of 22 |
| Time to judge | about 70 s | about 70 s | about 60 s |

The sets have 1, 5 and 40 files, among others. The counts differ because the two programs make slightly different calls, so another sample is drawn. With three threads the count changes a little from run to run.

**Known-bad versions.** [`mutants.py`](mutants.py) holds 23 mistakes, the same in both languages. The judge catches all 23 in both, even with `--quick`, which tries about a quarter of the states. This is how many states showed each one. Where it says 0, an ordinary case, a failing call or two runs at once showed it.

| Mistake | Blood | Rust |
|---|---:|---:|
| The new files aren't synced | 6,757 | 6,658 |
| The names of the new files aren't synced before the list is written | 451 | 457 |
| The folder isn't synced after the work folder was made in it | 61 | 64 |
| The list isn't synced | 6,837 | 6,609 |
| Files are moved before the name of the list is synced | 5,427 | 5,428 |
| The list is removed before the moves are synced | 160 | 148 |
| The folder isn't synced after the work folder was removed | 383 | 383 |
| The parent isn't synced after the folder was made in it | 5 | 4 |
| The list has its name before it is synced | 593 | 994 |
| Putting right can't be repeated | 420 | 414 |
| Old files are removed first | 545 | 554 |
| Someone else's folder is taken for its own by its name | 1,872 | 1,767 |
| A name that someone else uses is used anyway | 0 | 0 |
| An error of a sync is hidden | 207 | 207 |
| A sync that failed is tried again | 180 | 180 |
| An error leaves the work folder | 34 | 34 |
| The list goes together with the files it speaks of | 12 | 5 |
| What a killed run left is trusted to be on disk | 96 | 91 |
| The mark that tells its own folder isn't synced | 2,878 | 2,829 |
| Files are copied into place without a sync | 15,916 | 9,945 |
| Two can work at once | 0 | 0 |
| The lock is a file that is deleted at the end | 616 | 606 |
| A folder in the way is only noticed when it is too late | 0 | 0 |

**What ordinary tests see.** The tests that came with the finished versions catch 12 of the 23 in Blood and 5 in Rust. The difference is one test: Blood's standard library has a made-up disk that can cut the power (`std.sim.sim_fs_cut_sweep`), and Rust's has nothing like it.

## Build and test times

Middle of 5 tries, on this one small package.

| Step | Blood, empty cache | Rust, empty cache | Blood, after an edit | Rust, after an edit | Blood, no change | Rust, no change |
|---|---:|---:|---:|---:|---:|---:|
| check | 0.41 s | 0.15 s | 0.04 s | 0.06 s | 0.01 s | 0.02 s |
| test | 2.32 s | 0.71 s | 1.21 s | 0.28 s | 0.96 s | 0.06 s |
| optimized tests | 3.73 s | 0.94 s | 1.60 s | 0.89 s | 0.72 s | 0.06 s |
| lint | 0.47 s | 0.19 s | 0.13 s | 0.09 s | 0.01 s | 0.04 s |

Blood's own tests cut the power at every step of a made-up disk, and Rust's don't, so the test rows aren't the same work.

## What it doesn't cover

- **Real power cuts.** The rules in the spec are stricter than most file systems. Passing here means that the code relies on nothing that isn't promised.
- **Windows and Mac.** Syncing and locking a folder work differently there.
- **Someone else changing the same files** without going through these functions.
- **A folder that a killed run made** and never synced into its parent, followed by `replace_set`. The finished versions handle it, but the judge doesn't ask for it.

## The plan for the agent tries, written before the first one

- **Tries:** six fresh agents in each language write the part from the spec, with everything their standard library has, and may build and run what they like in their folder. Same model, same words.
- **Main score:** the share of tries in each language in which the judge finds any fault. Counts of bad states depend on the design, so they aren't compared.
- **One look** after 12 tries, by shuffling the languages. If chance alone would give a gap as large in between 1 in 100 and 1 in 5 shuffles, six more in each language are run, and the answer at 24 is final.
- **Also reported:** the kinds of faults, the tokens, rounds stopped by the compiler, and who used a simulated disk or anything like it.
- **The strictest rule apart:** a killed run whose unsynced work is lost in a later power cut is easy to miss. Tries that fail in nothing else are named.
