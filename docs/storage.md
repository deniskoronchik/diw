# Project storage in diw

[Home](../README.md) · [Task workflow](workflow.md) · [Versioning and compatibility](versioning.md) · [Current roadmap format](format.md)

**Directory schema 1.** Create an empty project with `diw init --format directory`.
For a single-file roadmap, follow the [import guide](cli.md#directory-projects).
Upgrading diw never converts existing files.

Each task has one Markdown file at a stable path. Its priority determines
where it belongs in the work queue. A group organizes related tasks, tags
support searches across groups and an optional release identifies a delivery
target. Changing these fields leaves the file in place.

## Project layout

The examples below describe a notebook application. The team finished the
export format and is fixing a line-break regression before the first release.

```text
.diw/
  metadata.toml
  config.toml
  tasks/
    NOTE-001.md
    NOTE-002.md
    NOTE-003.md
  groups/
    export.md
  releases/
    v1.0.md
  templates/
    task.md
    bug.md
    feature.md
  .cache/
```

Track metadata, shared settings, entity files and any shared templates in
Git. Create collection directories as needed. A missing collection is empty.
Templates provide starting text and never count as tasks. Keep `.cache/`,
local preferences, locks, temporary files and backups out of Git. Deleting
the cache must leave the entire project recoverable from the tracked files.

### `.diw/metadata.toml`

```toml
schema_version = 1
created_with = "1.0.0"
created_at = 2027-01-04T09:00:00Z
```

The release and date are illustrative. diw manages this file. Read the
project-wide schema before decoding entities. Ordinary edits never update
metadata. See [the metadata contract](versioning.md#project-metadata) for
migration fields and version checks.

### `.diw/config.toml`

```toml
[project]
name = "Notebook"
prefix = "NOTE"
# docs = "docs"

[estimation]
enabled = true
unit = "points"

[release]
blocking_priorities = ["P0"]

[tags.markdown]
name = "Markdown"
color = "#3B82F6"

[tags.regression]
name = "Regression"
color = "#EF4444"

[tags.documentation]
name = "Documentation"
```

These are shared settings for directory projects. The prefix guides new task
IDs. Changing it never renames existing tasks. Estimates use the configured
unit and do not affect queue order.

Set `project.docs` to an existing subfolder of the project root to enable
[documentation](documentation.md) in the dashboard. For example, `"docs"`
selects the folder alongside `.diw/`. Documentation files have independent
edit revisions and do not participate in the task revision.

The dashboard's **Customize** editor updates `project.name` and
[`[appearance]` settings](customize.md) in this file. Image paths are
relative to the project root containing `.diw/`. Saving images selected
with **Browse** creates copies in `.diw/artwork/`. Include referenced
images when committing the configuration.

The examples use sequential task IDs for readability. The file format
also accepts nonsequential IDs. It leaves the allocation strategy open.

### Tag registry

Each `[tags.<id>]` table defines one tag. Its key is the stable ID used in
task files and filters. Require a nonempty display `name`. The optional
`color` uses `#RRGGBB` with six hexadecimal digits. Changing the name or
color updates the display without rewriting tasks.

Tasks may use any number of distinct registered IDs. An omitted `tags` field
is equivalent to `tags = []`. If the registry is absent, no tags are available.
Reject unknown IDs and report the task path and offending ID. Never create
tags implicitly or drop unresolved references.

To replace a tag ID, register the new ID, update all referencing tasks, then
remove the old entry. Reject removal while any task still uses that ID,
including completed and cancelled tasks.

## File conventions

- Store each entity as UTF-8 Markdown in `<collection>/<id>.md`. The first
  line is `+++`. The next standalone `+++` ends the TOML header.
  Everything after that delimiter is the Markdown body.
- Require nonempty string fields `id`, `title` and `status` for all three
  entity types. The ID must match the filename stem exactly. Titles can
  change freely. References use IDs, never titles or paths.
- Use portable IDs containing ASCII letters, digits and hyphens, with dots
  also allowed inside release IDs. Reject path separators, reserved filenames
  and IDs that collide within a collection even when case is ignored.
  Resolve references using the exact stored spelling. Never reuse an ID.
- Treat omitted optional references as unassigned and omitted lists as empty.
  Use distinct strings in ID lists and TOML local dates for calendar dates.
  Preserve unknown optional fields, comments, custom sections and line endings
  when editing. Never put a second schema version in an entity.

## Tasks

### `.diw/tasks/NOTE-003.md`

This is a complete minimal task. It appears in the backlog.

```markdown
+++
id = "NOTE-003"
title = "Export notes as PDF"
status = "todo"
+++
```

### `.diw/tasks/NOTE-001.md`

```markdown
+++
id = "NOTE-001"
title = "Define the Markdown export format"
status = "done"
group = "export"
release = "v1.0"
estimate = 3
+++

## Acceptance criteria

- [x] A sample export includes the note title and body.

## Result

Added a sample note and documented the export format.

## Verification

Opened the exported sample and confirmed the title and body were present.
```

### `.diw/tasks/NOTE-002.md`

```markdown
+++
id = "NOTE-002"
title = "Preserve blank lines in exported notes"
type = "bug"
status = "in_progress"
priority = "P0"
group = "export"
release = "v1.0"
assignee = "alex"
tags = ["markdown", "regression"]
estimate = 5
depends_on = ["NOTE-001"]
created = 2027-01-05
updated = 2027-01-19
+++

## Description

The exporter currently merges adjacent paragraphs.

## Acceptance criteria

- [ ] Two paragraphs remain separated by a blank line after export.

## Steps

- [x] Reproduce the issue with a two-paragraph note.
- [ ] Fix the exporter and run the regression test.

## Notes

Check both LF and CRLF input.
```

### Task fields and workflow

| Field | Meaning |
| --- | --- |
| `type` | `task` (default), `feature`, `bug`, `refactor`, `research`, `docs` or `chore` |
| `priority` | `P0` (critical), `P1` (high), `P2` (normal, default) or `P3` (low) |
| `order` | Optional integer for source order within a group. Import sets it independently of queue ordering. |
| `status` | `todo`, `in_progress`, `review`, `done` or `cancelled` |
| `group`, `release` | At most one ID of each kind. Each assignment is independent. |
| `parent` | Optional parent task ID for a separately tracked subtask |
| `depends_on` | Task IDs that must be done before work can start |
| `blocked`, `blocked_reason` | Boolean flag, false by default. A true flag requires a nonempty reason. |
| `assignee` | Optional identifier of the developer or agent responsible for the task |
| `tags` | Array of distinct IDs from the [tag registry](#tag-registry) |
| `estimate` | Nonnegative number in the configured unit. Omission means unestimated. |
| `created`, `updated` | Optional creation and last edit dates |
| `commits` | Explicit links to full Git commit hashes. Discover automatic links from commit subjects. |

See the [task workflow](workflow.md) for transitions, optional review,
blocking, selection and completion rules.

- **Subtasks** have their own files and can be assigned independently.
  Parentage never implies a dependency. Checklist items under `## Steps`
  belong to the task and never count as separate tasks.
- **Completion** requires checked acceptance and step items where present,
  a result and verification evidence. Keep review notes and open questions
  in Markdown. Preserve historical completed tasks on import even if older
  records lack these sections.

## Groups

### `.diw/groups/export.md`

```markdown
+++
id = "export"
title = "Note export"
status = "active"
color = "#0B9584"
order = 1
+++

## Goal

Let readers open exported notes in a standard Markdown editor.
```

A group collects related work across releases. Use `active` or `archived`.
Archiving preserves task references and excludes the group's tasks from
automatic selection. Optional `color` uses `#RRGGBB`. The optional integer
`order` sorts groups for display and breaks ties between tasks of equal
priority. See [queue order](workflow.md#choosing-the-next-task).

Derive membership from task `group` fields. Here the export group contains
two tasks, one complete. Adding a tag or changing a priority leaves group
membership and progress unchanged.

## Releases

### `.diw/releases/v1.0.md`

```markdown
+++
id = "v1.0"
title = "Markdown export"
status = "planned"
target_date = 2027-02-01
+++

## Goal

Ship reliable Markdown export for individual notes.

## Release notes

The first release includes title and paragraph preservation.
```

A release identifies a deliverable in the tracked project. Its ID is
independent of the installed diw version and storage schema. Use `planned`,
`released` or `cancelled`. The optional `target_date` is the intended ship
date. Record the actual date in `released_at` when marking it released.

Derive scope from task `release` fields across all groups. An
open task in scope blocks release when its priority appears in
`release.blocking_priorities` in the project configuration. A release
blocker can itself be ready to start. Here `NOTE-002` blocks `v1.0` and
`NOTE-003` has no target release. Release membership never changes queue order.

## Validation and safe edits

Run [`diw check`](cli.md#check-a-project) to validate the stored project.
The scan checks metadata, shared configuration, every entity in the three
collections, filenames, TOML headers, recognized Markdown sections,
checklists, merge conflict markers and references. It checks the spelling
of explicit commit hashes without requiring a local Git history. Historical
imports may lack result or verification sections.

The scan also checks UTF-8 readability of optional `AGENT.md`, `.gitignore`
and Markdown templates. Templates starting with `+++` must have a complete
TOML header and may omit entity fields. Configured artwork must resolve
to a readable file inside the project with a supported image extension.
The scan skips image decoding, unrelated files, caches, locks and backups.

- Resolve all references, including tag IDs. Reject duplicate IDs,
  missing targets, self-links and cycles in either the dependency graph
  or the parent hierarchy. Report the file, field and offending value.
- Do not keep parallel membership lists, progress counters or a separate
  backlog file. Compute these views from task files.
- Validate the proposed change against the complete project. Check the
  schema and current revision again before writing. A failed operation
  must leave the original files recoverable and avoid partial updates.
- Follow the [compatibility policy](versioning.md) for missing metadata,
  future schemas and explicit import. Preserve existing single-file plans,
  artwork and agent instructions. Never initialize over ambiguous data.
