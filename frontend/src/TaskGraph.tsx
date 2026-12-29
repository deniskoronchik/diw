import { useEffect, useLayoutEffect, useMemo, useRef, useState, type CSSProperties } from 'react';
import { graphLayout, graphScope, related, taskGraph, type GraphMode } from './graph';
import { statuses, type Plan, type Task } from './plan';

interface Preferences {
  graph: boolean;
  mode: GraphMode;
  overview: boolean;
  dark: boolean;
  folded: string[];
}

const defaults: Preferences = { graph: false, mode: 'dependencies', overview: false, dark: false, folded: [] };

export function useGraphPreferences(plan?: Plan) {
  const key = plan && 'diw.graph.' + JSON.stringify([plan.project.name, plan.project.roadmap]);
  const [prefs, setPrefs] = useState(defaults);
  useEffect(() => {
    if (!key) return;
    try {
      const saved = JSON.parse(localStorage.getItem(key) ?? 'null');
      setPrefs({
        graph: saved?.graph === true,
        mode: saved?.mode === 'hierarchy' ? 'hierarchy' : 'dependencies',
        overview: saved?.overview === true,
        dark: saved?.dark === true,
        folded: Array.isArray(saved?.folded) ? saved.folded.filter((v: unknown) => typeof v === 'string') : [],
      });
    } catch { setPrefs(defaults); }
  }, [key]);
  function update(change: Partial<Preferences>) {
    const next = { ...prefs, ...change };
    setPrefs(next);
    try {
      if (key) localStorage.setItem(key, JSON.stringify(next));
    } catch { /* The controls still work when browser storage is disabled. */ }
  }
  return { prefs, update };
}

const labels = { ...statuses, available: 'Ready', waiting: 'Waiting' };
const symbols = {
  done: 'M7 12l3.5 3.5L17 9',
  in_progress: 'M12 6v6l4 2',
  available: 'M10 8l5 4-5 4z',
  blocked: 'M7 12h10',
  cancelled: 'M8 8l8 8m-8 0 8-8',
  review: 'M7 12q5-8 10 0-5 8-10 0z',
  todo: '',
  waiting: 'M9 7h6v2l-6 6v2h6v-2L9 9z',
};

function cardStatus(t: Task) {
  if (t.details?.blocked) return 'blocked';
  if (t.details?.waiting) return 'waiting';
  return t.available ? 'available' : t.status;
}

function CardContent({ task, overview }: { task: Task; overview: boolean }) {
  const status = cardStatus(task);
  const shortId = task.id.length > 9 ? '…' + task.id.slice(-8) : task.id;
  return (
    <>
      <span className="graph-name">
        <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor"
          strokeWidth="1.9" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
          <circle cx="12" cy="12" r="10" />
          <path d={symbols[status]} />
        </svg>
        <span>{overview ? shortId : task.title}</span>
      </span>
      {!overview && (
        <span className="graph-meta">
          <code>{task.id}</code> · <b className={task.priority}>{task.priority}</b>
          <span>{labels[status]}</span>
        </span>
      )}
    </>
  );
}

interface Props {
  plan: Plan;
  matches: Task[];
  loading: boolean;
  edit: (task: Task) => void;
  prefs: Preferences;
  update: (change: Partial<Preferences>) => void;
}

