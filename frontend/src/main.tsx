import { useEffect, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { fetchPlan, statuses, type Plan, type Task } from './plan';
import { TaskDialog } from './TaskDialog';
import { DirectoryDialog } from './DirectoryDialog';
import { DashboardHero } from './DashboardHero';
import { CustomizeDialog } from './CustomizeDialog';
import { Documentation, useDocRoute } from './Documentation';
import { TaskGraph, useGraphPreferences } from './TaskGraph';
import './style.css';
import './customize.css';
import './documentation.css';
import './graph.css';

const filters = { ...statuses, available: 'Ready to start', blockers: 'Release blockers' };

function Tracker() {
  const [plan, setPlan] = useState<Plan>();
  const [error, setError] = useState('');
  const [loading, setLoading] = useState(false);
  const [phaseId, setPhaseId] = useState('');
  const [query, setQuery] = useState('');
  const [filter, setFilter] = useState('');
  const [priority, setPriority] = useState('');
  const [tags, setTags] = useState<string[]>([]);
  const [release, setRelease] = useState('');
  const [creating, setCreating] = useState(false);
  const [customizing, setCustomizing] = useState(false);
  const [editing, setEditing] = useState<Task>();
  const [message, setMessage] = useState('');
  const route = useDocRoute();
  const docs = plan?.project.docs && route.hash.startsWith('#docs/');
  const graphView = useGraphPreferences(plan);
  const graph = graphView.prefs.graph;

  async function refresh() {
    setLoading(true);
    setError('');
    setMessage('');
    try {
      setPlan(await fetchPlan());
    } catch (reason) {
      setError(String(reason));
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    void refresh();
  }, []);

  const appearance = plan?.appearance;
  const artwork = (kind: string) => '/artwork/' + kind + '?v=' + plan?.version;

  useEffect(() => {
    if (!plan) return;
    document.title = plan.project.name + ' · ' + plan.appearance.title;
    const icon = document.querySelector<HTMLLinkElement>('link[rel="icon"]');
    if (icon) icon.href = plan.appearance.favicon ? '/artwork/favicon?v=' + plan.version : '/diw.svg';
    const root = document.documentElement.style;
    if (plan.appearance.accent) root.setProperty('--accent', plan.appearance.accent);
    else root.removeProperty('--accent');
  }, [plan]);

  const dir = plan?.directory;
  const phases = plan?.phases ?? [];
  const selected = phases.find((p) => p.id === phaseId);
  const tasks = selected ? selected.tasks : phases.filter((p) => p.release).flatMap((p) => p.tasks);
  const visible = tasks.filter((task) => {
    if (priority && task.priority !== priority) return false;
    if (filter === 'available' && !task.available) return false;
    if (filter === 'blockers' && !task.blocker) return false;
    if (filter === 'blocked' && task.details) {
      if (!task.details.blocked) return false;
    } else if (filter in statuses && task.status !== filter) return false;
    if (tags.some((tag) => !task.details?.tags.includes(tag))) return false;
    if (release && task.details?.release !== release) return false;
    return [
      task.id,
      task.title,
      task.acceptance,
      task.details?.body,
      ...task.details?.tags.flatMap((id) => [id, dir?.tags[id]?.name]) ?? [],
      task.evidence,
      ...task.steps.map((step) => step.title),
      ...Object.values(task.result ?? {}),
      ...task.commits.map((c) => c.hash),
    ]
      .join(' ')
      .toLowerCase()
      .includes(query.trim().toLowerCase());
  });
  const s = plan?.summary;

  function openTask(task: Task) {
    setMessage('');
    setEditing(task);
  }

  function select(id: string, view = '') {
    setPhaseId(id);
    setFilter(view);
    setQuery('');
    setPriority('');
    setRelease('');
    setTags([]);
  }

  return (
    <>
      <header>
        <div className="wrap line">
          <div className="brand">
            <img src={appearance?.logo ? artwork('logo') : '/diw.svg'} width="35" height="35" alt="" />
            <span>
              {plan?.project.name ?? 'diw'}
              {import.meta.env.VITE_DIW_VERSION && (
                <small className="app-version">diw v{import.meta.env.VITE_DIW_VERSION}</small>
              )}
            </span>
          </div>
          <div className="dashboard-actions">
            {plan?.project.docs && (
              <button onClick={() => { location.hash = docs ? '' : '#docs/'; }}>
                <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none"
                  stroke="currentColor" strokeWidth="1.8" strokeLinejoin="round">
                  {docs ? <path d="M3 4h18v16H3zM9 4v16M15 4v16" />
                    : <path d="M12 6Q7 3 2 5v14q5-2 10 1 5-3 10-1V5q-5-2-10 1v14" />}
                </svg>
                {docs ? 'Board' : 'Docs'}
              </button>
            )}
            {!docs && (
              <>
                <button disabled={!plan || loading} onClick={() => setCustomizing(true)}>
                  <svg aria-hidden="true" width="16" height="16" viewBox="0 0 24 24" fill="none"
                    stroke="currentColor" strokeWidth="1.8" strokeLinejoin="round">
                    <path d="M10 2h4l.6 2.5 2.2 1.3 2.5-.7 2 3.5-1.8 1.8v3.2l1.8 1.8-2 3.5-2.5-.7-2.2 1.3L14 22h-4l-.6-2.5-2.2-1.3-2.5.7-2-3.5 1.8-1.8v-3.2L2.7 8.6l2-3.5 2.5.7 2.2-1.3z" />
                    <circle cx="12" cy="12" r="3.3" />
                  </svg>
                  Customize
                </button>
                <button aria-label="Refresh" disabled={loading || !!editing || creating} onClick={refresh}>
                  <svg
                    aria-hidden="true"
                    width="16"
                    height="16"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="2"
                  >
                    <path d="M20 5v6h-6M20 11a8 8 0 1 0-1.5 6" />
                  </svg>
                  <span>{loading ? 'Loading…' : 'Refresh'}</span>
                </button>
              </>
            )}
          </div>
        </div>
      </header>
      <main className="wrap">
        {error && (
          <p role="alert" className="error">
            {error}
          </p>
        )}
        {docs && <Documentation {...route} />}
        {!docs && plan && s && (
          <>
            <section className="summary">
              <DashboardHero plan={plan} appearance={plan.appearance}
                banner={appearance?.banner ? artwork('banner') : undefined}
                mascot={appearance?.mascot ? artwork('mascot') : undefined} />
              <div className="stats">
                {Object.entries({
                  todo: s.todo,
                  in_progress: s.inProgress,
                  blocked: s.blocked,
                  done: s.done,
                  available: s.available,
                  blockers: s.blockers,
                }).map(([key, value]) => (
                  <button
                    key={key}
                    aria-pressed={!selected && filter === key}
                    onClick={() => select('', !selected && filter === key ? '' : key)}
                  >
                    <span className={key}>{filters[key as keyof typeof filters]}</span>
                    <b>{value}</b>
                  </button>
                ))}
              </div>
            </section>
            <div className={graph ? 'content graph-view' : 'content'}>
              <nav aria-label={dir ? 'Groups' : 'Phases'}>
                <h2>{dir ? 'Groups' : 'Phases'}</h2>
                <button aria-pressed={!selected} onClick={() => select('')}>
                  {dir ? 'All tasks' : 'All release tasks'} <span>{s.total}</span>
                </button>
                {phases.map((p) => {
                  const done = p.tasks.filter((t) => t.status === 'done').length;
                  return (
                    <button key={p.id} aria-pressed={p.id === phaseId} onClick={() => select(p.id)}>
                      <span className="phase">
                        <small>{p.id !== '_ungrouped' && p.id}</small>
                        {dir?.groups.find((g) => g.id === p.id)?.status === 'archived' && <small>Archived</small>}
                        {p.title}
                        {!p.release && <small>Deferred</small>}
                      </span>
                      <span>
                        {done}/{p.tasks.length}
                      </span>
                      <progress aria-label={p.title} value={done} max={p.tasks.length || 1} />
                    </button>
                  );
                })}
              </nav>
              <section className="list">
                <div className="line">
                  <h2>
                    {selected?.title ?? (dir ? 'All tasks' : 'Release tasks')} <small>{visible.length}</small>
                  </h2>
                  <span role="status">{message}</span>
                  <div className="view-switch" role="group" aria-label="Task view">
                    <button aria-pressed={!graph} onClick={() => graphView.update({ graph: false })}>List</button>
                    <button aria-pressed={graph} onClick={() => graphView.update({ graph: true })}>Graph</button>
                  </div>
                  {dir && <button className="primary" disabled={loading} onClick={() => setCreating(true)}>New task</button>}
                </div>
                <div className="controls">
                  <select
                    aria-label={dir ? 'Group' : 'Phase'}
                    value={phaseId}
                    onChange={(event) => select(event.target.value)}
                  >
                    <option value="">{dir ? 'All tasks' : 'All release tasks'}</option>
                    {phases.map((p) => (
                      <option value={p.id} key={p.id}>
                        {p.id !== '_ungrouped' && p.id + ' · '}{p.title}{!p.release && ' · Deferred'} ({p.tasks.filter((t) => t.status === 'done').length}/
                        {p.tasks.length})
                      </option>
                    ))}
                  </select>
                  <input
                    aria-label="Search tasks"
                    type="search"
                    placeholder="Search tasks, steps or commits…"
                    value={query}
                    onChange={(event) => setQuery(event.target.value)}
                  />
                  <select
                    aria-label="Status"
                    value={filter}
                    onChange={(event) => setFilter(event.target.value)}
                  >
                    <option value="">All statuses</option>
                    {Object.entries(filters).filter(([key]) => dir || !['review', 'cancelled'].includes(key)).map(([key, label]) => (
                      <option value={key} key={key}>
                        {label}
                      </option>
                    ))}
                  </select>
                  <select
                    aria-label="Priority"
                    value={priority}
                    onChange={(event) => setPriority(event.target.value)}
                  >
                    <option value="">All priorities</option>
                    {(dir ? ['P0', 'P1', 'P2', 'P3'] : ['P0', 'P1', 'P2']).map((p) => (
                      <option key={p}>{p}</option>
                    ))}
                  </select>
                </div>
                {dir && (dir.releases.length > 0 || Object.keys(dir.tags).length > 0) && (
                  <div className="directory-filters actions">
                    {dir.releases.length > 0 && <select aria-label="Release" value={release} onChange={(e) => setRelease(e.target.value)}>
                      <option value="">All releases</option>
                      {dir.releases.map((r) => <option key={r.id} value={r.id}>{r.title}</option>)}
                    </select>}
                    {Object.entries(dir.tags).map(([id, tag]) => (
                      <button key={id} aria-pressed={tags.includes(id)}
                        onClick={() => setTags(tags.includes(id) ? tags.filter((t) => t !== id) : [...tags, id])}>
                        <span className="tag-dot" style={{ backgroundColor: tag.color ?? 'var(--muted)' }} />
                        {tag.name}
                      </button>
                    ))}
                  </div>
                )}
                {graph && visible.length > 0 && (
                  <TaskGraph key={JSON.stringify([phaseId, query, filter, priority, tags, release])}
                    plan={plan} matches={visible} loading={loading} edit={openTask} {...graphView} />
                )}
                {!graph && <div className="row heading" aria-hidden="true">
                  <span>Task</span>
                  <span>Priority</span>
                  <span>Status</span>
                </div>}
                {!graph && visible.map((task) => (
                  <button
                    key={task.id}
                    className="row task"
                    disabled={loading}
                    onClick={() => openTask(task)}
                  >
                    <span className="title">
                      <span className="code">{task.id}</span>
                      <span>
                        {task.title}
                        {task.details && dir && (
                          <span className="task-context">
                            {[task.details.group, task.details.assignee, task.details.release,
                              ...task.details.tags.map((id) => dir.tags[id].name)].filter(Boolean).join(' · ')}
                          </span>
                        )}
                        {task.progress && (
                          <span className="step-summary">
                            <progress
                              aria-label="Step progress"
                              value={task.progress.done}
                              max={task.progress.total}
                            />
                            {task.progress.done}/{task.progress.total} steps ·{' '}
                            {task.progress.percent}%
                          </span>
                        )}
                      </span>
                    </span>
                    <span className={'priority ' + task.priority}>{task.priority}</span>
                    <span className={task.status}>{statuses[task.status]}
                      {task.details?.blocked && <small className="task-context blocked">Blocked</small>}
                      {task.details?.waiting && <small className="task-context">Waiting</small>}
                    </span>
                    <span className="arrow" aria-hidden="true">
                      ›
                    </span>
                  </button>
                ))}
                {!visible.length && (
                  <div className="empty">
                    No matching tasks.{' '}
                    <button onClick={() => select(phaseId)}>Clear filters</button>
                  </div>
                )}
              </section>
            </div>
            {customizing && (
              <CustomizeDialog plan={plan} close={() => setCustomizing(false)}
                saved={(next) => {
                  setPlan(next);
                  setCustomizing(false);
                  setMessage('Dashboard settings saved.');
                }}
              />
            )}
            {dir && (editing || creating) && (
              <DirectoryDialog plan={plan} task={editing} groupId={phaseId}
                close={() => { setEditing(undefined); setCreating(false); }}
                saved={(next, id, stayOpen) => {
                  setPlan(next);
                  setMessage(id + ' saved');
                  setEditing(stayOpen ? next.phases.flatMap((p) => p.tasks).find((t) => t.id === id) : undefined);
                  setCreating(false);
                }}
              />
            )}
            {editing && !dir && (
              <TaskDialog
                task={editing}
                plan={plan}
                close={() => setEditing(undefined)}
                saved={(next) => {
                  setPlan(next);
                  setMessage(editing.id + ' saved');
                  setEditing(undefined);
                }}
              />
            )}
          </>
        )}
      </main>
    </>
  );
}

createRoot(document.getElementById('root')!).render(<Tracker />);
