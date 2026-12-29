import type { Status, Step, Task, TaskResult } from './plan';

export function taskStatus(task: Task): Status {
  return task.details?.blocked ? 'blocked' : task.status;
}

export function statusOptions(task: Task): Status[] {
  const d = task.details;
  if (!d) return ['todo', 'in_progress', 'blocked', 'done'];
  if (task.status === 'done' || task.status === 'cancelled') return [task.status, 'todo'];

  const options = [task.status, 'blocked', 'cancelled'] as Status[];
  if (task.status === 'todo' && task.available) options.splice(1, 0, 'in_progress');
  if (task.status === 'review') options.splice(1, 0, 'in_progress');
  if (!d.blocked && !d.waiting) {
    if (task.status === 'in_progress') options.splice(1, 0, 'review', 'done');
    if (task.status === 'review' && task.result && task.evidence) options.splice(1, 0, 'done');
  }
  return options;
}

export function transitionFor(task: Task, status: Status) {
  if (!task.details || status === taskStatus(task)) return;
  if (status === task.status) return 'unblock';
  switch (status) {
    case 'blocked': return 'block';
    case 'todo': return 'reopen';
    case 'in_progress': return task.status === 'review' ? 'return' : 'start';
    case 'review': return 'review';
    case 'done': return task.status === 'review' ? 'accept' : 'done';
    case 'cancelled': return 'cancel';
  }
}

export function transitionData(
  action: ReturnType<typeof transitionFor>, reason: string, evidence: string, result: TaskResult,
) {
  switch (action) {
    case 'block':
    case 'return':
    case 'cancel':
      return { action, reason };
    case 'review':
      return { action, changes: result.changes, evidence };
    case 'done':
      return {
        action, changes: result.changes, evidence,
        review: result.review.trim() || undefined,
        questions: result.questions.trim() || undefined,
      };
    default:
      return action && { action };
  }
}

export type DraftStep = Step & { original?: number };

// Keep deleted lines as empty slots so surrounding prose stays in place on save.
export function stepSlots(original: Step[], steps: DraftStep[]) {
  const slots: (Step | null)[] = Array(original.length).fill(null);
  for (const { original: index, title, status } of steps) {
    slots[index ?? slots.length] = { title, status };
  }
  if (slots.length !== original.length || slots.some((step, i) =>
    step?.title !== original[i].title || step.status !== original[i].status
  )) return slots;
}
