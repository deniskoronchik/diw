# Customize the dashboard

Run `diw serve`, open the printed URL and select **Customize** next to
Refresh. Preview your changes and choose Save. Reset to defaults changes
the preview until you save. Cancel leaves your files untouched.

## Settings file

- Single Markdown roadmap — `diw.toml` or the file selected by `--config`.
- Directory project — `.diw/config.toml`.

To edit by hand, update the existing sections or add them if missing.
After saving the file, select Refresh in the dashboard.

```toml
[project]
name = "Notebook"
# docs = "docs"

[appearance]
title = "Export roadmap"
subtitle = "Spring release"
accent = "#0b9584"
# logo = ".diw/logo.svg"
# favicon = ".diw/favicon.png"
# banner = ".diw/banner.webp"
# mascot = ".diw/mascot.png"
```

## Documentation

Set `docs = "docs"` under `[project]` in the settings file to enable **Docs**.
Choose an existing subfolder relative to the project root, such as
`"guides/manual"`. For directory projects this is relative to the folder
containing `.diw/`. Omit the key to hide Docs.

Run `diw serve` as usual or select **Refresh** on the board if it is already
running. Open **Docs** to browse Markdown, follow links and jump to headings.
Select **Edit** to change the source, **Preview** to check it and **Save**
to update the file. **Board** returns to the task list.

## Artwork

Choose **Browse** next to any image to pick a file from your computer.
The browser previews it locally. **Save** copies each selected file into
`.diw/artwork/` with a unique name and records the relative path in the
settings file. Use SVG, PNG, JPEG, WebP, GIF or ICO up to 10 MiB each.

To reuse a file already in the project without copying it, enter its path
relative to the project root. With `--config`, the root is the folder
containing that file.

- Banner — recommended 2400 × 400 px (6:1). The image fills the heading
  area and crops from the center. Keep the subject near the center and
  leave text to the title and subtitle fields.
- Logo — square, 128 × 128 px or SVG.
- Favicon — square, 32 × 32 px or SVG, for the browser tab.
- Mascot — transparent PNG or SVG, about 512 × 512 px. It appears on the
  right and hides on screens 760 px wide or narrower.

These are suggested sizes. Select × beside an image to stop using it.
Replacing or removing an image leaves the previous file in place.
When sharing your project, include the referenced files with the settings.
