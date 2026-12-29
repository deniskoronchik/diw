# Contributing to diw

Start with the [example roadmap](examples/ROADMAP.md). A useful first change
might improve a confusing error message, clarify an example or add a test
for a Markdown edge case.

## Language

Use the project author's preferred language when speaking with them directly.
Use English for all project files and everything committed to Git. This
includes file and directory names, code identifiers, comments, configuration,
documentation, task descriptions, examples and test data.

Write all interface text, commands, options, help text, output, error
messages and Git commit messages in English.

## Development setup

Use stable Rust with Cargo, rustfmt and Clippy, Git, and Node.js 24 with npm.
Run these commands from the repository root.

```sh
rustup component add rustfmt clippy
cargo build
npm run check
```

Cargo installs frontend dependencies on a fresh checkout and builds the
dashboard in its own output directory for each profile. Run
`npm --prefix frontend ci` to refresh dependencies after a lockfile change.
Use `cargo build --no-default-features` for a CLI-only build.

The check builds the TypeScript dashboard, checks Rust formatting and lint
warnings, runs the test suite and reads the example roadmap. Git tests create
temporary repositories. They do not need a remote or a configured author.

Run `cargo build --release --locked` and `npm run smoke` to test a copied release binary in
a temporary directory. CI runs these checks on Linux and Windows.
macOS checks are temporarily disabled in the [CI workflow](.github/workflows/ci.yml).

For a shorter feedback loop, run `cargo test --locked` for Rust changes
or `npm run build` for the dashboard. Use `npm run demo` to try the example.
For experimental writes, follow [the practice workflow](docs/cli.md) on a copy.

## Keep related files current

Before finishing a change, compare the final behavior with the README,
changelog and relevant guides. Search for old names, commands, defaults
and links, including references in examples and tests. Update affected
files together. Leave accurate material alone.

| What changed | What to check and update |
| --- | --- |
| User-visible features, fixes or compatibility | [README](README.md) for discovery and quick start, the relevant guide in `docs/` and [Unreleased](CHANGELOG.md#unreleased) for the user-visible effect. Amend an existing entry for the same change. |
| CLI commands, configuration or initialization | Command help, [CLI guide](docs/cli.md), [single-file settings](docs/generalization.md), [directory settings](docs/storage.md#diwconfigtoml), defaults and starter files in `examples/`, and initialization tests. |
| Dashboard layout or actions | The feature guide, README walkthroughs and any screenshots that now show outdated controls. Capture replacements from the running dashboard with sample data. |
| Agent instructions or task workflows | [Workflow](docs/workflow.md), [agent guide](docs/agent.md), relevant `SKILL.md` files and supporting metadata in `.agents/skills/`. |
| API, roadmap formats or storage | CLI and web responses, [dashboard types](frontend/src/plan.ts), [format](docs/format.md), [storage](docs/storage.md), [versioning](docs/versioning.md), migration instructions and compatibility tests. Preserve released fixtures. |
| Access to files, network or project data | [Security guidance](SECURITY.md), affected setup instructions and tests for access boundaries. |
| Dependencies, build or release process | Manifests and matching lockfiles, scripts, CI workflows, development setup and release instructions. |

Verify changed commands on a sample project and check links, heading anchors
and images in the rendered pages. Rebuild before checking embedded guides.
`diw agent` and `diw init --agent` use `docs/agent.md`, and `diw customize`
uses `docs/customize.md`. Review the diff and new files together so that
every referenced asset is included.

Documentation-only edits and internal refactors with unchanged behavior
normally need no changelog entry. Preserve published entries and change
the application version only during the [release process](#release-a-version).

## Release a version

1. Choose the [application version](docs/versioning.md#application-releases).
   Set `package.version` in `Cargo.toml` and run `cargo check` to refresh
   `Cargo.lock`. Review the lockfile diff.
2. Move the relevant [changelog](CHANGELOG.md) entries under a heading
   such as `## 0.1.0`. Keep `## Unreleased` for subsequent changes. Describe
   breaking changes and any explicit migration steps.
3. Run `npm run check`, `npm run package` and `npm run smoke`. Commit the
   release changes and verify the [compatibility checks](docs/versioning.md#release-checks)
   on each platform enabled in CI.
4. From the clean release commit, run `npm run release:tag`. This creates
   a local annotated tag such as `v0.1.0`. Inspect it with `git show v0.1.0`.
   The command never pushes or replaces a tag.
5. When ready to publish, push that specific tag to the release remote.
   CI checks that the tag matches Cargo and the changelog before building.
   Wait for all platforms to pass before distributing binaries.
6. Write an English description for every GitHub Release. Summarize the
   main changes for users and link to that version's changelog entry in
   the tagged source. Highlight any breaking changes, required migration
   steps and known limitations.
7. Explain how to install the release on each supported platform and
   verify any downloads with the published checksums. Before publishing,
   check the description against the tag, attached files and CI results.

## Source guide

| Path | Responsibility |
| --- | --- |
| [build.rs](build.rs) | Build dashboard assets for Cargo to embed in the executable |
| [build/version.rs](build/version.rs) | Identify the build and embed Windows version information |
| [src/main.rs](src/main.rs) | Select the roadmap, run the CLI or bind the local server |
| [src/config.rs](src/config.rs) | Read project settings, resolve the roadmap and validate release rules and artwork |
| [src/plan.rs](src/plan.rs) and [src/plan/](src/plan) | Parse task blocks, validate dependencies, compute progress and edit Markdown |
| [src/storage.rs](src/storage.rs) | Check file versions, serialize writers and replace the file |
| [src/history.rs](src/history.rs) | Match commit subjects and resolve manual links in local Git history |
| [src/cli.rs](src/cli.rs) and [src/cli/](src/cli) | Handle commands and format text and JSON responses |
| [src/web.rs](src/web.rs) | Serve the embedded dashboard and configured artwork and handle local API requests |
| [frontend/src/](frontend/src) | React views, task editor, API types and CSS |
| [tests/](tests) | CLI integration tests and compatibility data |

Both interfaces go through `Store`. A read parses the Markdown and attaches
local commit history. A write checks the version, applies the change, parses
the result and checks the original file again before replacing it. Keep
format rules in Rust. Review the [TypeScript types](frontend/src/plan.ts)
when changing JSON.

## Proposing a change

1. For a bug, share a minimal roadmap and the command or clicks that reproduce
   it. Use [private reporting](SECURITY.md) for security issues.
2. Keep the change focused. Include tests for new behavior and
   [keep related files current](#keep-related-files-current). Avoid
   including local plans, logs and build output.
3. For file edits, check that unrelated text, line endings and prior results
   survive. For dashboard changes, try both narrow and wide layouts.
4. In the pull request, explain the user-visible effect, what you tested and
   any compatibility trade-offs.

Treat contributors with respect, discuss specific behavior and give feedback
that another person can act on. Contributions are licensed under [MIT](LICENSE).
