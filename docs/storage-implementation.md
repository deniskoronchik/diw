# diw directory storage implementation plan

**Proposal.** Keep one Rust Store shared by the CLI and dashboard. Add a directory
implementation alongside the current single-file implementation. Existing
projects keep their format until the author explicitly imports them.
Use [schema 1](storage.md), the [task workflow](workflow.md) and the
[compatibility policy](versioning.md) as the acceptance baseline.

The proposed flags, import mappings and rollout defaults below require
architecture approval before implementation. This roadmap runs in the current
CLI with `cargo tracker --plan docs/storage-implementation.md list --ready`.
All task statuses describe implementation work, separate from the design docs.

## Compatibility — Preserve single-file projects

### STORE-001 — Capture the existing behavior before refactoring

- Status: todo
- Priority: P0
- Depends on: none
- Acceptance: A frozen set of CLI and HTTP examples covers legacy reads, updates, errors and unchanged files after a failed write.
- Evidence: —
- Step: todo — Keep tests/fixtures/legacy.md unchanged and add cases for CRLF, missing historical results, excluded phases, custom paths and artwork.
- Step: todo — Record representative list, show, summary and web responses, including version checks and Git links. Compare stable values and treat the revision as opaque.
- Step: todo — Exercise init, --plan, --config, stale writes and competing claims using disposable copies.

### STORE-002 — Separate project data from Markdown line positions

- Status: todo
- Priority: P0
- Depends on: STORE-001
- Acceptance: Existing users can edit the same roadmap through either interface with identical output and unchanged unrelated bytes.
- Evidence: —
- Step: todo — Keep Store as the shared entry point. Move the single-file reader, line offsets, edit logic and writer lock behind a single-file implementation.
- Step: todo — Extract format-independent dependency checks, progress and task lookup into Rust. Keep phase exclusions, legacy blocked status and one-line result fields in the single-file adapter.
- Step: todo — Preserve the current JSON shape, CLI exit behavior and Git history lookup. Run the compatibility cases before introducing directory data.

## Read — Open directory projects safely

### STORE-003 — Select one source and inspect its schema

- Status: todo
- Priority: P0
- Depends on: STORE-002
- Acceptance: CLI and dashboard resolve the same source, diagnose incomplete or unsupported directory projects and never switch write targets after a branch change.
- Evidence: —
- Step: todo — Honor explicit --plan and --config as existing file selectors. For directory projects propose --project PATH pointing at the root, mutually exclusive with those selectors.
- Step: todo — Without a selector, prefer a valid .diw/metadata.toml in the working directory. Report the active source when both formats exist, keeping JSON output machine-readable.
- Step: todo — Read the positive integer schema_version before any entity. Treat artwork or AGENT.md alone as compatible with single-file discovery. Refuse missing metadata alongside project data, unknown schemas, mixed layouts and interrupted imports.
- Step: todo — Pin the selected format and root for the session. Recheck them on updates and replace the dashboard startup check for a single roadmap file.

### STORE-004 — Parse and validate directory schema 1

- Status: todo
- Priority: P0
- Depends on: STORE-003
- Acceptance: A fresh directory fixture and the notebook examples load without writes. Invalid references and malformed fields identify the file, field and value.
- Evidence: —
- Step: todo — Load metadata and shared config, then UTF-8 task, group and release files with TOML headers and Markdown bodies. Accept empty collections. Ignore templates, caches and unrelated artwork.
- Step: todo — Preserve source text and editable ranges. Recognize actual Markdown sections and checklists without treating fenced examples as task data.
- Step: todo — Validate portable filenames, case collisions, paths, statuses, P0–P3, registered tags, release and group references, and separate dependency and parent graphs. Reject links that escape the project.
- Step: todo — Keep schema 1 fixtures for valid, damaged and future projects. Verify that opening them preserves bytes and modification times.

### STORE-005 — Compute queue and release views in Rust

- Status: todo
- Priority: P1
- Depends on: STORE-004
- Acceptance: The documented example queue yields DIW-012 first, DIW-008 when it is blocked, and DIW-019 when the caller resumes that task.
- Evidence: —
- Step: todo — Derive readiness, manual blocks, waiting, backlog, group progress and optional release scope. Count tasks once and keep release blockers separate from manual blocks.
- Step: todo — Apply group, priority and repeated tag filters together. Skip other assignees and archived groups for automatic selection. Resume eligible work before sorting new candidates by priority, group order and ID.
- Step: todo — Test ungrouped tasks, equal group orders, cancelled dependencies, reopened prerequisites and tasks with no target release.

## Write — Create and edit directory projects

### STORE-006 — Protect conditional edits and preserve source text

- Status: todo
- Priority: P0
- Depends on: STORE-004
- Acceptance: An ordinary edit changes only the intended task file. Concurrent claims yield one winner, and a stale or invalid request changes no project data.
- Evidence: —
- Step: todo — Start with one project revision over the selected root, schema, shared settings and sorted entity paths and contents. Exclude local files and derived Git history. Keep using version and --if-version.
- Step: todo — Serialize writers in the shared checkout. Reload under the lock, recheck affected data before replacement, validate the candidate project, and publish through a temporary file in the same directory.
- Step: todo — Preserve unknown optional keys, comments, custom sections, permissions and line endings. Fail safely on ambiguous edits. Test external changes to dependencies, tags and metadata during an edit.

### STORE-007 — Implement task creation and workflow transitions

