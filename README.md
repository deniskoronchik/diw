# diw (Development in Writing)

**Keep your roadmap in Git.** Use a single Markdown roadmap or one file per
task in `.diw/`. The dashboard and CLI share the same files. Review a task’s acceptance
criteria, implementation and verification notes in the same pull request.

[Quick start](#quick-start) · [Example roadmap](examples/ROADMAP.md) · [Configuration](docs/generalization.md) · [CLI](docs/cli.md) · [Contributing](CONTRIBUTING.md)

![diw showing six tasks, two ready to start and one release blocker](docs/dashboard.png)

## Quick start

With the [standalone executable](#build-the-executable) on your PATH, run
these commands in an empty directory.

```sh
diw init
diw list --ready
diw show TASK-001 --json
diw serve --port 0
```

Open the loopback URL printed in your terminal. Select **Ready to start**,
open **TASK-001** and review the first step. Saving writes directly to
`ROADMAP.md`. Stop the server with Ctrl+C. The CLI works with the server offline.

`diw init` creates a [starter roadmap](examples/starter.md) and a
[diw.toml](examples/diw.toml) configuration file. Existing files are preserved.
To use another roadmap, pass `--plan path/to/tasks.md` to each command.

### One file per task

For a new project, run these commands in an empty directory.

```sh
diw init --format directory
diw create TASK-001 "Check the first export" --priority P1
diw next --actor alex
diw start TASK-001 --actor alex
diw check
diw serve --port 0
```

Run [`diw check`](docs/cli.md#check-a-project) after manual edits or merges.
Use `diw --project . check --json` in CI to require a valid `.diw` project.

For existing projects, preview `diw import ROADMAP.md --dry-run` before
[importing](docs/cli.md#directory-projects). The original roadmap stays
intact. Read about [storage](docs/storage.md), [task workflow](docs/workflow.md)
and [version compatibility](docs/versioning.md).

### Try it from source

Use Rust 1.85+ with Cargo and Node.js with npm (tested with Node.js 24).
Git enables commit history.
Use `cargo tracker` in place of `diw` when running the CLI from this checkout.

```sh
cargo tracker --plan examples/ROADMAP.md list --ready
npm run demo
```

The [example](examples/ROADMAP.md) has two ready tasks. The demo keeps edits
in `target/diw-demo.md` across runs. [Try completing a task](docs/cli.md)
on a separate copy.

### Build the executable

Both Cargo profiles include the dashboard. From the repository root, run
`cargo build` for a debug binary in `target/debug/` or build a release with

```sh
cargo build --release
```

Cargo runs `npm ci` in `frontend/` on a fresh checkout and rebuilds the
dashboard when its sources change. `npm run package` remains a shortcut
for `cargo build --release --locked`.

Copy `target/release/diw` (Windows uses `diw.exe`) to a directory on your
PATH. It runs without a source checkout, Node.js or Rust. Run `diw --help`
to see the available commands.

To build just the CLI without Node.js, use `cargo build --no-default-features`
or install it with `cargo install --locked --path . --no-default-features`.

## Customize your project

Single-file projects only require a [Markdown roadmap](docs/format.md). Set a project name,
choose which tasks block a release or supply your own artwork in
[diw.toml](docs/generalization.md).

```toml
[project]
name = "My Project"

[release]
exclude_phases = ["Later"]
blocking_priorities = ["P0"]
```

## How it works

- **Write tasks in Markdown.** Add phases, dependencies and acceptance criteria
  in an editor. The CLI and dashboard update status, steps and results in place.
- **Find ready work.** Run `diw list --ready` to see pending tasks whose
  dependencies are complete. Run `diw list --blockers` for release blockers.
- **Coordinate edits.** Pass the latest JSON `version` with `--if-version`.
  Refresh after external edits. [Coding agents](docs/agent.md) can use the same commands.
- **Connect commits.** Put a task ID such as `(TASK-001)` in a commit subject.
  diw reads local history and links GitHub, GitLab and Bitbucket Cloud origins.

See the [source guide](CONTRIBUTING.md#source-guide) and [security policy](SECURITY.md).

## License

[MIT](LICENSE) © 2026 diw contributors.
