import { useEffect, useRef, useState } from 'react';
import { fetchPlan, statuses, type Plan, type Task } from './plan';

interface Props {
  plan: Plan;
  task?: Task;
  groupId: string;
  close: () => void;
  saved: (next: Plan, id: string, stayOpen: boolean) => void;
}

export function DirectoryDialog({ plan, task, groupId, close, saved }: Props) {
  const dialog = useRef<HTMLDialogElement>(null);
  const dir = plan.directory!;
  const d = task?.details;
  const [id, setId] = useState(task?.id ?? '');
  const [title, setTitle] = useState('');
  const [priority, setPriority] = useState(task?.priority ?? 'P2');
  const [group, setGroup] = useState(d ? d.group ?? '' : groupId === '_ungrouped' ? '' : groupId);
  const [release, setRelease] = useState(d?.release ?? '');
  const [assignee, setAssignee] = useState(d?.assignee ?? '');
  const [tags, setTags] = useState(d?.tags ?? []);
  const [dependencies, setDependencies] = useState(task?.dependsOn.join(', ') ?? '');
  const [actor, setActor] = useState(d?.assignee ?? '');
  const [reason, setReason] = useState('');
  const [changes, setChanges] = useState('');
  const [evidence, setEvidence] = useState('');
  const [pending, setPending] = useState(false);
  const [error, setError] = useState('');
  const open = task && task.status !== 'done' && task.status !== 'cancelled';
  const free = !d?.blocked && !d?.waiting;
  const complete = [...(task?.steps ?? []), ...(d?.criteria ?? [])].every((s) => s.status === 'done');

  useEffect(() => {
    const node = dialog.current!;
    node.showModal();
    return () => node.close();
  }, []);

  async function submit(action: string, data: Record<string, unknown> = {}) {
    setPending(true);
    setError('');
    try {
      const next = await fetchPlan('/api/tasks/' + encodeURIComponent(id), {
        version: plan.version,
        actor: actor.trim() || undefined,
        operation: { action, ...data },
      });
      setPending(false);
      saved(next, id, action === 'step');
    } catch (e) {
      setError(String(e));
      setPending(false);
    }
  }

  function saveFields() {
    const fields: Record<string, string | string[]> = {};
    if (priority !== (task?.priority ?? 'P2')) fields.priority = priority;
    if (group !== (d?.group ?? '')) fields.group = group;
    if (release !== (d?.release ?? '')) fields.release = release;
    if (assignee !== (d?.assignee ?? '')) fields.assignee = assignee;
    if (tags !== d?.tags && (d || tags.length)) fields.tags = tags;
    if (dependencies !== (task?.dependsOn.join(', ') ?? '')) {
      fields.depends_on = dependencies.split(/[\s,]+/).filter(Boolean);
    }
    void (task ? submit('edit', { fields }) : submit('create', { title, fields }));
  }

  return (
    <dialog ref={dialog} className="directory-dialog" aria-labelledby="task-name"
      onCancel={(event) => { event.preventDefault(); if (!pending) close(); }}>
      <div className="line">
        <strong className="code">{task ? id + ' · ' + statuses[task.status] : 'New task'}</strong>
        <button className="close" aria-label="Close task" disabled={pending} onClick={close}>×</button>
      </div>
      <h2 id="task-name">{task?.title ?? 'Create a task'}</h2>
      <fieldset className="directory-fields" disabled={pending}>
        {!task && <>
          <label>Task ID<input value={id} onChange={(e) => setId(e.target.value)} placeholder="TASK-001" /></label>
          <label>Title<input value={title} onChange={(e) => setTitle(e.target.value)} /></label>
        </>}
        {d && task && <>
          <p className="task-context">{[d.assignee, d.release, ...d.tags.map((t) => dir.tags[t].name)].filter(Boolean).join(' · ')}</p>
          {d.parent && <p>Parent {d.parent}</p>}
          {task.dependsOn.length > 0 && <p>Depends on {task.dependsOn.join(', ')}</p>}
          {d.waiting && <p className="error">Waiting for dependencies</p>}
          {d.blocked && <p className="error">Blocked · {d.blockedReason}</p>}
          {d.description && <p className="task-copy">{d.description}</p>}
          {d.notes && <p className="task-copy">{d.notes}</p>}
          {task.result && <><h3>Result</h3><p className="task-copy">{task.result.changes}</p></>}
          {task.evidence && <><h3>Verification</h3><p className="task-copy">{task.evidence}</p></>}
          {task.result?.review && <><h3>Review notes</h3><p className="task-copy">{task.result.review}</p></>}
          {d.body.trim() && <details><summary>View Markdown</summary><pre>{d.body.trim()}</pre></details>}
          {task.commits.map((c) => <p key={c.hash} className="task-commit">
            {c.url ? <a href={c.url} target="_blank" rel="noreferrer">{c.hash.slice(0, 8)}</a> : <code>{c.hash.slice(0, 8)}</code>}
            {' '}{c.subject}
          </p>)}
          {[d.criteria, task.steps].map((items, section) => items.length > 0 && <section key={section}>
            <h3>{section ? 'Steps' : 'Acceptance criteria'}</h3>
            {items.map((item, i) => <label key={i} className="check-item">
              <input type="checkbox" checked={item.status === 'done'} disabled={!open}
                onChange={(e) => submit('step', { number: i + 1, done: e.target.checked, criterion: !section })} />
              {item.title}
            </label>)}
          </section>)}
          {open && free && task.status === 'todo' && <>
            <label>Start as<input value={actor} onChange={(e) => setActor(e.target.value)} placeholder="Your name or agent ID" /></label>
            <button className="primary" disabled={!actor.trim() || (!!d.assignee && actor.trim() !== d.assignee)}
              onClick={() => submit('start')}>Start task</button>
          </>}
          {task.status === 'in_progress' && free && <>
            <label>What changed<input value={changes} onChange={(e) => setChanges(e.target.value)} /></label>
            <label>Verification<input value={evidence} onChange={(e) => setEvidence(e.target.value)} /></label>
            <div className="actions">
              <button className="primary" disabled={!complete || !changes.trim() || !evidence.trim()}
                onClick={() => submit('done', { changes, evidence })}>Complete</button>
              <button disabled={!changes.trim() || !evidence.trim()}
                onClick={() => submit('review', { changes, evidence })}>Request review</button>
            </div>
          </>}
          {task.status === 'review' && free && complete && task.result && task.evidence &&
            <button className="primary" onClick={() => submit('accept')}>Accept review</button>}
          {open ? <>
            <label>Reason or feedback<input value={reason} onChange={(e) => setReason(e.target.value)} /></label>
            <div className="actions">
              {task.status === 'review' && <button disabled={!reason.trim()} onClick={() => submit('return', { reason })}>Request changes</button>}
              {d.blocked ? <button onClick={() => submit('unblock')}>Unblock</button> :
                <button disabled={!reason.trim()} onClick={() => submit('block', { reason })}>Block</button>}
              <button disabled={!reason.trim()} onClick={() => submit('cancel', { reason })}>Cancel task</button>
            </div>
          </> : <button onClick={() => submit('reopen')}>Reopen</button>}
        </>}
        <details open={!task}>
          <summary>Task settings</summary>
          <div className="selection-grid">
            <label>Priority<select value={priority} onChange={(e) => setPriority(e.target.value as Task['priority'])}>
              {['P0', 'P1', 'P2', 'P3'].map((p) => <option key={p}>{p}</option>)}
            </select></label>
            <label>Assignee<input value={assignee} onChange={(e) => setAssignee(e.target.value)} /></label>
            <label>Group<select value={group} onChange={(e) => setGroup(e.target.value)}>
              <option value="">Ungrouped</option>
              {dir.groups.map((g) => <option value={g.id} key={g.id}>{g.title}</option>)}
            </select></label>
            <label>Release<select value={release} onChange={(e) => setRelease(e.target.value)}>
              <option value="">No release</option>
              {dir.releases.map((r) => <option value={r.id} key={r.id}>{r.title}</option>)}
            </select></label>
          </div>
          <label>Dependencies<input value={dependencies} onChange={(e) => setDependencies(e.target.value)} placeholder="Comma-separated task IDs" /></label>
          <div className="actions">
            {Object.entries(dir.tags).map(([key, tag]) => <button key={key} aria-pressed={tags.includes(key)}
              onClick={() => setTags(tags.includes(key) ? tags.filter((t) => t !== key) : [...tags, key])}>{tag.name}</button>)}
          </div>
          <footer>
            <button className="primary" disabled={!task && (!/^[A-Za-z0-9-]+$/.test(id) || !title.trim())}
              onClick={saveFields}>{task ? 'Save settings' : 'Create task'}</button>
          </footer>
        </details>
      </fieldset>
      {error && <p className="error" role="alert">{error}</p>}
    </dialog>
  );
}
