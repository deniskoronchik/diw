# Changelog

[Versioning policy](docs/versioning.md) · [Release instructions](CONTRIBUTING.md#release-a-version)

## Unreleased

## 0.2.0

- Create directory tasks with the same pinned properties and dependency
  picker as the task editor. Save the description, acceptance criteria,
  steps and notes with the new task.
- Open the same wider [task editor](docs/graph.md#open-a-task) from the list
  and graph in either roadmap format. The title, task properties and action
  buttons stay visible as you scroll through the details. Choose a status
  beside the priority and save checklist and status changes together. Group and
  release menus highlight the current selection.
- Identify priorities by color across the task editor, list and graph.
  The priority menu also shows the urgency of each level in supported browsers.
- Explore dependencies across groups and phases in the dashboard's
  [Graph view](docs/graph.md). Switch between compact cards and an overview,
  isolate a chain, collapse lanes or open a task for editing. Directory
  projects also show parent and subtask relationships in **Hierarchy**.
- Keep ungrouped tasks ungrouped when editing them from a filtered graph.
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
