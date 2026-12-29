# Work with a roadmap using diw

[Home](../README.md) · [Markdown format](format.md) · [Example](../examples/ROADMAP.md)

Use `diw` with the [standalone executable](../README.md#build-the-executable).
In the source checkout, `cargo tracker` runs the same CLI through
`cargo run --quiet --locked --`. The [default build](../README.md#build-the-executable)
includes the dashboard and requires Node.js with npm. Both forms accept
`--config PATH` and `--plan PATH` to [choose a project](generalization.md#select-a-project).

## First run

Run `diw customize` for an offline [dashboard guide](customize.md) with
settings, image selection and recommended dimensions. It works before project
initialization and writes no files. To preview changes, start `diw serve`
and select **Customize** in the header.

Run `diw --version` or `diw -V` from any directory to identify the installed
build. The [build identifier](versioning.md#application-releases) also appears
in the dashboard header. For conditional writes, use the JSON `version` from
a fresh project read.

Run `diw`, `diw help` or `diw --help` to see all commands and examples
without opening a project. Only `diw serve` starts the dashboard.
Use `diw help COMMAND` for a specific command. For example,
`diw help serve` shows the port options without starting a server.

Run `diw init` from the project root for a starter roadmap. It prints a
first command and a short instruction to give your agent. Run `diw agent`
to read the full workflow from the executable. To install it in the project,
see [agent instructions](generalization.md#add-agent-instructions).

Run `diw serve` or `cargo tracker serve` and open the printed URL. The server
listens on `127.0.0.1` and tries port 8787, falling back to a free port if
busy. Pass `--port 0` for automatic allocation or `--port 9000` to require
port 9000. An explicit nonzero port never changes on conflict. Stop the
server with Ctrl+C. Agents can use the CLI independently of the server.

To enable [documentation](documentation.md), set `docs = "docs"` under
`[project]` in `diw.toml` or `.diw/config.toml`. Run the same `diw serve`
command and open **Docs**. The path is relative to the project root.

## Explore the task graph

After starting `diw serve`, select **Graph** next to **List**. Select a
task and choose **Focus chain** to trace dependencies across groups or
phases. The [task graph guide](graph.md) covers filters, navigation and
the **Hierarchy** view for directory projects.

## Directory projects

Use `diw init --format directory` for a **new** project. This creates
`.diw/metadata.toml`, shared settings and ignore rules. Collections can
start empty. Create groups and releases using the [Markdown examples](storage.md)
and register tags in `.diw/config.toml` before referencing their IDs.

For an **existing** single-file project, run these commands from its root.
Skip directory initialization before import.

```sh
diw import ROADMAP.md --dry-run
diw import ROADMAP.md
diw --project . check
diw summary --json
diw list --release imported
diw --plan ROADMAP.md summary --json
```

The preview validates the conversion in memory. An invalid ID, collision,
unmapped note or failed comparison stops the import. The actual import
creates a recovery directory named `diw-recovery-*` in the system temporary
directory and reports its path. Keep a durable copy if you need it beyond
the system's temporary file retention period.

Each phase becomes a group. Source order is recorded in `order`. Tasks in
the original release target `imported` and excluded tasks stay outside it.
Directory summaries count **all** tasks, so compare the original scope
using `list --release imported`. An old `blocked` task becomes a manually
blocked `todo` with the recorded reason. Its previous workflow stage is
unknown. Import preserves the original files, links and historical evidence.

Without selectors, diw prefers a valid directory project in the working
directory. A folder containing only artwork or agent instructions leaves
single-file discovery unchanged. Use `--project PATH` to select a directory
project root. Explicit `--config PATH` and `--plan PATH` select single-file
mode and cannot be combined with `--project`. During import, the source
argument is relative to the working directory. A custom `--config` selects
the settings and makes its parent the destination root.

### Task commands

```sh
diw create TASK-042 "Check Markdown export" --priority P1
diw edit TASK-042 --group export --tag markdown --tag regression
diw list --tag markdown --tag regression
diw next --actor alex
diw start TASK-042 --actor alex
diw add-step TASK-042 "Compare the exported paragraphs"
diw step TASK-042 1 done
diw review TASK-042 "Two paragraphs preserved" --changes "Fixed blank lines"
diw accept TASK-042
```

Use `--actor` for selection and claiming. The identifier coordinates local
assignments. It provides no authentication. `next` is read-only and returns
`task: null` in JSON when no eligible work exists. Repeated `--tag` filters
require every ID. `edit` replaces supplied fields, including complete lists.
Use `--tag=`, `--depends-on=` or `--group=` to clear a field. Other fields
remain intact. Use `criterion ID 1 done` to check an acceptance item.

Use `block ID "Reason"` and `unblock ID` independently of task status. Use
`return ID "Feedback"` to send a review back, `cancel ID "Reason"` to cancel
or `reopen ID` to restore completed or cancelled work. The single-file
`done` syntax also supports direct completion from `in_progress`. See the
[workflow](workflow.md) for all transitions.

### Conflicts, recovery and rollback

Directory JSON includes `directory.schemaVersion` and `directory.capabilities`.
Treat `version` as opaque. It covers the root, metadata, settings and all
entity file paths and contents. Re-read before retrying a conflicting write.
Writers sharing a checkout coordinate via `.diw/.write.lock`. Before removing
a stale lock, stop all writers and preserve any pending content. Separate
Git checkouts can diverge until synchronized.

If publication stops, `.diw/.installing` blocks ordinary use. Check the
original source and the backup path printed in the error or stored on the
second line of that file. Run `diw recover PATH_TO_BACKUP` from the same
project root to finish the recorded snapshot. Recovery refuses conflicting
files. Inspect and preserve any later edits before resolving conflicts.

To switch back, use `--plan ROADMAP.md` or the original `--config`. The two
formats never synchronize automatically. Preserve work made after import
before restoring an earlier Git snapshot. Restore the complete project and
its matching metadata together.

## Check a project

Run `diw check` after editing files by hand, resolving a merge or importing
a roadmap. It reads the selected project without writing files, creating
locks, reading Git history or attempting repairs.

```sh
diw check
diw --project . check --json
diw --plan ROADMAP.md check
```

In CI, use `--project .` to require a directory project even when the
checkout also contains a single-file roadmap. Pass the parent of `.diw`.
Use `--plan` or `--config` to run the original single-file parser and
configuration checks separately.

For directory projects, the command checks the [storage rules](storage.md#validation-and-safe-edits).
An interrupted installation or unreadable, missing or unsupported schema
stops the scan before entity parsing. Otherwise the command reports
independent problems across files in path order. Fix the reported problems
and rerun the command. A malformed header can prevent further checks on
that file.

Exit code `0` means validation passed. Exit code `1` means it failed. Human
diagnostics go to stderr. With `--json`, both outcomes produce one report
on stdout. A successful directory report includes counts for tasks, groups,
releases, tags and templates. On failure, `counts` is null. For example,
a task that uses an unregistered tag produces this report.

```json
{
  "valid": false,
  "format": "directory",
  "counts": null,
  "errors": [
    { "path": ".diw/tasks/BAD.md", "message": "Unknown tags entry: \"missing\"" }
  ]
}
```

## Complete a task on a copy

From the source checkout, copy the [notebook example](../examples/ROADMAP.md)
to a scratch file.
The copy command fails if the destination already exists. Choose a new name
in that case. These commands work in PowerShell and POSIX shells.

```sh
cargo build --locked
node -e "require('node:fs').copyFileSync('examples/ROADMAP.md','target/practice.md',1)"
cargo tracker --plan target/practice.md list --ready
cargo tracker --plan target/practice.md start EXP-002
cargo tracker --plan target/practice.md show EXP-002
```

Suppose you exported a note, compared the two paragraphs and verified the
blank line. Record the step and the result.

```sh
cargo tracker --plan target/practice.md step EXP-002 1 done
cargo tracker --plan target/practice.md done EXP-002 "The exported note kept its blank line." --changes "Preserved paragraph breaks." --review "Check notes with consecutive blank lines." --questions "None"
cargo tracker --plan target/practice.md list --ready
cargo tracker --plan target/practice.md summary
```

`DOC-001` is now ready. Two of six release tasks are complete. Inspect the
new fields in `target/practice.md` or run
`npm start -- --plan target/practice.md --port 0` after installing the dashboard
dependencies. Each edit is saved immediately.

## Command reference

The commands below assume a `ROADMAP.md` in the working directory.
Use `diw --plan PATH` before any command to select another file.
Replace `ID` and `HASH` with values from your project.

| Goal | Command |
| --- | --- |
| Inspect counts | `diw summary --json` |
| Find release blockers | `diw list --blockers` |
| Find ready P0 work | `diw list --ready --priority P0` |
| Include deferred tasks | `diw list --all --search export` |
| Inspect a phase | `diw list --phase Backlog` |
| Inspect a task and its prerequisites | `diw show ID --json` |
| Start or resume work | `diw start ID` |
| Record a blocker | `diw block ID "Waiting for menu labels"` |
| Add two steps | `diw add-step ID "Export a note" "Compare the text"` |
| Check or reset step 1 | `diw step ID 1 done` or `diw step ID 1 todo` |
| Reopen and keep prior evidence | `diw reopen ID` |
| Attach or detach a commit | `diw link ID HASH` or `diw unlink ID HASH` |
| See command options | `diw done --help` |

Step numbers start at 1. Finishing the last step leaves the parent status
unchanged. The CLI checks dependencies when starting or completing a task.

## Scripts and coding agents

Read the top-level `version` from JSON. It covers the whole file, including
edits to other tasks, plus the selected path and effective settings. Use the version from the latest successful operation.
The following PowerShell example starts a task on a fresh practice copy. Run it in place of the earlier start command.

```powershell
$task = diw --plan target/practice.md show EXP-002 --json | ConvertFrom-Json
if ($LASTEXITCODE -ne 0 -or !$task.task.available) { throw 'Task unavailable' }
diw --plan target/practice.md start EXP-002 --if-version $task.version --json
```

For task edits, read JSON from stdout only on success. On a conflict, read the current task
and reconcile the changes before retrying. Check step numbers again after a
refresh. See the repository instructions for [tracking tasks](../.agents/skills/track-release-tasks/SKILL.md)
and [maintaining dependencies](../.agents/skills/maintain-release-plan/SKILL.md).

## Git history and recovery

diw reads Git history from the directory containing the roadmap.
Use a separate token like `(EXP-002)` or `[EXP-002]` in a commit subject.
Manual links accept an unambiguous prefix of at least seven hexadecimal
characters from local HEAD history. Automatic links follow history and
cannot be detached with `unlink`. GitHub.com, GitLab.com and Bitbucket Cloud origins
also get web links. For other hosts the CLI displays local hashes and subjects.

While saving, diw creates a sibling file such as `.ROADMAP.md.lock`.
If a write is interrupted, stop all writers, preserve copies of both files
and compare them. Recover any needed edits before removing a stale lock.
