---
name: diw
description: Inspect and update Markdown roadmap tasks with the diw CLI.
---

# Work with diw

Run commands in the project directory. Keep the same --project, --config or --plan
options throughout a task if the user selected a custom file. Use read commands
only for progress reports and investigation.

After manual edits, imports or merges, run `diw check --json`. On exit code
1, read the paths and messages in `errors` before attempting further edits.

1. Run `diw summary --json` and `diw list --ready --json`.
   Inspect deferred work with `diw list --all --json`. A release blocker
   may be ready for work. Read the project's configured release rules.
2. Run `diw show ID --json`. Check acceptance, dependencies, status,
   previous evidence and Git changes before editing. Leave other people's work intact.
3. Use the latest top-level version on every write. If JSON contains
   `directory`, use `diw next --actor NAME --json` for a recommendation and
   `diw start ID --actor NAME --if-version VERSION --json` to claim work.
   Use `diw unblock ID` to remove a manual blocker. For single-file work,
   start with `diw start ID --if-version VERSION --json`.
4. Add steps with `diw add-step ID "Check the result" --if-version VERSION --json`.
   Finish step 1 with `diw step ID 1 done --if-version VERSION --json`.
   For an impediment use `diw block ID "Reason" --if-version VERSION --json`.
5. Verify the acceptance criteria. Record real results in place of the examples
   in `diw done ID "Observed result" --changes "Change" --review "Review notes" --questions "None" --if-version VERSION --json`.
   Re-read the result and review the diff. Commit only when authorized.
   Use a separate (ID) token in a commit subject to associate it automatically.

A version covers the whole roadmap and its settings. On conflict read again,
check the task and step numbers, then reconcile changes. Never overwrite a
conflict. Reopening retains earlier evidence.

## Maintaining the plan

For directory projects, use `diw create ID "Title"` and `diw edit ID --priority P1`
with the current `--if-version`. Reference only registered tags. Never import
or migrate a project as a side effect of a task edit.

For single-file projects, search existing tasks before adding new work. Edit definitions directly in
Markdown only when requested. Preserve IDs and history. Use a phase heading
`## ID — Title` and a task heading `### ID — Title`. Write Status, Priority,
Depends on, Acceptance and Evidence in that order as consecutive bullet lines.
Use todo, P0/P1/P2, none for no dependencies and an em dash for empty evidence.
Keep optional Commits, What changed, Review notes, Open questions and Step
fields in order. Check the dependency graph with `diw list --all --json`
and inspect each changed task with `diw show ID --json`.
