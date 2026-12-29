# Explore the task graph

Run `diw serve`, open the printed URL and select **Graph** next to **List**.
Each horizontal lane contains one group in a directory project or one
phase in a [single-file roadmap](format.md). Tasks without a group appear
in **Ungrouped**.

![Compact cards in dark mode with dependencies across the Notes API, Sync and Editor groups](dashboard-graph.png)

## Follow a dependency chain

From the source checkout, run `npm run demo` to try a local copy of
`examples/ROADMAP.md`. The demo keeps changes between runs.

1. Select **Graph** and find **EXP-002** in the **Export notes** lane.
2. Hover over the card to highlight its immediate neighbors. Select it to
   highlight the chain **EXP-001 → EXP-002 → DOC-001**. The arrow into
   **DOC-001** means the guide depends on the line-break fix.
3. Choose **Focus chain** to isolate that chain. **EXP-003** shares a
   prerequisite with **EXP-002** but belongs to a separate branch.
4. Choose **Back to results** to restore the previous graph. Press Escape
   or click the background to clear the selection.

## Create a task

In a directory project, choose **New task**. Enter a unique task ID and
title at the top. The selected group is filled in for you. Use the same
property controls as in the task editor to change the priority, assignee,
group or release, search for dependencies and select tags.

Add a description, use **+ Add criterion** for each expected outcome and
**+ Add step** for each action. Notes can include links and context. Use
`###` or deeper headings within descriptions and notes because `##`
starts a task section.

Choose **Create task** to save everything in one Markdown file. New tasks
start in **To do**. Open the saved task to change its status or record
verification. **Cancel** discards the draft.

## Open a task

Select a row in **List**, or select a card in **Graph** and choose
**Open task**. Selecting the same card twice also opens it. Both roadmap
formats use the same editor. The task ID and title stay at the top, with
**Status**, **Priority** and the other task properties pinned just below.
**Cancel** and **Save changes** stay at the bottom as you scroll through
the description, steps and results. Each dependency
shows its ID, title and status, even outside the current filter.

Choose **Status** beside **Priority** above the description. The menu
uses the graph's status colors. If a change needs a name or reason, the
field appears below the properties. Review the criteria, edit steps and
link commits. **Save changes** submits the edits together.
**Cancel** discards the draft. If another writer changed the project,
refresh and review the current task before applying your changes again.

Single-file roadmaps store acceptance text without a separate description.
Directory tasks can include a description, checklist criteria and notes.
In directory projects, the labeled fields above **Description** let you
edit the priority, assignee, group, release and dependencies. Group and
release menus show full names and mark the current selection. Group colors
match the graph lanes.
Select the chain icon to search for dependencies by ID or title. Check or
clear tasks, then choose **Done** to return to the draft. The tag icon
opens the project's registered tags. Both icons show the selection count.
Use **Save changes** to apply the draft. See [task lifecycle](workflow.md#task-lifecycle)
for the available transitions.

## Read the connections

| View | Arrow direction | Available in |
| --- | --- | --- |
| Dependencies | Prerequisite → task that requires it | Both formats |
| Hierarchy | Parent → subtask | Directory projects |

Single-file roadmaps always show dependencies. In a directory project,
switch between the two views to inspect different relationships. A subtask
stays in its own group even if its parent is in another group. Use
`depends_on` to require another task to finish first. The `parent` field
alone has no effect on [readiness](workflow.md#blockers-and-dependencies).

Search and filters apply to both **List** and **Graph**. The heading counts
matching tasks. The graph also shows their immediate neighbors in muted
colors and reports how many fall outside the filters in the footer.
**Focus chain** can include more distant tasks outside the results.

## Navigate a large plan

- **Cards** shows a status icon and title above the task ID, priority and
  status. Priority codes use the same colors as the list and task editor.
  P0 is red (critical), P1 orange (high), P2 blue (normal) and P3 slate
  (low). **Overview** uses smaller nodes with IDs and icons. Select a
  node to see the full title.
- Drag the background or scroll to pan. Use **−** and **+** to zoom,
  select the percentage to return to 100%, or choose **Fit** to see the
  whole graph. **Full screen** expands the graph within the dashboard.
- Select the **cross-group links** or **cross-phase links** count to hide
  links within lanes. Select it again to restore them.
- Select a lane heading to collapse or expand it. A collapsed lane shows
  incoming and outgoing counts. When both ends are collapsed, the source
  lists each destination and its link count. Select a destination to
  expand it. **Collapse all** and **Expand all** apply to the visible lanes.
- Use the moon button to switch the graph between light and dark themes.

The browser remembers the task view, connection mode, card density,
graph theme and collapsed lanes for the project at the current dashboard
address. A different port has separate browser settings. These choices
leave the roadmap unchanged.
