---
name: diw
description: Use diw to plan tasks, report progress, select ready work and record verified results.
---

# Work with diw

Run the CLI from the project root. Keep the user's `--project`, `--config` or
`--plan` options on every project command. The dashboard can stay offline.
For reports, investigation or a recommendation, use only read commands.
Start or change work only within the user's request.
For dashboard styling, run `diw customize` to see the settings and image
sizes. Saving images selected with **Browse** copies them to `.diw/artwork/`.
Re-read the project version after a settings change.

To inspect dependencies on the dashboard, switch to **Graph**, select
a task and choose **Focus chain**. In directory projects, **Hierarchy**
shows parent relationships separately.

For project documentation, read `project.docs` from the active `diw.toml`
or `.diw/config.toml`. When asked to enable it, set `docs = "docs"` under
`[project]` using the requested project-relative subfolder. Run `diw serve`
as usual and open **Docs** to browse, preview and edit Markdown. Keep task
updates in the roadmap. Document saves check each file's own revision.

## Find the task

1. Run `diw summary --json`. Use the requested ID when given. Otherwise,
   if the response contains `directory`, run `diw next --actor NAME --json`.
   Use a stable, distinct participant name. If `task` is null, report why
   nothing is available. For a single file, run `diw list --ready --json`.
2. Read `diw show ID --json`. Check status, ownership, prerequisites,
   acceptance criteria, steps, previous evidence and local Git changes.
   Preserve other participants' work. Report blockers before starting.

## Implement and verify

Replace ID, NAME and VERSION with real values. Use the latest top-level
`version` on every write. It covers the whole project. On conflict, re-read
the task, check ownership and step numbers and reconcile before retrying.
Never overwrite another participant's claim.

1. Claim a ready directory task with
   `diw start ID --actor NAME --if-version VERSION --json`. Resume your own
   unblocked work in progress without starting it again. For a single file,
   use `diw start ID --if-version VERSION --json`.
2. Track distinct steps with `diw add-step ID "Check the result" --if-version VERSION --json`
   and `diw step ID 1 done --if-version VERSION --json`. Mark only verified
   items. Directory acceptance items use `diw criterion ID 1 done --if-version VERSION --json`.
3. If stuck, record the reason with `diw block ID "Reason" --if-version VERSION --json`.
   After resolution, use `diw unblock ID --if-version VERSION --json` for a
   directory task or `start` for a blocked single-file task.
4. Verify acceptance and record actual results. Replace the example text in
   `diw done ID "Observed result" --changes "Change" --review "Review notes" --questions "None" --if-version VERSION --json`.
   For a directory task needing review, use `diw review ID "Observed result" --changes "Change" --if-version VERSION --json` instead.
5. Re-read the task, review the diff and report its ID, checks and open
   questions. Stop at the requested scope. Commit only when authorized.
   A separate (ID) token in the commit subject links it to the task.

## Maintaining the plan

Search `diw list --all --search "keyword" --json` before adding work. For
directory projects, use `diw create ID "Title" --if-version VERSION --json`
or `diw edit ID --priority P1 --if-version VERSION --json`. Reference only
registered tags. Never import or migrate a project as a side effect of a task edit.

For single-file projects, edit definitions directly in
Markdown only when requested. Preserve IDs and history. Use a phase heading
`## ID — Title` and a task heading `### ID — Title`. Write Status, Priority,
Depends on, Acceptance and Evidence in that order as consecutive bullet lines.
Use todo, P0/P1/P2, none for no dependencies and an em dash for empty evidence.
Keep optional Commits, What changed, Review notes, Open questions and Step
fields in order. Check the dependency graph with `diw list --all --json`
and inspect each changed task with `diw show ID --json`.

After manual edits, imports or merges, run `diw check --json`. On exit code
1, read the paths and messages in `errors` before attempting further edits.
