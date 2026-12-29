# Versioning and backward compatibility in diw

[Home](../README.md) · [Directory storage](storage.md) · [Roadmap format](format.md) · [Configuration](generalization.md) · [CLI](cli.md)

Upgrading diw must leave project files untouched. A team chooses when to
change its storage format, independently of when each member upgrades diw.

**Supported formats.** Use a single Markdown roadmap with optional `diw.toml` or
[directory schema 1](storage.md). Run `diw init --format directory` to create
a new directory project. See the [import and recovery guide](cli.md#directory-projects)
for existing projects. The first directory schema has no earlier directory
versions. The migration policy below applies when a successor ships.

## What each version means

| Value | Meaning | When it changes |
| --- | --- | --- |
| Application version | The diw release, recorded in `Cargo.toml` | Each software release |
| `schema_version` | The on-disk project format and the meaning of its data | An incompatible storage change |
| Public API version | The contract for external clients and agents, once versioned | An incompatible change to that contract |
| JSON `version` | An opaque revision for a conditional write | The selected roadmap, its contents or effective settings change |

Use semantic versioning for the application. After 1.0, use patch releases
for compatible fixes, minor releases for compatible features and major
releases for breaking public interface changes. Document breaking changes
explicitly during 0.x development as well. A major release can keep the same
schema. Never derive the schema from the executable version.

Clients pass the revision from a fresh read back with `--if-version` or in
the API update. On conflict, re-read and reconsider the change. A migration
must invalidate revisions obtained before it, even if a task's text is unchanged.

## Application releases

The package version in [Cargo.toml](../Cargo.toml) is the source for every
build. During 0.x, increment the patch version for compatible fixes and
the minor version for features or breaking changes. Reserve `1.0.0` for
the first stable public interface.

| Build | Example from `diw --version` |
| --- | --- |
| `cargo build --release` | `diw 0.2.0` |
| `cargo build` in a Git checkout | `diw 0.2.0-dev+2b6eb40` |
| `cargo build` without Git or a readable commit | `diw 0.2.0-dev` |

The short commit identifies HEAD at build time. It excludes uncommitted
changes. The dashboard and Windows Product version show the same build
identifier as the CLI. Windows File version uses four numeric components,
such as `0.2.0.0`. New directory projects record the build in `created_with`.
Opening an existing project preserves its original metadata.

Each release has a [changelog entry](../CHANGELOG.md) and an annotated
`v<version>` Git tag. Follow the [release steps](../CONTRIBUTING.md#release-a-version)
to verify the tag in CI and write the required GitHub Release description.

## Project metadata

Track one `.diw/metadata.toml` in Git alongside the project data. Its schema
covers task, group and release files, shared settings, the tag registry
and their relationships. Do not duplicate the schema in individual files.
Keep user preferences and disposable caches out of metadata.

This example shows a project created with diw 1.0.0 and later migrated to
schema 2 with diw 1.4.0. The release numbers and timestamps are illustrative.

```toml
schema_version = 2
created_with = "1.0.0"
created_at = 2027-01-12T10:00:00Z
migrated_with = "1.4.0"
migrated_at = 2027-06-03T14:30:00Z
```

- `schema_version` is a required positive TOML integer starting at 1. Keep
  its top-level name and type stable so older readers can inspect it first.
  Only this field selects the storage reader.
- `created_with` and `created_at` record the diw release and UTC time that
  created the directory project. Preserve both across migrations.
- Omit `migrated_with` and `migrated_at` at creation. Set them to the release
  and UTC time of the last successful migration.

diw owns this file. Create it during directory initialization or explicit
import. Update it only after a successful format conversion. Opening a
project, saving a task, upgrading diw or repeating initialization must never
refresh timestamps, add missing metadata to existing data or bump a schema.

## Opening and editing projects

Read the schema header before decoding version-specific data. Use the same
checks in the CLI and dashboard, including writes from agents. Recheck the
schema and revision under writer coordination before saving. This covers a
branch switch or a teammate's migration while a dashboard is open.

Let **N** be the newest directory schema the running release understands.

| Project on disk | Read policy | Write policy |
| --- | --- | --- |
| Single Markdown roadmap | Keep the existing reader | Keep compatible single-file edits. Import explicitly to use directory features. |
| Schema N | Full support | Save in N. |
| Schema N−1, when it exists | Full support | Save in the original schema only when lossless. |
| Earlier released schema | Read through in-memory conversion | Require explicit migration before editing. |
| Schema newer than N | Show the detected and supported versions and recommend upgrading diw | Refuse all writes. |
| Incomplete, invalid or mixed directory data | Identify the problem and affected paths | Refuse ordinary writes until repaired or recovered. |

Keep readers and an upgrade path for every released format indefinitely.
For example, a release supporting schema 3 can edit a schema 2 task title
in place. If a new dependency type requires schema 3, decline that operation
and explain the required migration. Leave the entire task untouched.

### Recognizing older projects

The directory `.diw/` may already contain artwork or agent instructions.
Its presence alone says nothing about the format. Continue honoring
[explicit roadmap and configuration paths](generalization.md#select-a-project).
For a single-file project, no schema metadata is expected.

If directory data such as `.diw/tasks/` exists without valid metadata,
report the missing or invalid file. Never assume schema 1, infer a version
from task contents or silently fall back to a different writable project.
If both formats coexist, make the active source clear and never write both.

Treat conversion from a single roadmap as an explicit import. Preserve the
original roadmap and configuration. Map phases to groups and verify task
IDs, ordering, dependencies, priorities, statuses, acceptance criteria,
steps, evidence, completion notes, manual commit links and release scope.
Report any information that cannot be represented before applying changes.

## Deciding whether to increment the schema

Keep the schema only if existing readers can interpret the data correctly
and existing writers can preserve it through an unrelated edit.

| Change | Decision |
| --- | --- |
| Dashboard layout, CLI filter or internal cache format | Keep the schema. |
| Optional field with a compatible default that older writers preserve | Keep the schema and test a round trip. |
| Field that older readers reject or silently discard | Increment the schema or redesign the change. |
| New required field, renamed key, changed type or incompatible file layout | Increment the schema. |
| Changed meaning of a status, dependency or default that alters existing behavior | Increment the schema even if the syntax is unchanged. |

For example, an older writer changing `status` must preserve an unfamiliar
optional `estimate` field, comments, custom Markdown sections and line
endings. If it cannot do so, reject the edit. Adding an optional key to a
strict parser also requires a compatibility review.

## Migration and recovery

Each incompatible change ships with a documented, tested conversion from
the preceding schema. Chain adjacent steps for skipped releases, for example
1 → 2 → 3. Readers may run these transformations in memory. Persist them
only on explicit request. Changing the version number alone is never a migration.

1. **Preflight.** Check the source schema, target, required steps and project
   integrity. A dry run performs the conversions and validation in isolation,
   lists affected files and reports blockers without modifying the project.
   A request for the current schema is a no-op.
2. **Protect the original.** Coordinate with other writers, capture the
   source revision and create a recoverable backup of all affected data,
   including metadata and uncommitted edits. Keep backups out of Git and
   report their location. Stop if the backup fails.
3. **Stage and validate.** Convert a separate copy in order. Validate each
   intermediate result and reopen the final copy with the target reader.
   Compare IDs, references, task counts, history and behavior against the
   source. Document intentional semantic changes and preserve unrelated data.
4. **Publish.** Recheck the source for external changes before replacement.
   Abort on conflict. Keep an interrupted operation detectable until all
   data files are in place and the new metadata has been published last.
   Verify the installed project before reporting success.
5. **Recover.** On failure, leave the original intact or restore it safely.
   If interrupted, block ordinary writes until recovery completes. Preserve
   the backup and report recovery steps if automatic restoration is unsafe.
   Never overwrite concurrent user edits during rollback.

Downgrades are not guaranteed. Before sharing a migration, verify that team
members and automation can use the target schema. Commit the converted data
and metadata together. To roll back, restore a consistent snapshot of both.
Restoring only `metadata.toml` can make the project unreadable.

## Release checks

Keep [the single-file fixture](../tests/fixtures/legacy.md) and add immutable
fixtures for every released directory schema. Add new cases separately.
Run the following checks in CI as each capability ships.

- Open every supported format without changing files. Compare CLI and
  dashboard results, including dependencies, progress and release scope.
- Round-trip supported edits through each writable format. Verify unrelated
  bytes and unknown optional fields survive. Reject lossy and stale writes.
- Test each migration step, the oldest-to-current chain, dry runs, repeated
  migration and an explicit import that leaves its source unchanged.
- Test future schemas, missing or malformed metadata, mixed data and a
  pre-existing `.diw/` containing only artwork or agent instructions.
- Simulate backup failure, validation failure, concurrent edits and
  interruption during publication. Verify recovery with the original reader.

For each schema change, record the old and new versions, the reason for the
change, supported edits, migration steps and recovery instructions in the
release documentation. Keep this policy and the relevant user guides in sync.
