---
name: track-release-tasks
description: Use the diw release tracker to report progress, find ready work, inspect an existing task, or update its status, evidence and result while implementing a release task.
---

# Track Release Tasks

Run `cargo tracker` from the repository root. The CLI reads `diw.toml` when present and defaults to `ROADMAP.md`. Keep any `--config PATH` and `--plan PATH` overrides consistent across commands. For a standalone binary, replace `cargo tracker` with `diw`. For progress reports, planning and investigation, use only read commands.

With the standalone executable, `diw agent` prints the bundled workflow
without reading the project. Task commands work while the dashboard is
offline. When asked to show the dashboard, run `diw serve` and share the
URL it prints. The port can change if 8787 is busy.
For a visual dependency review, select **Graph**, select a task and choose
**Focus chain**. The chain can include tasks outside the current filters.
Use **Open task** or select a row in **List** for the same task editor.
Choose **Status** beside **Priority** above the description.
In directory projects, use the chain icon above **Description** to find dependencies
by ID or title. **Done** closes the picker. Property and checklist edits
remain pending until **Save changes**. Review dependencies
and verification before saving a status change with those edits.

For dashboard customization, run `diw customize` for artwork sizes and
configuration examples. Saving files selected with **Browse** copies them
to `.diw/artwork/`. A settings save can change the project revision.
Read the current version before the next task edit.

For documentation, check `project.docs` in the active `diw.toml` or
`.diw/config.toml`. Set `docs = "docs"` under `[project]` when asked to
enable that project-relative folder. Start the dashboard with `diw serve`
as usual. **Docs** supports navigation, Markdown previews and file edits.
Document revisions are independent of task updates.

## Directory projects

Run `cargo tracker check --json` after imports, manual edits or merges.
On exit code 1, inspect `errors` for file paths and reasons before editing.

For `directory.schemaVersion = 1` in summary JSON, keep the same `--project PATH`
when selecting another root. Use `next --actor NAME --json` to recommend work,
then `start ID --actor NAME --if-version VERSION --json` to claim it. Review
`task.details` for manual blocks, dependencies, tags and acceptance items.
Use `unblock ID` to clear a manual blocker and `criterion ID NUMBER done` to
record a verified criterion. Use the latest `--if-version` for every write.

Use `review ID "Evidence" --changes "Result"` to request review, `return ID "Feedback"`
for changes or `accept ID` to approve verified work. Direct completion uses
the `done` command below. See [the workflow](../../../docs/workflow.md).
The single-file rules below describe phases and the legacy blocked status.

## Find the relevant work

| Question | Command |
| --- | --- |
| How far along is the release? | `cargo tracker summary --json` |
| Which tasks can start? | `cargo tracker list --ready --json` |
| Which critical tasks can start? | `cargo tracker list --ready --priority P0 --json` |
| Which tasks have an explicit impediment? | `cargo tracker list --status blocked --json` |
| Does a task already exist? | `cargo tracker list --all --search "keyword" --json` |
| What must be verified? | `cargo tracker show ID --json` |

Use the requested ID when supplied. Search matches IDs, task and step titles and commit hash prefixes. Default lists cover the release. All phases count unless listed in `release.exclude_phases`. Use `--phase ID` to select one or `--all` for the whole plan. Use `list --blockers --json` to find unfinished tasks in the configured blocking priorities (P0 by default).

## Update an existing task

Check the working tree and relevant Git history before starting a new task. Preserve unrelated edits. Commit only when authorized. A task marked `done` may still have uncommitted changes.

Read `task.acceptance`, `task.evidence`, `task.result` and `dependencies` from `show`. Replace ID with the actual task ID and VERSION with the latest top-level `version`. It covers the whole document. Run only the transition that matches the current work.

| Action | Command |
| --- | --- |
| Start implementation or resume after resolving a blocker | `cargo tracker start ID --if-version VERSION --json` |
| Record a concrete impediment | `cargo tracker block ID "Reason and required action" --if-version VERSION --json` |
| Close after the acceptance checks pass | `cargo tracker done ID "Check and observed result" --changes "Outcome and reason" --review "What to inspect" --questions "Open decisions" --if-version VERSION --json` |
| Return work to the queue | `cargo tracker reopen ID --if-version VERSION --json` |

Use one line of actual English evidence. Blocking and completion append to prior notes. Start and completion require all dependencies to be done. If another agent has started the task, preserve its status. When continuing your own work, skip a second start.

On a nonzero exit, inspect stderr. After a conflict, read the task again and reconcile changes before retrying. Never bypass a conflict by overwriting Markdown. Verify the returned task and review `git diff -- ROADMAP.md` (substitute the selected path). Report IDs, checks and remaining impediments. For new tasks or dependency changes, use [Maintain Release Plan](../maintain-release-plan/SKILL.md).

## Track individual steps

Inspect `task.steps` and `task.progress` before starting. For work with several distinct actions, add any missing steps with `cargo tracker add-step ID "First action" "Second action" --if-version VERSION --json`. Keep titles short and avoid duplicating existing steps.

Use `cargo tracker step ID NUMBER STATUS --if-version VERSION --json` as work progresses. Number steps from 1 in the order returned by `show`. After a conflict, verify the title and position again before retrying. Use only `todo` (unchecked) and `done` (checked). Leave unfinished steps unchecked. If an impediment blocks the task, block the parent with a reason.

Only completed steps contribute to the task percentage. Step updates preserve the parent status. Even at 100%, run the acceptance checks and record the result before closing the task. Reopening retains earlier steps. Reset only the steps that need more work.

## Write the task result

Every agent must provide a brief description for reviewers when completing a task. Write one English line per field. Replace all example text with actual findings.

- Use `--changes` to explain what changed and why it matters to users or maintainers.
- Use `--review` to identify specific behavior, files or trade-offs worth checking, including limitations and untested cases. Write `None` if there is nothing to flag.
- Use `--questions` to state unresolved questions for the owner. Write `None` if there are none. If a decision prevents acceptance, use `block` and explain what is needed.

Keep checks and observed outcomes in Evidence. When completing reopened work, refresh the entire result to cover the final state. Verify `task.result.changes`, `task.result.review` and `task.result.questions` in the response. Include any open questions in the report to the owner.

## Associate Git commits

When authorized to commit, put each relevant ID in a separate subject token such as `(SIM-001)` or `[SIM-001]`. Verify `task.commits` with `cargo tracker show ID --json`. Automatic links follow local HEAD history and require no additional roadmap edit.

For older work, inspect `git show HASH` first. Use `cargo tracker link ID HASH1 HASH2 --if-version VERSION --json` with one or more verified hashes. To correct a manual link, use `cargo tracker unlink ID HASH --if-version VERSION --json`. Use at least seven hex digits. These commands edit manual links in the plan without changing Git or the status. Keep automatic links intact. Report the task ID and corresponding hashes.
