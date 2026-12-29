import { useState } from 'react';
import { TaskChecklist } from './TaskChecklist';
import { TaskDependencies, TaskEditor } from './TaskEditor';
import { TaskProperties } from './TaskProperties';
import { fetchPlan, statuses, type Plan, type Step, type Task } from './plan';

export function useTaskSettings(task?: Task, groupId = '') {
  const d = task?.details;
  const [priority, setPriority] = useState(task?.priority ?? 'P2');
  const [group, setGroup] = useState(d ? d.group ?? '' : groupId === '_ungrouped' ? '' : groupId);
  const [release, setRelease] = useState(d?.release ?? '');
  const [assignee, setAssignee] = useState(d?.assignee ?? '');
  const [tags, setTags] = useState(d?.tags ?? []);
  const [dependencyIds, setDependencyIds] = useState(task?.dependsOn ?? []);

  const fields: Record<string, string | string[]> = {};
  if (priority !== (task?.priority ?? 'P2')) fields.priority = priority;
  if (group !== (d?.group ?? '')) fields.group = group;
  if (release !== (d?.release ?? '')) fields.release = release;
  if (assignee !== (d?.assignee ?? '')) fields.assignee = assignee;
  if (tags.join(',') !== (d?.tags ?? []).join(',')) fields.tags = tags;
  if (dependencyIds.join(',') !== (task?.dependsOn ?? []).join(',')) {
    fields.depends_on = dependencyIds;
  }

  return {
    priority, setPriority, group, setGroup, release, setRelease, assignee, setAssignee,
    tags, setTags, dependencyIds, setDependencyIds,
    fields: Object.keys(fields).length ? fields : undefined,
  };
}

interface Props {
  plan: Plan;
  groupId: string;
  close: () => void;
  saved: (next: Plan, id: string) => void;
}

export function CreateTaskDialog({ plan, groupId, close, saved }: Props) {
  const [id, setId] = useState('');
  const [title, setTitle] = useState('');
  const [description, setDescription] = useState('');
  const [criteria, setCriteria] = useState<Step[]>([]);
  const [steps, setSteps] = useState<Step[]>([]);
  const [notes, setNotes] = useState('');
  const settings = useTaskSettings(undefined, groupId);
  const [pending, setPending] = useState(false);
  const [error, setError] = useState('');

  const tasks = plan.phases.flatMap((p) => p.tasks);
  const dependencies = tasks.filter((t) => settings.dependencyIds.includes(t.id));

  async function create() {
    setPending(true);
    setError('');
    try {
      const next = await fetchPlan('/api/tasks/' + encodeURIComponent(id), {
        version: plan.version,
        operation: {
          action: 'create', title, fields: settings.fields,
          content: { description, criteria, steps, notes },
        },
      });
      saved(next, id);
    } catch (e) {
      setError(String(e));
      setPending(false);
    }
  }

  return (
    <TaskEditor
      mode="create"
      close={close}
      save={create}
      saving={pending}
      error={error}
      disabled={!/^[A-Za-z0-9-]+$/.test(id) || !title.trim()}
      heading={<>
        <input aria-label="Task ID" className="code" placeholder="TASK-001" required
          value={id} disabled={pending} onChange={(e) => setId(e.target.value)} />
        <textarea aria-label="Title" className="task-title" placeholder="Task title" rows={1} required
          value={title} disabled={pending}
          onKeyDown={(e) => {
            if (e.key === 'Enter' && !e.nativeEvent.isComposing) {
              e.preventDefault();
              e.currentTarget.form?.requestSubmit();
            }
          }}
          onChange={(e) => setTitle(e.target.value.replace(/[\r\n]+/g, ' '))} />
      </>}
      properties={<>
        <span className="property-summary">
          Status
          <span className="status-select" data-status="todo">{statuses.todo}</span>
        </span>
        <TaskProperties dir={plan.directory!} settings={settings} tasks={tasks} />
      </>}
    >
      <label>
        Description
        <textarea rows={3} placeholder="What needs to change and why?" value={description}
          disabled={pending} onChange={(e) => setDescription(e.target.value)} />
      </label>
      <TaskChecklist criteria steps={criteria} setSteps={setCriteria} saving={pending} />
      <TaskDependencies dependencies={dependencies} waiting={dependencies.some((t) => t.status !== 'done')} />
      <TaskChecklist steps={steps} setSteps={setSteps} saving={pending} />
      <label>
        Notes
        <textarea rows={2} placeholder="Add context or links" value={notes}
          disabled={pending} onChange={(e) => setNotes(e.target.value)} />
      </label>
    </TaskEditor>
  );
}