export function TaskGraph({ plan, matches, loading, edit, prefs, update }: Props) {
  const { folded, overview, dark } = prefs;
  const mode = plan.directory ? prefs.mode : 'dependencies';
  const [selected, setSelected] = useState('');
  const [hover, setHover] = useState('');
  const [focus, setFocus] = useState(false);
  const [crossOnly, setCrossOnly] = useState(false);
  const [expanded, setExpanded] = useState(false);
  const [zoom, setZoom] = useState(1);
  const [width, setWidth] = useState(0);
  const viewport = useRef<HTMLDivElement>(null);
  const drag = useRef<{ x: number; y: number; left: number; top: number }>(null);
  const graph = useMemo(() => taskGraph(plan.phases, mode), [plan.phases, mode]);
  const selection = graph.vertices.get(selected);
  const filtered = useMemo(() => graphScope(graph, matches), [graph, matches]);
  const active = selection && (focus || filtered.shown.has(selection)) && !folded.includes(selection.phase.id)
    ? selection : undefined;
  const scope = useMemo(() => focus && active ? graphScope(graph, matches, active) : filtered,
    [graph, matches, active, focus, filtered]);
  const cross = scope.edges.filter(edge => edge.cross).length;
  const only = cross > 0 && crossOnly;
  const layout = useMemo(() => graphLayout(scope, { folded, overview, width, crossOnly: only }),
    [scope, folded, overview, width, only]);
  const hovered = graph.vertices.get(hover);
  const marked = active ? related(active) : hovered ? related(hovered, true) : null;
  const count = only ? cross : scope.edges.length;
  const collapsed = layout.lanes.every(lane => lane.folded);
  const selectedCard = useRef<HTMLButtonElement>(null);

  function clearSelection() {
    setSelected('');
    setFocus(false);
    setHover('');
  }

  useLayoutEffect(() => {
    const element = viewport.current!;
    const observer = new ResizeObserver(() => setWidth(element.clientWidth));
    observer.observe(element);
    return () => observer.disconnect();
  }, []);
  useEffect(() => {
    if (selected && !active) clearSelection();
  }, [selected, active]);
  useEffect(() => {
    function escape(event: KeyboardEvent) {
      if (event.key !== 'Escape' || document.querySelector('dialog[open]')) return;
      if (selected) clearSelection();
      else setExpanded(false);
    }
    window.addEventListener('keydown', escape);
    return () => window.removeEventListener('keydown', escape);
  }, [selected]);
  useLayoutEffect(() => {
    const el = viewport.current!;
    const card = selectedCard.current;
    if (card) {
      const box = card.getBoundingClientRect();
      const bounds = el.getBoundingClientRect();
      el.scrollBy(box.left - bounds.left + (box.width - bounds.width - layout.sidebar * zoom) / 2,
        box.top - bounds.top + (box.height - bounds.height) / 2);
    } else if (zoom === 1) {
      el.scrollTo(0, 0);
    }
    setHover('');
  }, [mode, overview, focus, zoom, width]);

  function fit() {
    const el = viewport.current!;
    const scale = Math.min(1, el.clientWidth / layout.width, el.clientHeight / layout.height);
    setZoom(scale);
    el.scrollTo(0, 0);
  }

  return (
    <div className={'task-graph' + (expanded ? ' expanded' : '') + (dark ? ' graph-dark' : '')}>
      <div className="graph-tools">
        {plan.directory && (
          <div className="view-switch" role="group" aria-label="Connections">
            <button aria-pressed={mode === 'dependencies'} onClick={() => update({ mode: 'dependencies' })}>Dependencies</button>
            <button aria-pressed={mode === 'hierarchy'} onClick={() => update({ mode: 'hierarchy' })}>Hierarchy</button>
          </div>
        )}
        <div className="view-switch" role="group" aria-label="Detail level">
          <button aria-pressed={!overview} onClick={() => { update({ overview: false }); setZoom(1); }}>Cards</button>
          <button aria-pressed={overview} onClick={() => { update({ overview: true }); setZoom(1); }}>Overview</button>
        </div>
        <button disabled={!cross} aria-pressed={only}
          onClick={() => setCrossOnly(!only)}>{cross} cross-{plan.directory ? 'group' : 'phase'} {cross === 1 ? 'link' : 'links'}</button>
        <button onClick={() => {
          const visible = new Set(layout.lanes.map(lane => lane.phase.id));
          update({ folded: collapsed ? folded.filter(id => !visible.has(id)) : [...new Set([...folded, ...visible])] });
        }}>
          {collapsed ? 'Expand all' : 'Collapse all'}
        </button>
        <button className="graph-theme" aria-label="Dark graph" aria-pressed={dark} onClick={() => update({ dark: !dark })}>
          <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" aria-hidden="true">
            <path d="M21 13A9 9 0 1 1 11 3a7 7 0 0 0 10 10Z" />
          </svg>
        </button>
        <button onClick={() => setExpanded(!expanded)}>{expanded ? 'Exit full screen' : 'Full screen'}</button>
      </div>
      {active && (
        <div className="graph-selection">
          <strong>{active.task.id} · {active.task.title}</strong>
          <span>{marked?.size} in chain</span>
          <button disabled={loading} onClick={() => edit(active.task)}>Open task</button>
          <button aria-pressed={focus} onClick={() => setFocus(!focus)}>{focus ? 'Back to results' : 'Focus chain'}</button>
          <button aria-label="Clear selection" onClick={clearSelection}>×</button>
        </div>
      )}
      <div className="graph-viewport" ref={viewport}
        onPointerDown={e => {
          if (e.pointerType !== 'mouse' || e.button !== 0 || (e.target as Element).closest('button')) return;
          const el = e.currentTarget;
          drag.current = { x: e.clientX, y: e.clientY, left: el.scrollLeft, top: el.scrollTop };
          el.setPointerCapture(e.pointerId);
        }}
        onPointerMove={e => {
          const start = drag.current;
          if (start) e.currentTarget.scrollTo(start.left + start.x - e.clientX, start.top + start.y - e.clientY);
        }}
        onPointerUp={e => {
          const start = drag.current;
          if (start && Math.hypot(start.x - e.clientX, start.y - e.clientY) < 4) clearSelection();
        }}
        onLostPointerCapture={() => { drag.current = null; }}>
        <div className="graph-canvas" style={{ width: layout.width, height: layout.height, zoom }}>
          {layout.lanes.map(lane => {
            const p = lane.phase;
            const group = plan.directory?.groups.find(g => g.id === p.id);
            const done = p.tasks.filter(t => t.status === 'done').length;
            return (
              <div className="graph-lane" key={p.id} style={{ height: lane.height, '--group': group?.color ?? 'var(--graph-accent)' } as CSSProperties}>
                <button className="graph-group" style={{ width: layout.sidebar }} aria-expanded={!lane.folded}
                  title={p.title} onClick={() => update({ folded: lane.folded ? folded.filter(id => id !== p.id) : [...folded, p.id] })}>
                  <span className="graph-group-info">
                    <span>{lane.folded ? '›' : '⌄'} {p.title}</span>
                    <small>
                      {group?.status === 'archived' ? 'Archived ' : !p.release ? 'Deferred ' : ''}
                      {done}/{p.tasks.length}
                    </small>
                    <progress aria-label={p.title} value={done} max={p.tasks.length} />
                  </span>
                </button>
                {lane.folded && (
                  <div className="graph-aggregate">
                    {lane.incoming} incoming · {lane.outgoing} outgoing
                    {Array.from(lane.destinations, ([phase, count]) => (
                      <button key={phase.id} onClick={() => update({ folded: folded.filter(id => id !== phase.id) })}>
                        → {phase.title} ({count})
                      </button>
                    ))}
                  </div>
                )}
              </div>
            );
          })}
          <svg className="graph-links" width={layout.width} height={layout.height} aria-hidden="true">
            {layout.links.map(link => {
              const lit = marked && link.edges.some(e => marked.has(e.from) && marked.has(e.to));
              const { x, y } = link.anchor;
              return (
                <g key={link.key} className={(link.edges[0].cross ? 'cross' : '') + (marked ? lit ? ' highlighted' : ' dim' : '')}>
                  <path d={link.path} fill="none" stroke="currentColor" />
                  <polygon points="0,0 -7,-4 -7,4" fill="currentColor"
                    transform={`translate(${link.tip.x} ${link.tip.y}) rotate(${link.target ? link.down ? 90 : -90 : 0})`} />
                  {link.edges.length > 1 && <text x={x + 5} y={y + (link.target === link.down ? -8 : 15)} fill="currentColor">{link.edges.length}</text>}
                </g>
              );
            })}
          </svg>
          {layout.cards.map(({ node, x, y }) => {
            const task = node.task;
            const status = cardStatus(task);
            const context = !scope.matched.has(task.id);
            const label = [task.id, task.title, task.priority, statuses[task.status],
              task.details?.blocked && 'Blocked', task.details?.waiting && 'Waiting', task.available && 'Ready',
              task.progress && task.progress.done + '/' + task.progress.total + ' steps',
              context && 'Outside filters'].filter(Boolean).join(' · ');
            return (
              <button key={task.id} ref={active === node ? selectedCard : undefined}
                className={'graph-task' + (overview ? ' overview' : '') + (marked && !marked.has(node) ? ' dim' : context && !marked ? ' context' : '')}
                data-status={status} aria-label={label} title={label} aria-pressed={active === node}
                style={{ left: x, top: y, width: layout.w, height: layout.h }} disabled={loading}
                onMouseEnter={() => setHover(task.id)} onMouseLeave={() => setHover('')}
                onClick={() => active === node ? edit(task) : setSelected(task.id)}>
                <CardContent task={task} overview={overview} />
              </button>
            );
          })}
        </div>
      </div>
      <div className="graph-footer">
        <span>{scope.shown.size} {scope.shown.size === 1 ? 'task' : 'tasks'} · {count} {count === 1 ? 'link' : 'links'}
          {!focus && scope.shown.size > matches.length && ' · ' + (scope.shown.size - matches.length) + ' outside filters'}
        </span>
        <div className="view-switch" role="group" aria-label="Zoom">
          <button aria-label="Zoom out" disabled={zoom <= 0.4} onClick={() => setZoom(Math.max(0.4, zoom - 0.15))}>−</button>
          <button aria-label="Reset zoom" onClick={() => setZoom(1)}>{Math.round(zoom * 100)}%</button>
          <button aria-label="Zoom in" disabled={zoom >= 1.75} onClick={() => setZoom(Math.min(1.75, zoom + 0.15))}>+</button>
          <button onClick={fit}>Fit</button>
        </div>
      </div>
    </div>
  );
}
