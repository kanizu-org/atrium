# Atrium Workspace

This is a Blood `0.0.23` workspace (`workspace.blood` lists member packages under `packages/*`).

- Run `blood guide` for syntax/laws, `blood guide std` for typed stdlib signatures, and `blood guide list` for all topics.
- Run `blood check`, `blood test`, and `blood lint` after edits.
- Keep core packages (`transfuse`, `marrow`, `capillary`, `fibrin`) pure Blood with minimal capabilities; keep C-ABI shims cleanly separated.
- Use only synthetic fixtures and public reference values in tests and benchmarks. A comparison may also download a real map with an open licence. Never check in the map or anything cut from it, pin its version, and name its source and licence where it is used.

## Who Atrium is for

Atrium is for GIS and BIM users in general, in any country. [Kanizu](https://github.com/kanizu-org/kanizu) is one of its users, not its specification. When you choose an API, a default or a job:

- **Build the general case first.** Take the values the standard leaves open, such as ellipsoid, origin, scale, code page or tolerance, as parameters. A country's or an app's rules are a preset on top.
- **Keep presets apart.** Put a country's tables and rules in a file of their own, named after the standard. General code never calls them.
- **Don't assume a place.** No default country, datum, zone, unit, encoding or language. If no neutral default exists, make the caller choose.
- **Say what goes in and out.** Each public function's doc comment gives units, axis order, angle direction and datum.
- **Use open standards and their names** (EPSG, OGC, ISO, IFC). Support for one vendor's or one country's format goes beside the open one, not in place of it.
- **Test beyond one place.** General geodesy code needs cases from more than one country and from both hemispheres. General BIM code needs more than one building type and more than one length unit.
- **Keep Kanizu out of `packages/`.** Comparisons with it go in `compare/`, scored as [`compare/README.md`](compare/README.md) says. What only Kanizu needs belongs in Kanizu.

If the general form would cost a lot more work or speed than the narrow one, stop and ask Daniel.

## Pick up a job

Jobs that are ready for an agent are in [`.agents/jobs/`](.agents/jobs/README.md). When Daniel names a job id such as `A-2`, read that folder's `README.md` and the job's file before you do anything else, and claim the job the way the README says.

In Codex cloud, follow [In Codex cloud](.agents/jobs/README.md#in-codex-cloud) in that README, and take only jobs that say `status: codex`.
