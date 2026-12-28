# Work with a roadmap using diw

[Home](../README.md) · [Markdown format](format.md) · [Example](../examples/ROADMAP.md)

Use `diw` with the [standalone executable](../README.md#build-the-executable).
In the source checkout, `cargo tracker` runs the same CLI through
`cargo run --quiet --locked --`. Both forms accept `--config PATH` and
`--plan PATH` to [choose a project](generalization.md#select-a-project).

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

Read JSON from stdout only on success. On a conflict, read the current task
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
