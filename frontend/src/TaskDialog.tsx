import { useEffect, useRef, useState } from 'react';
import {
  fetchPlan,
  statuses,
  type Plan,
  type Status,
  type Task,
  type TaskResult,
} from './plan';
import { TaskChecklist } from './TaskChecklist';
import { TaskDependencies, TaskEditor } from './TaskEditor';
import { TaskProperties } from './TaskProperties';
import { useTaskSettings } from './TaskSettings';
import {
  statusOptions, stepSlots, taskStatus, transitionData, transitionFor, type DraftStep,
} from './taskWorkflow';

const resultFields = [
  { key: 'changes', label: 'What changed', hint: 'Describe the change and its effect.' },
  {
    key: 'review',
    label: 'Review notes',
    hint: 'Highlight risks or areas to check, or write None.',
  },
  { key: 'questions', label: 'Open questions', hint: 'List pending decisions or write None.' },
] as const;

interface Props {
  task: Task;
  plan: Plan;
  close: () => void;
  saved: (plan: Plan) => void;
}

export function TaskDialog({ task, plan, close, saved }: Props) {
  const transitionField = useRef<HTMLLabelElement>(null);
  const d = task.details;
  const settings = useTaskSettings(task);
  const [status, setStatus] = useState(taskStatus(task));
  const [actor, setActor] = useState(d?.assignee ?? '');
  const [reason, setReason] = useState('');
  const [criteria, setCriteria] = useState(d?.criteria ?? []);
  const [steps, setSteps] = useState<DraftStep[]>(() =>
    task.steps.map((step, original) => ({ ...step, original })),
  );
  const [evidence, setEvidence] = useState(d || task.evidence === '—' ? '' : task.evidence);
  const [result, setResult] = useState<TaskResult>(
    (!d && task.result) || { changes: '', review: '', questions: '' },
  );
  const [linked, setLinked] = useState(task.commits);
  const [newHashes, setNewHashes] = useState('');
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState('');
  const allTasks = plan.phases.flatMap((p) => p.tasks);
  const dependencyIds = new Set(settings.dependencyIds);
  const dependencies = allTasks.filter((t) => dependencyIds.has(t.id));
  const acceptance = d?.criteriaText ?? task.acceptance;
  const action = transitionFor(task, status);
  const needsReason = action === 'cancel' || action === 'block' || action === 'return';
  const recording = action === 'done' || action === 'review';
  const readOnly = !!d && !recording;
  const closed = !!d && (task.status === 'done' || task.status === 'cancelled');
  const waiting = !closed && dependencies.some((dep) => dep.status !== 'done');
  const required = d ? recording : status === 'blocked' || status === 'done';
  const showResult = recording || status === 'done' || !!task.result;
  const needsResult = !d && showResult &&
    (task.status !== 'done' || !!task.result || Object.values(result).some((text) => text.trim()));
  const unfinished = steps.some((step) => step.status !== 'done') || criteria.some((c) => c.status !== 'done');
  const progress = steps.every((s, i) => s.status === task.steps[i]?.status) &&
    steps.length === task.steps.length ? task.progress : null;
  const context = d && [
    ...settings.tags.map((tag) => plan.directory?.tags[tag]?.name),
    d.parent && 'Parent ' + d.parent,
  ].filter(Boolean).join(' · ');

  // A status change can add a required field above the current scroll position.
  useEffect(() => {
    transitionField.current?.scrollIntoView({ block: 'nearest' });
  }, [action]);

  async function save() {
    setSaving(true);
    setError('');
    try {
      const additions = newHashes.split(/[\s,]+/).filter(Boolean);
      const commits =
        additions.length || linked.length !== task.commits.length
          ? [...linked.filter((c) => !c.automatic).map((c) => c.hash), ...additions]
          : undefined;
      const version = plan.version;
      const slots = stepSlots(task.steps, steps);
      const transition = transitionData(action, reason, evidence, result);
      const checks = criteria === d?.criteria ? undefined : criteria.map((c) => c.status === 'done');
      if (d && !settings.fields && !slots && !transition && !checks && !commits) {
        close();
        return;
      }
      const update = d ? {
        version,
        actor: action === 'start' ? actor.trim() : undefined,
        operation: {
          action: 'save',
          fields: settings.fields,
          criteria: checks,
          steps: slots,
          commits,
          transition,
        },
      } : {
        version, status, evidence, commits,
        steps: slots ? steps.map(({ title, status }) => ({ title, status })) : undefined,
        result: needsResult ? result : undefined,
      };
      saved(await fetchPlan('/api/tasks/' + encodeURIComponent(task.id), update));
    } catch (reason) {
      setError(String(reason));
      setSaving(false);
    }
  }

  return (
    <TaskEditor
      mode="edit"
      close={close}
      save={save}
      saving={saving}
      error={error}
      disabled={(required && !evidence.trim()) || (status === 'done' && unfinished)
        || (needsReason && !reason.trim()) || (recording && !result.changes.trim())
        || (action === 'start' && !actor.trim())}
      heading={<>
        <strong id="task-id" className="code" title={task.id}>{task.id}</strong>
        <h2 id="detail" title={task.title}>{task.title}</h2>
      </>}
      properties={<>
        <label>
          Status
          <select
            className="choice-select status-select"
            data-status={status}
            value={status}
            onChange={(event) => setStatus(event.target.value as Status)}
          >
            {statusOptions(task).map((key) => (
              <option
                key={key}
                data-status={key}
                value={key}
                disabled={!d && waiting && key !== task.status && (key === 'done' || key === 'in_progress')}
              >
                {statuses[key]}
                {d?.blocked && key === task.status ? ' (unblock)' : ''}
                {closed && key === 'todo' ? ' (reopen)' : ''}
              </option>
            ))}
          </select>
        </label>
        {plan.directory ? (
          <TaskProperties dir={plan.directory} settings={settings} task={task} tasks={allTasks} />
        ) : (
          <span className="property-summary">
            Priority
            <span className={'priority ' + task.priority}>{task.priority}</span>
          </span>
        )}
      </>}
    >
      {context && <p className="task-context">{context}</p>}
      {action === 'start' && (
        <label ref={transitionField}>Start as *
          <input required value={actor} disabled={saving} readOnly={!!d?.assignee}
            onChange={(event) => setActor(event.target.value)} />
        </label>
      )}
      {needsReason && (
        <label ref={transitionField}>{action === 'return' ? 'Review feedback' : action === 'block' ? 'Reason for blocking' : 'Reason for cancellation'} *
          <input required value={reason} disabled={saving} onChange={(e) => setReason(e.target.value)} />
        </label>
      )}
      <h3>Description</h3>
      <p className="task-copy">{d?.description || 'No description provided.'}</p>
      <h3>Acceptance criteria</h3>
      {(acceptance || !criteria.length) && (
        <p className="task-copy">{acceptance || 'No acceptance criteria provided.'}</p>
      )}
      {criteria.map((criterion, index) => (
        <label key={index} className="check-item">
          <input type="checkbox" checked={criterion.status === 'done'} disabled={saving || closed}
            onChange={(event) => setCriteria(criteria.map((c, i) => i === index
              ? { ...c, status: event.target.checked ? 'done' : 'todo' } : c))} />
          {criterion.title}
        </label>
      ))}
      <TaskDependencies dependencies={dependencies} waiting={waiting} />
      {d?.blocked && <p className="task-notice">Blocked · {d.blockedReason}</p>}
      <TaskChecklist steps={steps} setSteps={setSteps} closed={closed} saving={saving}
        text={d?.stepsText} percent={progress?.percent} warn={status === 'done' && unfinished} />
      {d?.notes && <>
        <h3>Notes</h3>
        <p className="task-copy">{d.notes}</p>
      </>}
      {recording && (task.result || task.evidence) && (
        <details>
          <summary>Previous result and verification</summary>
          {[task.evidence, ...Object.values(task.result ?? {})].filter(Boolean).map((text, i) =>
            <p key={i} className="task-copy">{text}</p>
          )}
        </details>
      )}
      <label>
        {!d && status === 'blocked' ? 'Reason for blocking' : 'Verification evidence'}
        {required ? ' *' : ''}
        <textarea
          rows={2}
          value={readOnly ? task.evidence : evidence}
          disabled={saving}
          readOnly={readOnly}
          required={required}
          onChange={(event) => setEvidence(event.target.value.replace(/[\r\n]+/g, ' '))}
          placeholder={readOnly ? 'No verification recorded.' :
            status === 'blocked' ? 'What prevents work?' : 'Record the check and result in English'}
        />
      </label>
      {showResult && (
        <fieldset className="task-result" disabled={saving}>
          <legend>Task result</legend>
          {resultFields.map(({ key, label, hint }) => {
            if (action === 'review' && key !== 'changes') return null;
            const mandatory = needsResult || (recording && key === 'changes');
            return (
              <label key={key}>
                {label}{mandatory ? ' *' : ''}
                <textarea
                  rows={2}
                  readOnly={readOnly}
                  required={mandatory}
                  placeholder={readOnly ? 'None recorded.' : hint}
                  value={readOnly ? task.result?.[key] ?? '' : result[key]}
                  onChange={(event) =>
                    setResult({ ...result, [key]: event.target.value.replace(/[\r\n]+/g, ' ') })
                  }
                />
              </label>
            );
          })}
        </fieldset>
      )}
      <h3>Git commits ({linked.length})</h3>
      {linked.map((commit) => (
        <div className="task-commit" key={commit.hash}>
          <div>
            {commit.url ? (
              <a
                href={commit.url}
                target="_blank"
                rel="noopener noreferrer"
                title={`Open ${commit.hash} on the Git host after push`}
              >
                {commit.hash.slice(0, 8)} ↗
              </a>
            ) : (
              <code title={commit.hash}>{commit.hash.slice(0, 8)}</code>
            )}
            <span>{commit.subject ?? 'Outside local history'}</span>
          </div>
          {commit.automatic ? (
            <small title="Linked by task ID in the commit subject">From Git</small>
          ) : (
            <button
              type="button"
              disabled={saving}
              aria-label={`Unlink ${commit.hash.slice(0, 8)}`}
              onClick={() => setLinked(linked.filter((c) => c.hash !== commit.hash))}
            >
              Unlink
            </button>
          )}
        </div>
      ))}
      <label>
        Link commits
        <input
          value={newHashes}
          disabled={saving}
          onChange={(event) => setNewHashes(event.target.value)}
          placeholder="Short or full hashes, separated by commas"
        />
      </label>
      <p className="commit-hint">
        Include <code>({task.id})</code> in a Git commit subject to link it automatically.
      </p>
      {d?.body.trim() && <details>
        <summary>View Markdown</summary>
        <pre>{d.body.trim()}</pre>
      </details>}
    </TaskEditor>
  );
}
