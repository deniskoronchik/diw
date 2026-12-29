import { useEffect, useRef, type ReactNode } from 'react';
import { statuses, type Task } from './plan';
import { taskStatus } from './taskWorkflow';

interface EditorProps {
  mode: 'create' | 'edit';
  heading: ReactNode;
  properties: ReactNode;
  children: ReactNode;
  saving: boolean;
  disabled: boolean;
  error: string;
  close: () => void;
  save: () => Promise<void>;
}

export function TaskEditor({
  mode, heading, properties, children, saving, disabled, error, close, save,
}: EditorProps) {
  const dialog = useRef<HTMLDialogElement>(null);
  const creating = mode === 'create';

  useEffect(() => {
    const element = dialog.current!;
    element.showModal();
    if (!creating) element.focus();
    return () => element.close();
  }, [creating]);

  return (
    <dialog
      ref={dialog}
      className="task-dialog task-editor"
      aria-label={creating ? 'Create a task' : undefined}
      aria-labelledby={creating ? undefined : 'task-id detail'}
      onCancel={(event) => {
        event.preventDefault();
        if (!saving) close();
      }}
    >
      <form id={mode + '-task'} onSubmit={(event) => {
        event.preventDefault();
        if (!saving && !disabled) void save();
      }}>
        <div className="task-editor-heading">
          {heading}
          <button type="button" className="close" aria-label="Close task" disabled={saving} onClick={close}>
            ×
          </button>
        </div>
        <fieldset className="task-properties" disabled={saving} aria-label="Task properties">
          {properties}
        </fieldset>
        <div className="task-editor-body">{children}</div>
        {error && <p className="error" role="alert">{error}</p>}
        <footer>
          <button type="button" disabled={saving} onClick={close}>Cancel</button>
          <button className="primary" disabled={saving || disabled}>
            {saving ? 'Saving…' : creating ? 'Create task' : 'Save changes'}
          </button>
        </footer>
      </form>
    </dialog>
  );
}

export function TaskDependencies({ dependencies, waiting }: {
  dependencies: Task[];
  waiting: boolean;
}) {
  return (
    <>
      <h3>Dependencies</h3>
      {dependencies.length === 0 && <p>None</p>}
      {dependencies.map((dep) => (
        <div key={dep.id} className="dependency">
          <span>{dep.id} · {dep.title}</span>
          <span className={taskStatus(dep)}>{statuses[taskStatus(dep)]}</span>
        </div>
      ))}
      {waiting && <p className="task-notice">Waiting for dependencies</p>}
    </>
  );
}
