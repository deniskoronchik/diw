import { useEffect, useRef, useState } from 'react';
import {
  fetchPlan,
  statuses,
  type Plan,
  type Status,
  type Step,
  type Task,
  type TaskResult,
} from './plan';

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
  const dialog = useRef<HTMLDialogElement>(null);
  const [status, setStatus] = useState(task.status);
  const [steps, setSteps] = useState(task.steps);
  const completed = steps.filter((step) => step.status === 'done').length;
  const unfinished = completed < steps.length;
  const [evidence, setEvidence] = useState(task.evidence === '—' ? '' : task.evidence);
  const [result, setResult] = useState<TaskResult>(
    task.result ?? { changes: '', review: '', questions: '' },
  );
  const [linked, setLinked] = useState(task.commits);
  const [newHashes, setNewHashes] = useState('');
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState('');
  const dependencies = plan.phases
    .flatMap((p) => p.tasks)
    .filter((t) => task.dependsOn.includes(t.id));
  const waiting = dependencies.some((dep) => dep.status !== 'done');
  const required = status === 'blocked' || status === 'done';
  const showResult = status === 'done' || !!task.result;
  const needsResult =
    showResult &&
    (task.status !== 'done' || !!task.result || Object.values(result).some((text) => text.trim()));

  useEffect(() => {
    const element = dialog.current!;
    element.showModal();
    return () => element.close();
  }, []);

  function editStep(index: number, change: Partial<Step>) {
    setSteps(steps.map((step, i) => (i === index ? { ...step, ...change } : step)));
  }

  async function save() {
    setSaving(true);
    setError('');
    try {
      const additions = newHashes.split(/[\s,]+/).filter(Boolean);
      const commits =
        additions.length || linked.length !== task.commits.length
          ? [...linked.filter((c) => !c.automatic).map((c) => c.hash), ...additions]
          : undefined;
      saved(
        await fetchPlan('/api/tasks/' + task.id, {
          version: plan.version,
          status,
          evidence,
          steps: steps === task.steps ? undefined : steps,
          commits,
          result: needsResult ? result : undefined,
        }),
      );
    } catch (reason) {
      setError(String(reason));
      setSaving(false);
    }
  }

  return (
    <dialog
      ref={dialog}
      aria-labelledby="detail"
      onCancel={(event) => {
        event.preventDefault();
        if (!saving) close();
      }}
    >
      <form
        onSubmit={(event) => {
          event.preventDefault();
          void save();
        }}
      >
        <div className="line">
          <strong className="code">
            {task.id} · {task.priority}
          </strong>
          <button
            type="button"
            className="close"
            aria-label="Close task"
            disabled={saving}
            onClick={close}
          >
            ×
          </button>
        </div>
        <h2 id="detail">{task.title}</h2>
        <h3>Acceptance criteria</h3>
        <p>{task.acceptance}</p>
        <h3>Dependencies</h3>
        {dependencies.length === 0 ? (
          <p>None</p>
        ) : (
          dependencies.map((dep) => (
            <div key={dep.id} className="dependency">
              <span>
                {dep.id} · {dep.title}
              </span>
              <span className={dep.status}>{statuses[dep.status]}</span>
            </div>
          ))
        )}
        <label>
          Status
          <select
            value={status}
            disabled={saving}
            onChange={(event) => setStatus(event.target.value as Status)}
          >
            {Object.entries(statuses).filter(([key]) => !['review', 'cancelled'].includes(key)).map(([key, label]) => (
              <option
                key={key}
                value={key}
                disabled={waiting && key !== task.status && (key === 'done' || key === 'in_progress')}
              >
                {label}
              </option>
            ))}
          </select>
        </label>
        <section className="steps" aria-labelledby="steps-heading">
          <div className="line">
            <h3 id="steps-heading">Steps</h3>
            {steps.length > 0 && (
              <span aria-live="polite">
                {completed}/{steps.length} done · {Math.floor((100 * completed) / steps.length)}%
              </span>
            )}
          </div>
          {steps.length > 0 && (
            <progress aria-label="Step progress" value={completed} max={steps.length} />
          )}
          {steps.map((step, index) => (
            <div className="step" key={index}>
              <input
                type="checkbox"
                aria-label={`Step ${index + 1}: ${step.title || 'New step'}`}
                checked={step.status === 'done'}
                disabled={saving}
                onChange={(event) =>
                  editStep(index, { status: event.target.checked ? 'done' : 'todo' })
                }
              />
              <textarea
                aria-label={`Step ${index + 1} title`}
                placeholder="Describe the step"
                rows={2}
                disabled={saving}
                required
                value={step.title}
                onChange={(event) =>
                  editStep(index, { title: event.target.value.replace(/[\r\n]+/g, ' ') })
                }
              />
              <button
                type="button"
                disabled={saving}
                aria-label={`Remove step ${index + 1}`}
                onClick={() => setSteps(steps.filter((_, i) => i !== index))}
              >
                ×
              </button>
            </div>
          ))}
          <button
            type="button"
            disabled={saving}
            onClick={() => setSteps([...steps, { title: '', status: 'todo' }])}
          >
            + Add step
          </button>
          {status === 'done' && unfinished && (
            <p role="alert">Finish all steps or change the task status before saving.</p>
          )}
        </section>
        <label>
          {status === 'blocked' ? 'Reason for blocking' : 'Verification evidence'}
          {required ? ' *' : ''}
          <input
            value={evidence}
            disabled={saving}
            required={required}
            onChange={(event) => setEvidence(event.target.value)}
            placeholder={
              status === 'blocked'
                ? 'What prevents work?'
                : 'Record the check and result in English'
            }
          />
        </label>
        {showResult && (
          <fieldset className="task-result" disabled={saving}>
            <legend>Task result</legend>
            {resultFields.map(({ key, label, hint }) => (
              <label key={key}>
                {label}
                {needsResult ? ' *' : ''}
                <textarea
                  rows={2}
                  required={needsResult}
                  placeholder={hint}
                  value={result[key]}
                  onChange={(event) =>
                    setResult({ ...result, [key]: event.target.value.replace(/[\r\n]+/g, ' ') })
                  }
                />
              </label>
            ))}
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
        {error && (
          <p className="error" role="alert">
            {error}
          </p>
        )}
        <footer>
          <button type="button" disabled={saving} onClick={close}>
            Cancel
          </button>
          <button
            className="primary"
            disabled={saving || (required && !evidence.trim()) || (status === 'done' && unfinished)}
          >
            {saving ? 'Saving…' : 'Save changes'}
          </button>
        </footer>
      </form>
    </dialog>
  );
}
