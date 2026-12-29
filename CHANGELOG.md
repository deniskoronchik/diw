# Changelog

[Versioning policy](docs/versioning.md) · [Release instructions](CONTRIBUTING.md#release-a-version)

## Unreleased

- Set `project.docs` in TOML to browse, preview and edit Markdown from
  the dashboard. Follow links, jump to headings and view images in **Docs**.
- Preview and save dashboard settings with **Customize**. Choose images
  with **Browse** to copy them into the project on save. Run `diw customize`
  for offline instructions and recommended artwork sizes.

## 0.1.0

- Track tasks in a single Markdown roadmap or an opt-in `.diw/` directory
  with schema 1. Preview imports, keep the original files and recover
  interrupted imports.
- Use the CLI or the embedded local dashboard to inspect dependencies,
  update progress and review completed work. Both interfaces check for
  concurrent edits.
- Run `diw agent` for the bundled workflow or install it with `diw init --agent`.
- Check the installed version with `diw --version`, in the dashboard header
  or in the Windows executable properties.
