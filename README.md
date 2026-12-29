# diw (Development in Writing)

**Keep your roadmap in Git.** diw is a local task tracker for developers and
coding agents. Its dashboard and CLI read and write the same Markdown files.
Review a task’s acceptance criteria, code changes and verification notes
in the same pull request.

[Features](#features) · [Quick start](#quick-start) · [Example roadmap](examples/ROADMAP.md) · [Configuration](docs/generalization.md) · [CLI](docs/cli.md) · [Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md)

![Notebook dashboard showing release progress and six tasks with their priorities and statuses](docs/dashboard.png)

## Features

- **Markdown roadmaps.** Keep a [single file](docs/format.md) or use
  [one file per task](#one-file-per-task) in `.diw/`.
- **[Task graph](#explore-task-connections).** Trace dependencies across groups and phases.
- **[Task creation](docs/graph.md#create-a-task).** In directory projects, add a description, acceptance criteria, dependencies, steps and notes in one form.
- **[Task details](docs/graph.md#open-a-task).** Change status beside the priority and review criteria and dependencies from the list or graph.
- **[Work queue](docs/workflow.md#choosing-the-next-task).** Find ready tasks and release blockers.
- **[Progress tracking](#how-it-works).** Check off steps, record results and link Git commits.
- **[Coding agents](#give-your-agent-the-workflow).** Share task instructions and use the CLI’s JSON output.
- **[Project docs](#open-documentation-on-the-board).** Browse, preview and edit Markdown alongside tasks.
- **[Dashboard customization](#customize-your-project).** Preview your logo, accent color, banner and mascot.

## Quick start

The standalone executable includes the CLI, dashboard, starter files and
agent instructions.

- **Windows x64** — Download the ZIP and its `.sha256` file from the
  [latest release](https://github.com/deniskoronchik/diw/releases/latest).
  Compare the hash from `Get-FileHash .\diw-*.zip -Algorithm SHA256` in
  PowerShell with the checksum, then extract `diw.exe` to a folder on your PATH.
- **macOS and Ubuntu** — [Ask a coding agent to install diw](#install-with-a-coding-agent)
  or [build it yourself](#build-the-executable).

Try these commands in an empty directory. If you keep the executable in
that directory, use `.\diw.exe` in PowerShell or `./diw` on macOS and Linux.

```sh
diw init
diw list --ready
diw show TASK-001 --json
diw serve
```

Open the URL printed in your terminal. Select **Ready to start**,
open **TASK-001** and review the first step. Saving writes directly to
`ROADMAP.md`. Stop the server with Ctrl+C. The CLI works with the server offline.

Running `diw` alone prints the same help and examples as `diw help`.
Only `diw serve` starts the dashboard. Use
`diw help init` or `diw help serve` to see options for a specific command.
Run `diw --version` to identify your build. The dashboard shows the same
version under the project name.

`diw init` creates a [starter roadmap](examples/starter.md) and a
[diw.toml](examples/diw.toml) configuration file. Existing files are preserved.
To use another roadmap, pass `--plan path/to/tasks.md` to each command.

### Install with a coding agent

On macOS or Ubuntu, paste this prompt into a coding agent that can run
terminal commands on your machine and access GitHub.

```text
Build and install diw from https://github.com/deniskoronchik/diw for my user.
Detect my OS and shell. Check for Git, stable Rust with Cargo, Node.js 24
with npm, and the native build tools (Xcode Command Line Tools on macOS
or build-essential on Ubuntu). Install missing prerequisites. Ask before
using sudo or replacing an existing installation.

Clone the latest published release tag into a temporary directory.
From the repository root, run cargo build --release --locked with the
dashboard enabled. Install target/release/diw in ~/.local/bin and add
that directory to my shell's PATH if needed.

In a fresh shell, verify command -v diw and diw --version against the tag.
Run diw init and diw list --ready in a new temporary directory. Leave my
projects untouched. Report the installed path, version and test result.
```

### Give your agent the workflow

Paste this into the chat or add it once to the project's `AGENTS.md`,
`CLAUDE.md` or equivalent instructions.

> We track tasks with diw. Run `diw agent` from the project root and follow
> its workflow for planning, implementation and progress reports.

Try asking “Which tasks are ready and what would you verify first?” Then
ask “Implement TASK-001, verify it, record the result and stop.” For an
existing project, use a real task ID. [Install a project skill](docs/generalization.md#add-agent-instructions)
with `diw init --agent codex` or `diw init --agent claude` if you prefer
to keep a copy of the instructions in Git.

### Explore task connections

Run `diw serve` and switch from **List** to **Graph**. Select a card to
highlight its prerequisites and the tasks that depend on it. Choose
**Focus chain** to follow those links across groups or phases. Choose
**Open task** to review and edit the task.

![Task graph showing dependencies across the Notes API, Sync and Editor groups](docs/dashboard-graph.png)

In this 100-task example, **Auto save** in Editor depends on **Update note**
in Notes API. [Follow a dependency chain](docs/graph.md#follow-a-dependency-chain)
in the smaller Notebook demo.

Use **Overview** for a large plan. Directory projects also support
**Hierarchy** for subtasks. See the [task graph guide](docs/graph.md)
for details.

### Open documentation on the board

Add the following key to the existing `[project]` section of `diw.toml`
or `.diw/config.toml` and choose a folder under the project root.

```toml
[project]
docs = "docs"
```

Run `diw serve` as usual and open **Docs**. Browse nested Markdown files,
follow links, jump to headings and view images. Use **Edit**, **Preview**
and **Save** to update a file in place. See the [documentation guide](docs/documentation.md)
for paths, links and concurrent edits.

### Choose the dashboard port

| Command | Behavior on `127.0.0.1` |
| --- | --- |
| `diw serve` | Try 8787, then choose a free port if busy. |
| `diw serve --port 9000` | Use exactly 9000 or report a conflict. |
| `diw serve --port 0` | Ask the operating system for any free port. |

### One file per task

For a new project, run these commands in an empty directory.

```sh
diw init --format directory
diw create TASK-001 "Check the first export" --priority P1
diw next --actor alex
diw start TASK-001 --actor alex
diw check
diw serve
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
cargo build --release --locked
```

Cargo runs `npm ci` in `frontend/` on a fresh checkout and rebuilds the
dashboard when its sources change. After pulling dependency changes into
an existing checkout, run `npm --prefix frontend ci`. `npm run package` remains a shortcut
for `cargo build --release --locked`.

Copy `target/release/diw` (Windows uses `diw.exe`) to a directory on your
PATH. It runs without a source checkout, Node.js or Rust. Run `diw --help`
to see the available commands.

To build just the CLI without Node.js, use `cargo build --no-default-features`
or install it with `cargo install --locked --path . --no-default-features`.

## Customize your project

![Notebook dashboard with a mountain banner, paper plane and teal accent](docs/dashboard-custom.png)

Select **Customize** next to Refresh to preview your project name, title,
subtitle, accent color and artwork. Choose images with **Browse**. **Save**
copies them into `.diw/artwork/` and records their relative paths in
`diw.toml` for a single
[Markdown roadmap](docs/format.md) or `.diw/config.toml` for a directory
project. Run `diw customize` for the [offline guide](docs/customize.md).

To recreate the customized dashboard, choose files from [the example artwork](examples/artwork).
Use `logo.svg` for both icons, `banner.svg` for the banner and
`plane.svg` for the mascot. Set the accent to
`#0b9584`. For your own banner, start with **2400 × 400 px** and keep the
subject centered so it stays visible on narrow screens.

You can also [edit the settings file](docs/generalization.md#configure-the-dashboard)
directly. For a single-file project, the following settings name the project
and choose which tasks block a release.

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
