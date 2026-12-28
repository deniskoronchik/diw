import { useEffect, useState } from 'react';
import { createRoot } from 'react-dom/client';
import { fetchPlan, statuses, type Plan, type Task } from './plan';
import { TaskDialog } from './TaskDialog';
import './style.css';

const filters = { ...statuses, available: 'Ready to start', blockers: 'Release blockers' };

function Tracker() {
  const [plan, setPlan] = useState<Plan>();
  const [error, setError] = useState('');
  const [loading, setLoading] = useState(false);
  const [phaseId, setPhaseId] = useState('');
  const [query, setQuery] = useState('');
  const [filter, setFilter] = useState('');
  const [priority, setPriority] = useState('');
  const [editing, setEditing] = useState<Task>();
  const [message, setMessage] = useState('');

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

  const phases = plan?.phases ?? [];
  const selected = phases.find((p) => p.id === phaseId);
  const tasks = selected ? selected.tasks : phases.filter((p) => p.release).flatMap((p) => p.tasks);
  const visible = tasks.filter((task) => {
    if (priority && task.priority !== priority) return false;
    if (filter === 'available' && !task.available) return false;
    if (filter === 'blockers' && !task.blocker) return false;
    if (filter in statuses && task.status !== filter) return false;
    return [
      task.id,
      task.title,
      task.acceptance,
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
  const percent = s?.total ? Math.round((1000 * s.done) / s.total) / 10 : 0;

  function select(id: string, view = '') {
    setPhaseId(id);
    setFilter(view);
    setQuery('');
    setPriority('');
  }

  return (
    <>
      <header>
        <div className="wrap line">
          <div className="brand">
            <img src={appearance?.logo ? artwork('logo') : '/diw.svg'} width="35" height="35" alt="" />
            <span>{plan?.project.name ?? 'diw'}</span>
          </div>
          <button disabled={loading || !!editing} onClick={refresh}>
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
            {loading ? 'Loading…' : 'Refresh'}
          </button>
        </div>
      </header>
      <main className="wrap">
        {error && (
          <p role="alert" className="error">
            {error}
          </p>
        )}
        {plan && s && (
          <>
            <section className="summary">
              <div className={appearance?.mascot ? 'hero with-mascot' : 'hero'}>
                {appearance?.banner && <img className="banner" src={artwork('banner')} alt="" />}
                {appearance?.mascot && <img className="mascot" src={artwork('mascot')} alt="" />}
                {appearance?.subtitle && <p className="subtitle">{appearance.subtitle}</p>}
                <h1>{appearance?.title}</h1>
                <div className="line">
                  <span>
                    {s.done} of {s.total} release tasks complete
                  </span>
                  <b>{percent}%</b>
                </div>
                <progress max={s.total || 1} value={s.done} aria-label="Release progress" />
              </div>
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
            <div className="content">
              <nav aria-label="Phases">
                <h2>Phases</h2>
                <button aria-pressed={!selected} onClick={() => select('')}>
                  All release tasks <span>{s.total}</span>
                </button>
                {phases.map((p) => {
                  const done = p.tasks.filter((t) => t.status === 'done').length;
                  return (
                    <button key={p.id} aria-pressed={p.id === phaseId} onClick={() => select(p.id)}>
                      <span className="phase">
                        <small>{p.id}</small>
                        {p.title}
                        {!p.release && <small>Deferred</small>}
                      </span>
                      <span>
                        {done}/{p.tasks.length}
                      </span>
                      <progress aria-label={p.title} value={done} max={p.tasks.length} />
                    </button>
                  );
                })}
              </nav>
              <section className="list">
                <div className="line">
                  <h2>
                    {selected?.title ?? 'Release tasks'} <small>{visible.length}</small>
                  </h2>
                  <span role="status">{message}</span>
                </div>
                <div className="controls">
                  <select
                    aria-label="Phase"
                    value={phaseId}
                    onChange={(event) => select(event.target.value)}
                  >
                    <option value="">All release tasks</option>
                    {phases.map((p) => (
                      <option value={p.id} key={p.id}>
                        {p.id} · {p.title}{!p.release && ' · Deferred'} ({p.tasks.filter((t) => t.status === 'done').length}/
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
                    {Object.entries(filters).map(([key, label]) => (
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
                    {['P0', 'P1', 'P2'].map((p) => (
                      <option key={p}>{p}</option>
                    ))}
                  </select>
                </div>
                <div className="row heading" aria-hidden="true">
                  <span>Task</span>
                  <span>Priority</span>
                  <span>Status</span>
                </div>
                {visible.map((task) => (
                  <button
                    key={task.id}
                    className="row task"
                    disabled={loading}
                    onClick={() => {
                      setMessage('');
                      setEditing(task);
                    }}
                  >
                    <span className="title">
                      <span className="code">{task.id}</span>
                      <span>
                        {task.title}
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
                    <span className={task.status}>{statuses[task.status]}</span>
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
            {editing && (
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
