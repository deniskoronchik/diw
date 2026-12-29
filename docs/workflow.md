# Task workflow in diw

[Directory storage](storage.md) · [Versioning](versioning.md) · [Current CLI](cli.md)

This workflow applies to directory schema 1. For single-file projects,
use the [roadmap format](format.md) and [CLI guide](cli.md).

Work flows through one continuous queue. The project author sets priorities
and organizes groups. Developers and agents can take available work, verify
it and either finish it themselves or ask for review.

## Planning work

Create a task with an ID, a title and `status = "todo"`. The title alone can
describe the work. Neither a checklist nor an estimate is required to start.
See the [example task files](storage.md#tasks).

| Decision | Field | Effect |
| --- | --- | --- |
| How urgent is it? | `priority` | P0 critical, P1 high, P2 normal (default), P3 low |
| Which area owns the work? | `group` | One optional group. Its order breaks priority ties. |
| How can people find it? | `tags` | Any number of [registered tags](storage.md#tag-registry) across groups |
| Who is responsible? | `assignee` | An optional developer or agent. Others skip the task during automatic selection. |
| What must finish first? | `depends_on` | Every listed task must reach `done`. |
| Which delivery includes it? | `release` | Optional scope for reporting release progress and blockers |

Use a checklist for steps performed as part of the task. Use a separate task
with `parent` when work needs its own owner, priority or status. To require a
subtask before another task starts, declare the dependency explicitly.

## Task lifecycle

| From | Action | To | Required outcome |
| --- | --- | --- | --- |
| `todo` | Start | `in_progress` | Check readiness and claim the task in one write. |
| `in_progress` | Request review | `review` | Record the work and verification for the reviewer. |
| `in_progress` | Finish directly | `done` | The assignee verifies completion. |
| `review` | Request changes | `in_progress` | Record what needs to change and keep the assignee. |
| `review` | Accept | `done` | The reviewer confirms completion. |
| `todo`, `in_progress`, `review` | Cancel | `cancelled` | Record a reason and preserve prior work. |
| `done`, `cancelled` | Reopen | `todo` | Keep previous evidence, results, feedback and commit links. |

The assignee chooses whether to request review. A task awaiting review stays
out of the work queue until the reviewer accepts it or requests changes.
For example, after a reviewer reports a missing CRLF case, the assignee
fixes it and records the new test result before resubmitting or finishing.

Before entering `done`, check every existing item under `## Acceptance criteria`
and `## Steps`, describe the change under `## Result` and record observed
verification under `## Verification`. A task without a checklist still needs
a result and evidence. When finishing reopened work, add current evidence
and retain earlier results.

In the [dashboard editor](graph.md#open-a-task), choose **In review** or
**Done** on an active task to enter the change and verification. Previous
entries remain available. On a task in review, select **Done** to accept
or **In progress** to request changes with feedback. Select **To do** and
save to reopen a closed task before editing its checklist.

### Blockers and dependencies

Use `blocked = true` and a nonempty `blocked_reason` for an explicit impediment
on an open task. Clearing the block clears its current reason and preserves
the status, assignee and work already recorded. For example, an interrupted
review resumes in `review`.

A dependency causes a wait until it is `done`. Cancellation never satisfies
a dependency. If a prerequisite is reopened, keep the dependent task's
status and show the wait again for open work. Recheck both manual blocks
and dependencies before starting, resuming, submitting or completing work.
Resolving one cause never clears the other.

### Board views

Compute these views on read. They can overlap. An open task has status
`todo`, `in_progress` or `review`.

| View | Rule |
| --- | --- |
| Backlog | All `todo` tasks, including assigned or blocked ones |
| Ready | `todo`, no manual block and all dependencies done |
| Waiting | Open tasks with at least one unfinished dependency |
| Blocked | Open tasks with a manual block |
| Active | `in_progress` or `review` |
| Completed | `done` |

Cancelled tasks remain searchable by status. A release blocker is an open
task in the release with a configured blocking priority. It can also be ready.

In the [task graph](graph.md), a card shows **Blocked** before **Waiting**
when both apply. Choose **Open task** to inspect the manual reason and
the prerequisites together. Switch to **Hierarchy** to trace `parent`
relationships independently of readiness.

## Choosing the next task

An explicit instruction from the author takes precedence over automatic
ordering. It still requires readiness and a valid assignment. Apply any
requested group, priority and tag filters to the candidate pool first.

1. Exclude tasks in archived groups and tasks assigned to someone else.
   Skip blocked work and work waiting on dependencies.
2. Resume the current assignee's `in_progress` tasks first, including returned
   reviews. An agent never resumes another participant's unfinished work
   automatically.
3. If there is no resumable work, consider ready tasks assigned to the
   current participant or unassigned. A task can appear in the project's
   Ready view while being reserved for someone else.
4. Within each set, sort by priority from P0 to P3, then by ascending group
   `order`, then by task ID in ascending ASCII order. Groups without an
   order and tasks without a group share the last position for that priority.
5. Read the selected task before editing. For a new start, check the latest
   revision, readiness and assignment while claiming it. Set `assignee` and
   `status = "in_progress"` together. If another writer wins, refresh the
   queue and select again. Never overwrite the winner's assignment.
6. After verification, finish or request review. Continue only within the
   work the author requested. If nothing is available, report why, including
   any blockers, pending reviews or assignments that prevent progress.

This coordination applies to writers sharing project files. Independent
Git checkouts can diverge until their changes are synchronized.

### Example queue

Assume the authentication group has order 2, the dashboard group has order 1
and infrastructure has no order. All four tasks below are ready and unassigned.

| ID | Task | Group | Priority | Tags |
| --- | --- | --- | --- | --- |
| DIW-012 | Fix session expiration | authentication | P0 | backend, security |
| DIW-008 | Add task filtering | dashboard | P1 | frontend |
| DIW-019 | Optimize queries | infrastructure | P1 | backend, performance |
| DIW-023 | Update setup guide | — | P2 | documentation |

With no work to resume, select DIW-012 first. The dashboard's lower order
only matters when priorities tie. If DIW-012 is blocked, select DIW-008.
If DIW-019 is already in progress for the requesting agent, resume it before
starting a new P0. The author can explicitly direct the agent to DIW-012.

## CLI examples

These commands use the queue above. Its tag IDs must be registered in the
project's `.diw/config.toml`.

```sh
diw list --ready
diw list --group authentication
diw list --priority P0
diw list --tag backend
diw list --tag backend --tag security
diw next --actor alex
diw next --actor alex --group dashboard
diw next --actor alex --tag frontend
```

`list` reports matching tasks. `next` recommends one candidate for the current
participant without writing files. Combine filters with logical AND. A task
must carry every requested tag, so the two-tag query matches only DIW-012.
Tags have no effect on ordering, review requirements or transitions.

```sh
diw start DIW-012 --actor alex
diw block DIW-012 "Waiting for test credentials"
diw unblock DIW-012
diw review DIW-012 "Session expiry test passed" --changes "Fixed session expiry"
diw accept DIW-012
# After acceptance, reopen the task if the issue recurs.
diw reopen DIW-012
```

## Acceptance scenarios

Use these cases to check CLI and dashboard behavior.

| Scenario | Expected result |
| --- | --- |
| Start a minimal ready task | A title suffices for the description. The claim records the assignee and status together. |
| Two agents start the same task at the same revision | Exactly one succeeds. The other refreshes without overwriting work. |
| A manual block and an unmet dependency coexist | Both views include the task. Clearing one condition leaves the other in effect. |
| An archived group or another assignee owns a ready P0 | Automatic selection skips it and considers the next eligible task. |
| Finish directly or after review | Both paths require completed checklists, a result and verification. |
| Request changes, finish and reopen | Feedback and earlier evidence remain available for the next attempt. |
| Cancel a prerequisite | Its dependents keep waiting until the prerequisite is restored and completed or the dependency is explicitly changed. |
| Rename a registered tag or change its color | Task files remain unchanged and searches by ID still match. |
| Assign an unknown tag or remove a referenced ID | Reject the edit, identify the task and tag and retain the original files. |
