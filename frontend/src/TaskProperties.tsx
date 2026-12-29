import { useId, useState, type CSSProperties } from 'react';
import type { Directory, Task } from './plan';
import type { useTaskSettings } from './TaskSettings';
import { PrioritySelect } from './PrioritySelect';

type Settings = ReturnType<typeof useTaskSettings>;

const icons = {
  Assignee: 'M16 8a4 4 0 1 1-8 0 4 4 0 0 1 8 0ZM4 21a8 7 0 0 1 16 0',
  Group: 'M3 5a1 1 0 0 1 1-1h5l3 3h8a1 1 0 0 1 1 1v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2Z',
  Release: 'M5 21V4m0 1c5-6 9 5 15 0v10c-6 5-10-6-15 0',
  Dependencies: 'M10 13a5 5 0 0 0 7 0l3-3a5 5 0 0 0-7-7l-2 2M14 11a5 5 0 0 0-7 0l-3 3a5 5 0 0 0 7 7l2-2',
  Tags: 'M3 3h9l9 9-9 9-9-9ZM8 8h.1',
};

function Icon({ name }: { name: keyof typeof icons }) {
  return (
    <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none"
      stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round">
      <path d={icons[name]} />
    </svg>
  );
}

interface FieldsProps {
  dir: Directory;
  settings: Settings;
}

function TaskFields({ dir, settings }: FieldsProps) {
  const { priority, setPriority, group, setGroup, release, setRelease, assignee, setAssignee } = settings;
  const selectedGroup = dir.groups.find((g) => g.id === group);
  const groupName = selectedGroup?.title ?? 'Ungrouped';
  const releaseName = dir.releases.find((r) => r.id === release)?.title ?? 'No release';
  return (
    <>
      <label className="property-priority">
        Priority
        <PrioritySelect value={priority}
          onChange={(e) => setPriority(e.target.value as Task['priority'])} />
      </label>
      <div className="property-fields">
        <label title={'Assignee · ' + (assignee || 'Unassigned')}>
          Assignee
          <Icon name="Assignee" />
          <input aria-label="Assignee" value={assignee} placeholder="Unassigned"
            onChange={(e) => setAssignee(e.target.value)} />
        </label>
        <label title={'Group · ' + groupName}>
          Group
          <Icon name="Group" />
          <select className="choice-select project-select" aria-label="Group" value={group} data-title={groupName}
            style={{ '--choice-accent': selectedGroup?.color } as CSSProperties}
            onChange={(e) => setGroup(e.target.value)}>
            <option value="">Ungrouped</option>
            {dir.groups.map((g) => (
              <option value={g.id} key={g.id} style={{ '--choice-accent': g.color ?? 'var(--purple)' } as CSSProperties}>
                {g.title}
              </option>
            ))}
          </select>
        </label>
        <label title={'Release · ' + releaseName}>
          Release
          <Icon name="Release" />
          <select className="choice-select project-select" aria-label="Release" value={release} data-title={releaseName}
            onChange={(e) => setRelease(e.target.value)}>
            <option value="">No release</option>
            {dir.releases.map((r) => <option value={r.id} key={r.id}>{r.title}</option>)}
          </select>
        </label>
      </div>
    </>
  );
}

function Picker({ name, selected, options, change }: {
  name: 'Dependencies' | 'Tags';
  selected: string[];
  options: { id: string; title: string }[];
  change: (ids: string[]) => void;
}) {
  const popup = useId();
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState('');
  const filter = query.trim().toLowerCase();
  const visible = !open ? [] : options.filter(({ id, title }) =>
    (id + ' ' + title).toLowerCase().includes(filter),
  );
  return (
    <>
      <label>
        {name}
        <button type="button" className="property-count" popoverTarget={popup}
          aria-label={name + ' (' + selected.length + ')'}>
          <Icon name={name} />{selected.length}
        </button>
      </label>
      <div id={popup} className="property-picker" popover="auto"
        onToggle={(event) => {
          setOpen(event.newState === 'open');
          if (event.newState === 'open') {
            event.currentTarget.querySelector<HTMLInputElement>('input[type=search]')?.focus();
          } else {
            setQuery('');
          }
        }}>
        <div className="line">
          <strong>{name} ({selected.length})</strong>
          <button type="button" popoverTarget={popup} popoverTargetAction="hide">Done</button>
        </div>
        {name === 'Dependencies' && (
          <input type="search" aria-label="Find a dependency" placeholder="Find by task ID or title"
            onKeyDown={(event) => { if (event.key === 'Enter') event.preventDefault(); }}
            value={query} onChange={(e) => setQuery(e.target.value)} />
        )}
        <div className="property-choices">
          {open && visible.length === 0 && <p>No matching tasks</p>}
          {visible.map(({ id, title }) => (
            <label key={id} className="check-item">
              <input type="checkbox" checked={selected.includes(id)}
                onChange={(e) => change(e.target.checked ? [...selected, id] : selected.filter((s) => s !== id))} />
              <span>{name === 'Dependencies' && <strong className="code">{id} · </strong>}{title}</span>
            </label>
          ))}
        </div>
      </div>
    </>
  );
}

export function TaskProperties({ dir, settings, task, tasks }: FieldsProps & {
  task?: Task;
  tasks: Task[];
}) {
  const tags = Object.entries(dir.tags).map(([id, tag]) => ({ id, title: tag.name }));
  const options = tasks.filter((t) => t.id !== task?.id);
  const linked = new Set(task?.dependsOn);
  return (
    <>
      <TaskFields dir={dir} settings={settings} />
      <Picker name="Dependencies" selected={settings.dependencyIds}
        options={[...options.filter((t) => linked.has(t.id)), ...options.filter((t) => !linked.has(t.id))]}
        change={settings.setDependencyIds} />
      {tags.length > 0 && (
        <Picker name="Tags" selected={settings.tags} options={tags} change={settings.setTags} />
      )}
    </>
  );
}
