# Atrium Workspace

This is a Blood `0.0.21` workspace (`workspace.blood` lists member packages under `packages/*`).

- Run `blood guide` for syntax/laws, `blood guide std` for typed stdlib signatures, and `blood guide list` for all topics.
- Run `blood check`, `blood test`, and `blood lint` after edits.
- Keep core packages (`transfuse`, `marrow`, `capillary`, `fibrin`) pure Blood with minimal capabilities; keep C-ABI shims cleanly separated.
- Use only synthetic fixtures and public reference values in tests and benchmarks.

## Pick up a job

Jobs that are ready for an agent are in [`.agents/jobs/`](.agents/jobs/README.md). When Daniel names a job id such as `A-2`, read that folder's `README.md` and the job's file before you do anything else, and claim the job the way the README says.
