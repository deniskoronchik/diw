export const statuses = {
  todo: 'To do',
  in_progress: 'In progress',
  blocked: 'Blocked',
  done: 'Done',
  review: 'In review',
  cancelled: 'Cancelled',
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
  priority: 'P0' | 'P1' | 'P2' | 'P3';
  details?: TaskDetails;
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

export interface TaskDetails {
  assignee: string | null;
  group: string | null;
  parent: string | null;
  order: number | null;
  tags: string[];
  release: string | null;
  blocked: boolean;
  blockedReason: string | null;
  waiting: boolean;
  criteria: Step[];
  criteriaText: string;
  stepsText: string;
  body: string;
  description: string;
  notes: string;
}

export interface Directory {
  schemaVersion: number;
  groups: { id: string; title: string; status: string; color: string | null; order: number | null }[];
  releases: { id: string; title: string }[];
  tags: Record<string, { name: string; color: string | null }>;
  review: number;
  cancelled: number;
}

export interface Plan {
  directory?: Directory;
  project: { name: string; roadmap: string; docs?: string };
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

export type ArtworkKind = 'logo' | 'favicon' | 'banner' | 'mascot';

type PlanUpdate = { version: string } & (
  | { name: string; appearance: Plan['appearance']; uploads?: Partial<Record<ArtworkKind, string>> }
  | { actor?: string; operation: { action: string; [key: string]: unknown } }
  | (Pick<Task, 'status' | 'evidence'> & {
      commits?: string[];
      steps?: Step[];
      result?: TaskResult;
    })
);

export async function fetchPlan(url = '/api/plan', update?: PlanUpdate): Promise<Plan> {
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
