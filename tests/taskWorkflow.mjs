import assert from 'node:assert/strict';
import test from 'node:test';
import {
  statusOptions, stepSlots, taskStatus, transitionData, transitionFor,
} from '../frontend/src/taskWorkflow.ts';

test('Single-file tasks keep their original status choices', () => {
  const task = { status: 'todo' };
  assert.deepEqual(statusOptions(task), ['todo', 'in_progress', 'blocked', 'done']);
  assert.equal(transitionFor(task, 'done'), undefined);
});

test('Directory statuses respect readiness, review and manual blocks', () => {
  const task = { status: 'todo', details: { waiting: true } };
  assert.ok(!statusOptions(task).includes('in_progress'));
  task.available = true;
  task.details = {};
  assert.equal(transitionFor(task, 'in_progress'), 'start');
  task.status = 'in_progress';
  assert.equal(transitionFor(task, 'review'), 'review');
  task.details.blocked = true;
  assert.equal(taskStatus(task), 'blocked');
  assert.equal(transitionFor(task, 'in_progress'), 'unblock');
  assert.ok(!statusOptions(task).includes('done'));
  task.details = {};
  task.status = 'review';
  assert.ok(!statusOptions(task).includes('done'));
  task.result = { changes: 'Fixed' };
  task.evidence = 'Passed';
  assert.ok(statusOptions(task).includes('done'));
  assert.equal(transitionFor(task, 'done'), 'accept');
  assert.equal(transitionFor(task, 'in_progress'), 'return');
  task.status = 'done';
  assert.deepEqual(statusOptions(task), ['done', 'todo']);
  assert.equal(transitionFor(task, 'todo'), 'reopen');
});

test('Acceptance keeps recorded evidence and completion sends new results', () => {
  const result = { changes: 'Fixed', review: 'Check the sample', questions: 'None' };
  assert.deepEqual(transitionData('accept', '', '', result), { action: 'accept' });
  assert.deepEqual(transitionData('done', '', 'Passed', result), {
    action: 'done', evidence: 'Passed', ...result,
  });
  assert.deepEqual(transitionData('review', '', 'Passed', result), {
    action: 'review', evidence: 'Passed', changes: 'Fixed',
  });
});

test('Deleting a step retains the source positions of later steps', () => {
  const source = [{ title: 'First', status: 'todo' }, { title: 'Second', status: 'todo' }];
  const draft = source.map((step, original) => ({ ...step, original }));
  assert.equal(stepSlots(source, draft), undefined);
  const added = { title: 'Third', status: 'done' };
  assert.deepEqual(stepSlots(source, [draft[1], added]), [null, source[1], added]);
})
