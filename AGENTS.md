# diw project rules

## Language

Communicate with the project author in their preferred language. If they
have not specified a preference, use the language of their message.

Use English for all project files, interfaces, commands, commit messages
and everything else added to Git, regardless of the conversation language.
Follow the [project language policy](CONTRIBUTING.md#language).

## Scope and approval

- Get explicit approval before major architectural changes, such as splitting
  the application into services, replacing the core stack or changing how
  project data is stored. Explain the proposal, rationale, affected areas
  and alternatives before implementation.
- Create or change modules, shared components and functions and perform local
  refactoring within the current architecture without separate approval.
- For multi-step work, outline the steps and how to verify the result.
  State relevant assumptions and clarify ambiguities that would materially
  change the outcome.
- Keep changes focused. Follow local style, preserve unrelated work and
  remove code made obsolete by your change. Commit only when authorized.

## Local development

- Keep local test projects, experiments and intermediate files in purpose-specific
  subdirectories under the repository's `.dev/` directory, such as
  `.dev/playground/<project>/` and `.dev/snapshots/<project>/`.
- Keep `.dev/` ignored by Git. Never stage or commit its contents.

## Code organization

- Choose the simplest design that meets the request. Keep modules cohesive,
  name them after their responsibility and expose only what callers need.
  Use named types when positional values would obscure their meaning.
- Keep roadmap parsing, validation and progress calculations in Rust.
  Route CLI and dashboard edits through `Store` in `src/storage.rs`.
  Keep presentation logic separate from these shared rules.
- When changing JSON responses, check the CLI, web API and
  [dashboard types](frontend/src/plan.ts) for compatibility.

## Roadmap integrity

- Preserve task IDs, dependencies, evidence, unrelated Markdown and line
  endings during edits unless the requested change affects them.
- Retain version checks and writer coordination. On a stale write, re-read
  the current task and reassess the edit before retrying.

## Versioning and backward compatibility

- Follow the [versioning policy](docs/versioning.md). Keep application
  releases, storage schemas, public API versions and edit revisions independent.
  The existing JSON `version` is a concurrency token.
- Preserve single-file roadmaps. For the directory format, use one
  project-wide `schema_version` in Git-tracked `.diw/metadata.toml`. Check it
  before parsing project data. Never infer a schema from the directory name.
- Keep all released formats readable and migratable indefinitely. Allow
  lossless edits to the current and immediately preceding directory schemas.
  Require explicit migration for older schemas or incompatible operations.
- Never migrate on open or ordinary save. Reject writes to unknown, invalid
  or mixed schemas. Preserve unknown optional data and unrelated formatting.
- For incompatible storage or semantic changes, increment the schema and
  ship a documented, tested migration from the preceding schema. Back up,
  stage and validate the changes before publishing metadata last.
- Keep released fixtures unchanged. Test compatibility, failed migrations
  and recovery across the CLI and dashboard before releasing format changes.

## Documentation and skills

- Keep the dashboard launch command `diw serve`. The optional `project.docs`
  setting in `diw.toml` or `.diw/config.toml` selects the documentation
  folder relative to the project root. See [Docs](docs/documentation.md).
- Before finishing any change, follow the
  [file maintenance checklist](CONTRIBUTING.md#keep-related-files-current).
  Check `README.md`, `CHANGELOG.md` and the relevant guides in `docs/` against
  the final behavior. Update affected files in the same change.
- Record user-visible features, fixes and compatibility changes under
  `## Unreleased` in `CHANGELOG.md`. Revise an existing entry when refining
  the same feature. Keep published entries intact. Change the application
  version only as part of a release.
- Write and review an English description for every GitHub Release before
  publishing it. Follow the [release checklist](CONTRIBUTING.md#release-a-version).
- When a documented workflow changes, update the relevant `SKILL.md` and
  supporting files in `.agents/skills/`. Use
  [Maintain Release Plan](.agents/skills/maintain-release-plan/SKILL.md) for
  roadmap structure and [Track Release Tasks](.agents/skills/track-release-tasks/SKILL.md)
  for progress, status and evidence.

## Verification

- Reproduce bugs, fix the root cause and add a regression test when practical.
  Keep Rust unit tests close to the module and integration tests in `tests/`.
- Run checks appropriate to the change from the repository root.
  Use `cargo test --locked` for Rust, `npm run build` for the dashboard and
  `npm run check` for the full suite. Check dashboard layout changes at both
  narrow and wide viewport widths.
- Test roadmap writes on a copy and inspect the resulting diff. Review all
  changes for regressions, edge cases and missing coverage. Report what you
  verified, any checks you could not run and remaining risks.
- Review the final diff and untracked files for missing guides, images,
  tests or examples. Verify changed links, commands and screenshots. Mention
  any affected files you could not update or verify in the final report.
