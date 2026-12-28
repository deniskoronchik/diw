export const statuses = {
  todo: 'To do',
  in_progress: 'In progress',
  blocked: 'Blocked',
  done: 'Done',
};

export type Status = keyof typeof statuses;

export interface Step {
  title: string;
  status: 'todo' | 'done';
}

export interface StepProgress {
  done: number;
  total: number;
  percent: number;
}

export interface TaskCommit {
  hash: string;
  subject: string | null;
  url: string | null;
  automatic: boolean;
}

export interface TaskResult {
  changes: string;
  review: string;
  questions: string;
}

export interface Task {
  id: string;
  title: string;
  priority: 'P0' | 'P1' | 'P2';
  status: Status;
  available: boolean;
  blocker: boolean;
  dependsOn: string[];
  acceptance: string;
  evidence: string;
  steps: Step[];
  progress: StepProgress | null;
  result: TaskResult | null;
  commits: TaskCommit[];
}

export interface Phase {
  id: string;
  title: string;
  release: boolean;
  tasks: Task[];
}

export interface Plan {
  project: { name: string; roadmap: string };
  appearance: {
    title: string;
    subtitle: string;
    accent: string | null;
    logo: string | null;
    favicon: string | null;
    banner: string | null;
    mascot: string | null;
  };
  release: { exclude_phases: string[]; blocking_priorities: string[] };
  version: string;
  phases: Phase[];
  summary: {
    total: number;
    done: number;
    todo: number;
    blocked: number;
    inProgress: number;
    blockers: number;
    available: number;
  };
}

export async function fetchPlan(
  url = '/api/plan',
  update?: Pick<Task, 'status' | 'evidence'> & {
    version: string;
    commits?: string[];
    steps?: Step[];
    result?: TaskResult;
  },
): Promise<Plan> {
  const response = await fetch(
    url,
    update && {
      method: 'PATCH',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(update),
    },
  );
  if (!response.ok) throw new Error(await response.text());
  return response.json();
}