- Status: todo
- Priority: P1
- Depends on: STORE-005, STORE-006
- Acceptance: New tasks have stable filenames. Direct completion and review both require evidence, reopening retains history and a block never erases the underlying status.
- Evidence: —
- Step: todo — Support minimal tasks with a supplied unique ID, title and default todo status. Leave ID generation independent of the file format. Reject collisions on creation.
- Step: todo — Use one validated Rust transition path for start, block, unblock, request review, return with feedback, complete, cancel and reopen. Check readiness and ownership when claiming work.
- Step: todo — Support targeted updates to checklists, tags, assignment, group, priority, dependencies and release. Enforce the tag registry and reject removal of referenced IDs.
- Step: todo — Keep single-file operations compatible. Explain unsupported directory-only operations without silently discarding data.

### STORE-008 — Initialize directory projects explicitly

- Status: todo
- Priority: P1
- Depends on: STORE-006
- Acceptance: The proposed diw init --format directory creates a usable schema 1 project without altering existing roadmaps, artwork, instructions or prior task files.
- Evidence: —
- Step: todo — Keep plain diw init compatible for this rollout. Existing directory projects must never gain a second roadmap as a side effect of init.
- Step: todo — Write shared settings and initial project files safely, then publish metadata last. Keep local locks, caches and backups out of Git.
- Step: todo — Verify repeat initialization, an existing .diw/AGENT.md, incomplete data, explicit legacy paths and interrupted creation.

## Import — Convert existing roadmaps on request

### STORE-009 — Preview a lossless single-file import

- Status: todo
- Priority: P0
- Depends on: STORE-005
- Acceptance: The proposed diw import ROADMAP.md --dry-run shows source, destination, mappings, counts and unresolved issues without modifying either project.
- Evidence: —
- Step: todo — Convert phases to ordered groups and preserve task IDs, original ordering, dependencies, steps, evidence, completion notes, manual commit hashes and settings. Do not copy automatically discovered commit links.
- Step: todo — Map legacy blocked to todo with a manual block and the recorded reason. Flag the unknown pre-block state in the report. Preserve historical completed tasks without inventing evidence or results.
- Step: todo — Preserve release membership using a proposed imported release for included phases. Leave excluded tasks outside it. Compare in-scope totals, ready IDs and blockers independently of the global queue.
- Step: todo — Propose an optional task order field for imported source positions, used only in source-order views. Keep priority sorting independent. Report unrepresentable text, filename conflicts or missing reasons and stop rather than losing information.

### STORE-010 — Publish imports with recovery and repeat protection

- Status: todo
- Priority: P0
- Depends on: STORE-006, STORE-008, STORE-009
- Acceptance: A successful explicit import reopens with matching data. Failure leaves the original usable and never exposes a partially converted project for editing.
- Evidence: —
- Step: todo — Reuse preview validation. Back up affected files outside Git, stage output separately, validate it through the schema 1 reader and compare the semantic results with the source.
- Step: todo — Coordinate writers, recheck both original and target revisions, preserve existing assets and publish metadata last. Keep recovery state until the installed project validates.
- Step: todo — Reject accidental re-import over an existing directory project. Test interrupted publication and safe recovery without overwriting concurrent edits. Retain the source roadmap and config byte for byte.
- Step: todo — Keep single-file import separate from future schema migrations. Add the first adjacent migration only when schema 2 exists.

## Interfaces — Deliver the same behavior through both interfaces

### STORE-011 — Expose directory operations in the CLI

- Status: todo
- Priority: P1
- Depends on: STORE-007, STORE-008
- Acceptance: Developers can inspect, filter, claim and complete directory tasks. Existing single-file scripts and explicit path options still work.
- Evidence: —
- Step: todo — Expose group and tag filters, read-only next, task creation and the workflow actions. Propose --actor ID for assignment and selection. Provide actionable errors when identity is required.
- Step: todo — Expose storage capabilities in directory JSON. Keep version opaque, preserve legacy responses and report unsupported operations before writes.
- Step: todo — Check search, combined filters, no available work, exit codes, multiple actors and Git links from the project root.

### STORE-012 — Connect the dashboard to the shared project model

- Status: todo
- Priority: P1
- Depends on: STORE-007, STORE-008
- Acceptance: A directory task edited through the dashboard is visible in the CLI and vice versa. Legacy projects retain their existing editor and release counts.
- Evidence: —
- Step: todo — Update the HTTP handlers, TypeScript types and React views together. Distinguish the two response shapes and use Store for validation, selection and edits.
- Step: todo — Show groups, tags, priority, optional releases, ungrouped tasks and independent blocking. Offer only supported transitions and show conflicts without overwriting a newer edit.
- Step: todo — Verify refresh after external edits, invalid or future metadata, artwork, Git links and both narrow and wide layouts.

## Rollout — Verify and release the opt-in format

### STORE-013 — Prove compatibility and publish the upgrade guide

- Status: todo
- Priority: P0
- Depends on: STORE-010, STORE-011, STORE-012
- Acceptance: CI passes for both formats and a user can preview, import, edit and return to the original single-file project using the published instructions.
- Evidence: —
- Step: todo — Run the compatibility matrix on supported platforms, including Windows filename collisions, unsupported versions, concurrent writers, interrupted imports and recovery.
- Step: todo — Import an isolated copy of this roadmap and compare all IDs, dependencies, steps and release totals. Edit one task, reopen both formats and inspect the file diff.
- Step: todo — Run npm run check, npm run package and npm run smoke. Exercise both formats with the standalone binary outside the source checkout.
- Step: todo — Update README, CLI and format guides, agent instructions and repository skills. Document active source selection, backup locations, limits of independent checkouts and rollback. Avoid automatic conversion and dual writes.
