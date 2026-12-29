# Configure a diw project

[Quick start](../README.md) · [TOML template](../examples/diw.toml) · [Roadmap format](format.md) · [CLI reference](cli.md)

For directory projects use [`.diw/config.toml`](storage.md#diwconfigtoml).
The settings below apply to single-file projects.

A single-file project only needs a [Markdown roadmap](../examples/starter.md). diw reads
`ROADMAP.md` in the working directory by default. The dashboard and CLI use the
same file, release rules and version.

## First session

Run these commands in a project directory with the [standalone executable](../README.md#build-the-executable)
on your PATH.

```sh
diw init
diw list --ready --json
diw show TASK-001 --json
diw serve
```

In an empty directory, `init` creates a starter roadmap with two tasks and
a commented `diw.toml`. Repeating it preserves existing files. If you have
a compatible roadmap already, skip initialization. The first task in the
starter plan is ready. Finishing it makes the second task available.

To try the template on the bundled example from the source checkout, run
`cargo tracker --config examples/diw.toml summary --json`. The unmodified
example counts all six tasks, with one complete and two ready.

## Select a project

If you already have a project configuration under another name, rename it
to `diw.toml` in the same directory or pass its path with `--config` on every
command. Your roadmap and artwork can stay where they are.

| Input | Resolution |
| --- | --- |
| No options | Prefer a directory project in `./.diw/`. Otherwise use `./diw.toml` or built-in defaults. |
| `--project PATH` | Select a directory project under `PATH/.diw/`. |
| `--config PATH` | Read this file instead. Its directory becomes the project root. |
| `project.roadmap` | Resolve from the project root. Defaults to `ROADMAP.md`. |
| `project.docs` | Optional [documentation folder](documentation.md) under the project root. |
| `--plan PATH` | Override the roadmap for this command. Resolve from the current working directory. |
| Artwork paths | Resolve inside the project root, even when the roadmap lives elsewhere. |

For example, run both commands from a parent directory to select the same project.

```sh
diw --config ./project/diw.toml summary --json
diw --config ./project/diw.toml serve
```

`init --plan PATH` creates only the requested roadmap unless you also ask for agent
instructions. It leaves configuration alone. A missing explicit configuration
file is an error for read, write and serve commands.

## Configure the dashboard

Select **Customize** next to Refresh or run `diw customize` for the
[offline guide](customize.md). The editor previews the project name, title,
subtitle, accent and images before saving. **Reset to defaults** clears
the overrides in the preview. Choose **Save** to apply the reset or
**Cancel** to keep your current settings. The editor leaves task files,
release rules and image files intact.

The editor uses the active configuration file. This is `diw.toml` or the
selected `--config` file for a single roadmap and `.diw/config.toml` for a
directory project. A first save can create a missing default settings file.
If the project changes while you edit, cancel, refresh and review the new
settings before trying again.

The smallest customization is a project name.

```toml
[project]
name = "My Project"
```

The following example works with a standard roadmap. Uncomment image settings
only after adding the corresponding files.

```toml
[project]
name = "My Project"
roadmap = "ROADMAP.md"
# docs = "docs"

[appearance]
title = "Release tracker"
subtitle = "Milestone 1"
accent = "#0b9584"
# logo = ".diw/logo.svg"
# favicon = ".diw/favicon.svg"
# banner = ".diw/banner.webp"
# mascot = ".diw/mascot.png"

[release]
exclude_phases = ["Later"]
blocking_priorities = ["P0", "P1"]
```

| Setting | Effect |
| --- | --- |
| `project.name` | Header and browser tab. Defaults to the project directory name. |
| `appearance.title` | Main heading and browser tab. Defaults to “Release tracker”. |
| `appearance.subtitle` | Optional line above the heading. Empty by default. |
| `appearance.accent` | Six-digit hex color. Controls and progress indicators use contrasting shades. |
| `appearance.logo` and `appearance.favicon` | Separate header and tab images. Each defaults to the diw icon. |
| `appearance.banner` | Centered background behind the live heading, percentage and progress bar. Start with 2400 × 400 px (6:1). The edges crop to fill the available space. |
| `appearance.mascot` | Independent image to the right of the heading. Hidden at widths up to 760 px. |

Use **Browse** to choose an image from your computer. The browser previews
it locally and shows the banner's actual dimensions. **Save** copies selected
files into `.diw/artwork/` with unique names. Use SVG, PNG, JPEG, WebP, GIF
or ICO up to 10 MiB each. You can also enter a relative path to reuse an
existing project file without making a copy.
The server serves the configured images at `/artwork/logo`, `/artwork/favicon`,
`/artwork/banner` and `/artwork/mascot`. The preview also reads unsaved image
paths inside the project via `POST /api/appearance/preview`.
Keep files inside the project. Absolute paths, parent traversal and symlinks
that resolve outside the project are unsupported. The dashboard listens on
`127.0.0.1`. It tries port 8787 first and picks a free port if that one is
busy. Use `diw serve --port 9000` to require a specific port, or
`diw serve --port 0` to request any free port. Open the URL it prints.

## Define the release

By default **every phase counts** and every unfinished **P0** task in scope
blocks release. Use exact phase IDs in `exclude_phases`. All phases accept
P0, P1 and P2. Set `blocking_priorities = []` to disable priority-based blockers.

Each in-scope task counts once. Two completed steps out of three give 66%
step progress while the task stays unfinished. A task marked `blocked` needs
a reason. A task marked `todo` is ready when all dependencies are done,
including dependencies in excluded phases.

For example, with the settings above, an unfinished P1 task in a phase called
`Core` counts as a release blocker. The same task in `Later` does not. You can
still inspect it with `diw list --phase Later` or `diw list --all`.

```sh
diw summary --json
diw list --blockers --json
diw list --ready --json
diw list --all --priority P2 --json
```

The dashboard reads the same counts, phase inclusion and per-task blocker flags
as the CLI. Click **Refresh** after editing the configuration. The version
covers the entire Markdown file, the selected path and the effective settings.
A stale write is rejected. Re-read the task before retrying.

## Migrate an existing roadmap

1. Copy your Markdown file into an isolated directory and run
   `diw --plan PATH list --all --json`.
2. Point `project.roadmap` at that file. List previously deferred phase IDs in
   `release.exclude_phases`. Set `blocking_priorities` to the priorities you used.
3. Compare task IDs, dependencies, step progress, evidence, commit links and
   totals against the old plan. Inspect a completed task with `diw show ID --json`.
4. Run `diw serve` and compare the summary. Make a trial edit on the copy,
   inspect the Markdown diff and check it with the CLI.

diw reads the existing task format directly. Manual commit hashes stay in
Markdown. Automatic commit links require the relevant local Git history.

## Add agent instructions

Run `diw agent` to print the [bundled workflow](agent.md) even before
initialization. It reads no project data and writes no files. Give your
agent [the short instruction](../README.md#give-your-agent-the-workflow)
and the same project selectors you use. If diw is outside PATH, include
the executable path in that instruction.

To keep a project copy, choose one command or repeat for several tools.
Existing files are preserved, including host instructions such as `AGENTS.md`
and `CLAUDE.md`.

| Command | Destination |
| --- | --- |
| `diw init --agent codex` | `.agents/skills/diw/SKILL.md` |
| `diw init --agent claude` | `.claude/skills/diw/SKILL.md` |
| `diw init --agent generic` | `.diw/AGENT.md` |

After installation, tell the agent to read the listed file and follow it
for diw tasks. You can put that sentence in the project's shared agent
instructions. Repeating `init` keeps local customizations. After upgrading
diw, compare the installed file with `diw agent` to review changes.
