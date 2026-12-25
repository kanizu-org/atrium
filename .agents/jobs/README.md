# Jobs for coding agents

Each file in this folder is one job for one agent. Daniel starts an agent on a job by its id and merges the result. The job files on `main` are the list. To see it:

```sh
grep -H -E '^(title|status|waits_on):' .agents/jobs/A-*.md
```

This repository is public. Job files, commits and PRs hold only what public code and documents already show, and test data is made up.

## Status

| `status` | Meaning |
|---|---|
| `open` | Ready to start, unless its branch exists (see below). |
| `waiting` | Not yet. `waits_on` names the jobs that come first. It's ready once those say `done` on `main`. |
| `claimed` | An agent is working on it. |
| `done` | Set in the job's own PR, so `main` says done once Daniel merges. |

## Do a job

1. **Read** the job file on the latest `origin/main`. Start only if it says `open`, or `waiting` with every job in `waits_on` done.
2. **Check that it is free.** Any output means another agent has it, so stop and tell Daniel:

   ```sh
   git ls-remote --heads origin agent/A-2
   ```

3. **Claim it before you work.** In the job file, set `status: claimed` and `agent:` to your tool and the UTC time. Commit only that, and push without force:

   ```sh
   git fetch origin main
   git switch -c agent/A-2 origin/main
   # edit .agents/jobs/A-2-*.md, then:
   git commit -am "A-2: claim"
   git push origin HEAD:refs/heads/agent/A-2
   ```

   If GitHub rejects the push because the branch exists, another agent claimed the job first. Stop and tell Daniel.
4. **Work on that branch only**, inside the job's scope. Don't edit files that are held (below).
5. **Run the job's checks.** If you can't run one, name it and say why.
6. **Finish.** Set `status: done`, push, and open one PR against `main` titled `A-2: <title>`. Say what changed, which checks you ran with their results, and what you couldn't check.
7. **Stop there.** Another agent reviews the PR, and Daniel merges it. Push review fixes to the same branch.

The branch is the claim because a status changed on an unmerged branch doesn't show on `main`, while a branch name shows to everyone at once. To free an abandoned job, Daniel deletes its branch.

If you can't push or open a PR, commit on your local branch and tell Daniel. The job isn't claimed until the branch is on GitHub. Don't use a fork or another branch name.

## Rules for these jobs

- [`AGENTS.md`](../../AGENTS.md) applies.
- **Atrium is for GIS and BIM users in general.** Follow [Who Atrium is for](../../AGENTS.md#who-atrium-is-for) when a job leaves you a choice. If the job itself is narrower than that, say so in the PR.
- **Blood is new and changes often.** Use the version pinned in `workspace.blood`, and read `blood guide` for that version instead of relying on what you remember. A job may install the pinned Blood in the agent's own cloud workspace. It never changes the pin.
- **If Blood itself looks wrong** (a crash, a refused valid program, a different answer in `--release`), cut it down to a small example and put it in the PR. Don't report it upstream; that's for Daniel to decide.
- **Kanizu is a reference, not a source.** Read [Kanizu](https://github.com/kanizu-org/kanizu) to see what it does. Write Atrium's code from the published formulas, and don't copy Kanizu's code in. What Kanizu needs is one use case, not the limit of a job.
- A job never covers merging, force-pushing, releasing, changing repository settings or adding a dependency that the job doesn't name.

## Held by other work

Nothing right now.

## Add a job

Copy [`TEMPLATE.md`](TEMPLATE.md) to `A-<next number>-<short-name>.md`. Check every claim against the current code first. Say who besides Kanizu would use the result. If nobody would, the work belongs in Kanizu.
