import type { Step } from './plan';
import type { DraftStep } from './taskWorkflow';

interface Props {
  criteria?: boolean;
  steps: DraftStep[];
  setSteps: (steps: DraftStep[]) => void;
  saving: boolean;
  closed?: boolean;
  text?: string;
  percent?: number;
  warn?: boolean;
}

export function TaskChecklist({ criteria, steps, setSteps, saving, closed, text, percent, warn }: Props) {
  const item = criteria ? 'criterion' : 'step';
  const label = criteria ? 'Criterion' : 'Step';
  const heading = item + '-heading';
  const completed = steps.filter((step) => step.status === 'done').length;

  function edit(index: number, change: Partial<Step>) {
    setSteps(steps.map((step, i) => (i === index ? { ...step, ...change } : step)));
  }

  return (
    <section className="steps" aria-labelledby={heading}>
      <div className="line">
        <h3 id={heading}>{criteria ? 'Acceptance criteria' : 'Steps'}</h3>
        {steps.length > 0 && (
          <span aria-live="polite">
            {completed}/{steps.length} done · {percent ?? Math.floor((100 * completed) / steps.length)}%
          </span>
        )}
      </div>
      {steps.length > 0 && (
        <progress aria-label={label + ' progress'} value={completed} max={steps.length} />
      )}
      {text && <p className="task-copy">{text}</p>}
      {!steps.length && !text && <p>{criteria ? 'No acceptance criteria yet.' : 'No steps yet.'}</p>}
      {steps.map((step, index) => (
        <div className="step" key={index}>
          <input
            type="checkbox"
            aria-label={`${label} ${index + 1}: ${step.title || 'New ' + item}`}
            checked={step.status === 'done'}
            disabled={saving || closed}
            onChange={(event) => edit(index, { status: event.target.checked ? 'done' : 'todo' })}
          />
          <textarea
            aria-label={`${label} ${index + 1} title`}
            placeholder={criteria ? 'Describe the expected outcome' : 'Describe the step'}
            rows={2}
            disabled={saving}
            readOnly={closed}
            required
            value={step.title}
            onChange={(event) => edit(index, { title: event.target.value.replace(/[\r\n]+/g, ' ') })}
          />
          {!closed && <button
            type="button"
            disabled={saving}
            aria-label={`Remove ${item} ${index + 1}`}
            onClick={() => setSteps(steps.filter((_, i) => i !== index))}
          >
            ×
          </button>}
        </div>
      ))}
      {!closed && <button
        type="button"
        disabled={saving}
        onClick={() => setSteps([...steps, { title: '', status: 'todo' }])}
      >
        + Add {item}
      </button>}
      {warn && <p role="alert">Complete all steps and acceptance criteria before saving as Done.</p>}
    </section>
  );
}
