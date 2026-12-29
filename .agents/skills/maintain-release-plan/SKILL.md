---
name: maintain-release-plan
description: Maintain a diw roadmap when adding, splitting or reprioritizing tasks, changing acceptance criteria or dependencies, or checking the roadmap for structural errors.
---

# Maintain Release Plan

Read the configured roadmap (default `ROADMAP.md`) and run commands from the repository root. For status and evidence alone, use [Track Release Tasks](../track-release-tasks/SKILL.md). Keep reviews read-only unless the user requested changes.

For projects using the standalone executable, run `diw agent` to read
the bundled planning instructions. Keep the project's existing selectors
and check for matching tasks before creating new ones.

Keep the roadmap separate from [project documentation](../../../docs/documentation.md).
The optional `docs` key under `[project]` in `diw.toml` or `.diw/config.toml`
selects a project-relative Markdown folder. Preserve this setting when
editing configuration. Run `diw serve` as usual and open **Docs**.

To inspect structure visually, open **Graph** in the dashboard. Follow
prerequisites in **Dependencies** and directory subtasks in **Hierarchy**.
Tasks stay in their own lanes even when a relationship crosses groups.

## Directory projects

Run `cargo tracker check --json` after imports, manual edits or merges.
On exit code 1, inspect `errors` for file paths and reasons before editing.

Check `cargo tracker summary --json` for a `directory` object. Keep the same
`--project PATH` throughout the task when selecting a different directory
root. Use `--plan` or `--config` for an explicit single-file project.

For schema 1, use `create ID "Title"` or `edit ID` with `--if-version VERSION`
and the current revision. Inspect the complete task before replacing tags or
dependencies. Keep one task per file and reference existing group, release and
tag IDs. Validate the result with `check --json`. Follow
[the storage guide](../../../docs/storage.md) for directory fields. Never
import a roadmap or modify schema metadata while editing tasks.

In the dashboard, [New task](../../../docs/graph.md#create-a-task) saves
the description, acceptance criteria, dependencies, steps and notes together.
Check the selected group before creating the task. New tasks start in **To do**.

The phase and field rules below apply to single-file projects.

## Choose the task and phase

- Search across the whole plan with `cargo tracker list --all --search "keyword" --json`. Search covers task and step titles and IDs. Inspect similar tasks with `cargo tracker show ID --json` and check for references to their IDs in the document.
- Reuse a matching task. For distinct work, use the next unused ID in the relevant series. Preserve existing IDs, statuses, acceptance history and evidence. When splitting work, check which follow-up tasks need each new prerequisite.
- Read the release rules from `cargo tracker summary --json`. All phases count unless explicitly excluded. P0, P1 and P2 work in any phase. Preserve the configured scope and blocking priorities. Use the same `--plan` and `--config` overrides throughout. With a standalone binary, replace `cargo tracker` with `diw`.

## Edit and verify

Check the working tree and relevant Git history before editing. Preserve unrelated changes and commit only when authorized.

Re-read the relevant section immediately before a targeted edit. Structural edits go directly into Markdown. Avoid concurrent status writes while editing. Use the existing phase headings, the literal em dash in task headings and five required single-line fields in the order shown. Preserve the optional `- Commits:` line immediately after Evidence. It holds comma-separated full Git hashes. Use the tracker CLI for manual links. Commits discovered from Git subjects need no Markdown entry. Substitute a real ID, title, priority, prerequisites and observable acceptance check.

```markdown
### CLI-003 — Verify the CLI after a dashboard restart

- Status: todo
- Priority: P1
- Depends on: CLI-001, CLI-002
- Acceptance: The restarted dashboard displays a task edit saved by the CLI.
- Evidence: —
- Step: todo — Stop the dashboard and edit a task from the CLI.
- Step: todo — Restart the dashboard and compare both revisions.
```

Preserve the three result lines `- What changed:`, `- Review notes:` and `- Open questions:` in that order after Evidence and any Commits line. New tasks start without them. Older completed tasks may lack a result. Follow [Track Release Tasks](../track-release-tasks/SKILL.md#write-the-task-result) to record the result on completion.

Use steps for actions that share one acceptance check and result. Keep optional `- Step: status — title` lines consecutive at the end of the task after any result. Steps accept only `todo` and `done`. Preserve their order and statuses on other edits. Follow [Track Release Tasks](../track-release-tasks/SKILL.md#track-individual-steps) for updates. Use separate tasks when work needs independent dependencies or acceptance criteria.

Use `none` for an empty dependency list. Check for missing IDs, cycles and unintended dependencies on deferred work. Keep examples outside the roadmap because the parser reads task headings even inside fenced code.

Run `cargo tracker show ID --json` for each changed task and check the returned dependencies. Compare `cargo tracker summary --json` with the intended scope change. In the diw checkout, run `npm run check`. Review `git diff -- ROADMAP.md` (substitute the selected path) for unrelated edits. Use isolated copies for experimental writes. Report affected IDs and the check results.
