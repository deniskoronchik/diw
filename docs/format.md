# diw roadmap format

This guide covers single-file projects. For one file per task, see
[directory storage](storage.md) and [explicit import](cli.md#directory-projects).

[Home](../README.md) · [CLI guide](cli.md) · [Complete example](../examples/ROADMAP.md)

Save a UTF-8 Markdown file with at least one phase and one task per phase.
The parser reads lines directly, including headings inside code fences.
Keep examples in a separate file.

```markdown
## Core — Export notes

### EXP-001 — Define the export format

- Status: done
- Priority: P0
- Depends on: none
- Acceptance: A sample note includes a title.
- Evidence: Opened the sample and checked the title.
- What changed: Added the sample.
- Review notes: Check the heading level.
- Open questions: None
- Step: done — Open the sample

### EXP-002 — Preserve blank lines

- Status: todo
- Priority: P1
- Depends on: EXP-001
- Acceptance: Two paragraphs remain separate after export.
- Evidence: —
```

## Headings and fields

Use `## ID — Title` for phases and `### ID — Title` for tasks. The separator
is an em dash with spaces. IDs use ASCII letters, digits and hyphens.
Phase IDs must be unique. Task IDs must be unique across the file.
Keep task IDs stable so dependencies and commit references survive renames.

Leave zero or one empty line after the task heading. Write the five required
fields consecutively, in this order, with one value per line.

| Field | Meaning |
| --- | --- |
| Status | `todo`, `in_progress`, `blocked` or `done` |
| Priority | `P0`, `P1` or `P2` in any phase |
| Depends on | `none` or comma-separated task IDs. Missing IDs and cycles fail validation. |
| Acceptance | An observable outcome that a reviewer can check |
| Evidence | `—` when empty. Blocked tasks need a reason and completed tasks need a verification result. |

Optional fields follow immediately, without empty lines.

1. **Commits** holds comma-separated, distinct 40-character Git hashes.
   Use the CLI to resolve short hashes. Automatic links stay in Git.
2. **What changed**, **Review notes** and **Open questions** form one group.
   Provide all three in order when completing a task. Older completed tasks
   can be read without this group.
3. **Step** may repeat. Write `- Step: todo — Title` or `- Step: done — Title`.
   Every step must be complete before its parent can be marked done.

## Reading progress

Each task counts once, regardless of its step count. The release summary
includes all phases by default. [Configure exclusions](generalization.md#define-the-release)
by phase ID. Use `list --all` to include deferred work.

A **ready** task has status `todo` and all its dependencies are done.
A **release blocker** is an unfinished task with a blocking priority
in the release (P0 by default). A **blocked** task
has an explicit impediment. In the [example](../examples/ROADMAP.md),
`EXP-002` is both ready and a release blocker, while `DOC-002` is blocked
waiting for menu labels.
