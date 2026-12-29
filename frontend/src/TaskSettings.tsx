import { useState } from 'react';
import type { Task } from './plan';

export function useTaskSettings(task?: Task, groupId = '') {
  const d = task?.details;
  const [priority, setPriority] = useState(task?.priority ?? 'P2');
  const [group, setGroup] = useState(d ? d.group ?? '' : groupId === '_ungrouped' ? '' : groupId);
  const [release, setRelease] = useState(d?.release ?? '');
  const [assignee, setAssignee] = useState(d?.assignee ?? '');
  const [tags, setTags] = useState(d?.tags ?? []);
  const [dependencyIds, setDependencyIds] = useState(task?.dependsOn ?? []);

  const fields: Record<string, string | string[]> = {};
  if (priority !== (task?.priority ?? 'P2')) fields.priority = priority;
  if (group !== (d?.group ?? '')) fields.group = group;
  if (release !== (d?.release ?? '')) fields.release = release;
  if (assignee !== (d?.assignee ?? '')) fields.assignee = assignee;
  if (tags.join(',') !== (d?.tags ?? []).join(',')) fields.tags = tags;
  if (dependencyIds.join(',') !== (task?.dependsOn ?? []).join(',')) {
    fields.depends_on = dependencyIds;
  }

  return {
    priority, setPriority, group, setGroup, release, setRelease, assignee, setAssignee,
    tags, setTags, dependencyIds, setDependencyIds,
    fields: Object.keys(fields).length ? fields : undefined,
  };
}
