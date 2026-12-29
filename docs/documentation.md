# Documentation on the board

Use **Docs** to read and edit existing Markdown files alongside your tasks.
The dashboard works with the original files in your checkout.

## Connect a folder

Choose the active settings file.

| Project | Settings | Base for the documentation path |
| --- | --- | --- |
| Single roadmap | `diw.toml` or the file selected with `--config` | Directory containing that file |
| Directory project | `.diw/config.toml` | Project root containing `.diw/` |

Add the `docs` key to the existing `[project]` section. Create the section
if it is missing. This example opens the project's `docs/` folder.

```toml
[project]
docs = "docs"
```

Choose an existing subfolder such as `"handbook/user-guide"`. The dashboard
skips names beginning with a dot, symbolic links, junctions and the active
roadmap. Absolute paths and paths containing `..` are unavailable.

Run `diw serve`, open the printed URL and select **Docs**. If the dashboard
is already running, select **Refresh** on the board after changing the
configuration. Remove the key to hide Docs. **Customize** preserves it.

Older single-file clients with strict TOML parsing reject unfamiliar keys.
Upgrade those clients before enabling `project.docs` in a shared configuration
or use a separate settings file selected with `--config`.

## Read and navigate

Docs opens `README.md`, then `index.md` if present, falling back to the
first file in path order. Browse folders or filter by file name on a wide
screen. Use the file selector on a narrow screen. Reload documentation to
pick up files added from another editor. **Board** returns to the selected
task view, either **List** or [**Graph**](graph.md).

An existing Markdown table of contents works through heading links.
**On this page** also lists headings when the document has at least two.
Use GitHub-style heading anchors such as `#getting-started`. The browser
address includes the selected document and heading, so you can bookmark
them or use Back and Forward.

![Docs with a file tree, rendered Markdown and a heading outline](dashboard-docs.png)

```md
[Getting started](#getting-started)
[Setup guide](guides/setup.md#requirements)
![Overview](images/overview.png)
```

Relative links and image paths start at the current file's folder. A leading
slash starts at the configured documentation folder. Local paths must stay
inside it. Supported images include PNG, JPEG, GIF, WebP, SVG and ICO.
External web links open in a separate tab. Remote HTTP and HTTPS images
load from their original hosts. Raw HTML is displayed as text.

## Edit and save

Select **Edit** to change UTF-8 Markdown. Use **Preview** to check the
rendered page and **Write** to return to the source. Save with **Save** or
Ctrl+S (Cmd+S on macOS) in the editor. **Cancel** discards your draft after
confirmation. Creating, renaming and deleting files stays in your file manager.

Each document has a separate revision. Saving a document leaves task
revisions unchanged. If someone else saves the file first, your draft
stays in the editor. Copy it, reload documentation and reconcile the
changes with the latest version before saving again.

The pending file doubles as a writer lock. If a save is interrupted, stop
writers and compare the original with its sibling lock file, for example
`.guide.md.lock`. Preserve any pending edits before removing a stale lock.
