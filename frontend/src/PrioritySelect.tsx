import type { SelectHTMLAttributes } from 'react';
import type { Task } from './plan';

const priorities = {
  P0: 'Critical',
  P1: 'High',
  P2: 'Normal',
  P3: 'Low',
} satisfies Record<Task['priority'], string>;

interface Props extends SelectHTMLAttributes<HTMLSelectElement> {
  filter?: boolean;
  includeLow?: boolean;
}

export function PrioritySelect({ filter, includeLow = true, value, ...props }: Props) {
  return (
    <select {...props} aria-label="Priority" className={'choice-select priority-select ' + value} value={value}>
      {filter && <option value="">All priorities</option>}
      {Object.entries(priorities).map(([code, name]) =>
        (includeLow || code !== 'P3') && (
          <option key={code} className={code} value={code} data-name={name} aria-label={code + ' ' + name}>
            {code}
          </option>
        ),
      )}
    </select>
  );
}
