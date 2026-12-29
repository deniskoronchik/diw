import assert from 'node:assert/strict';
import test from 'node:test';
import { graphLayout, graphScope, related, taskGraph } from '../frontend/src/graph.ts';

const task = (id, dependsOn = [], parent = null) => ({ id, dependsOn, details: { parent } });
const a = task('A');
const b = task('B', ['A']);
const c = task('C', ['A'], 'B');
const d = task('D', ['B', 'C'], 'C');
const e = task('E', ['D']);
const phases = [
  { id: 'api', tasks: [a, d] },
  { id: 'app', tasks: [c, b] },
  { id: '_ungrouped', tasks: [e] },
];
const tasks = phases.flatMap(p => p.tasks);
const graph = taskGraph(phases, 'dependencies');
const scope = graphScope(graph, tasks);
const options = { width: 1000, folded: [], overview: false, crossOnly: false };
const ids = nodes => Array.from(nodes, n => n.task.id).sort();

test('Rank dependencies across lanes, even when source order and group order disagree', () => {
  const view = graphLayout(scope, options);
  assert.deepEqual(view.lanes.map(lane => lane.phase.id), ['api', 'app', '_ungrouped']);
  assert.equal(view.cards.length, tasks.length);
  assert.equal(view.links.length, 5);
  const pos = Object.fromEntries(view.cards.map(box => [box.node.task.id, box]));
  assert.equal(pos.B.column, pos.C.column);
  assert.ok(pos.C.y + view.h < pos.B.y);
  assert.equal(pos.D.column, 2);
  assert.equal(pos.E.column, 3);
  assert.ok(view.links.every(link => !link.path.includes('NaN')));
});

test('Hierarchy uses only parent, including cross-group subtasks', () => {
  const tree = taskGraph(phases, 'hierarchy');
  assert.deepEqual(tree.edges.map(link => [link.from.task.id, link.to.task.id]).sort(), [['B', 'C'], ['C', 'D']]);
  assert.equal(tree.vertices.get('D').level, 2);
  assert.equal(graphLayout(graphScope(tree, tasks), { ...options, crossOnly: true }).links.length, 1);
});

test('Include immediate context once and keep sibling branches out of focus', () => {
  const filtered = graphScope(graph, [b]);
  assert.deepEqual(ids(filtered.shown), ['A', 'B', 'D']);
  assert.deepEqual([...filtered.matched], ['B']);
  assert.deepEqual(ids(related(graph.vertices.get('B'))), ['A', 'B', 'D', 'E']);
  assert.deepEqual(ids(graphScope(graph, [b], graph.vertices.get('B')).shown), ['A', 'B', 'D', 'E']);
  assert.equal(graphScope(graph, []).shown.size, 0);
});

test('Collapsing keeps reciprocal links distinct and aggregates counts by destination', () => {
  const partial = graphLayout(scope, { ...options, folded: ['app'] });
  assert.equal(partial.cards.length, 3);
  assert.deepEqual(partial.links.map(link => link.edges.length).sort(), [1, 2, 2]);
  assert.ok(partial.links.every(link => link.tip.x <= partial.width));
  const folded = graphLayout(scope, { ...options, folded: phases.map(p => p.id) });
  assert.equal(folded.cards.length, 0);
  assert.equal(folded.lanes[0].destinations.get(phases[1]), 2);
  assert.equal(folded.lanes[1].destinations.get(phases[0]), 2);
  assert.equal(folded.lanes[0].outgoing, 3);
  assert.equal(folded.lanes[2].incoming, 1);
});

test('Pack unrelated single-file tasks below connected rows at either density', () => {
  const items = Array.from({ length: 10 }, (_, n) => ({ id: String(n), dependsOn: n === 1 ? ['0'] : [] }));
  const plan = taskGraph([{ id: 'Core', tasks: items }], 'dependencies');
  for (const overview of [true, false]) {
    const view = graphLayout(graphScope(plan, items), { ...options, overview });
    assert.equal(view.links.length, 1);
    assert.equal(view.cards.length, 10);
    assert.ok(view.cards[2].y > view.cards[0].y + view.h);
    assert.equal(view.cards[2].y, view.cards[3].y);
    assert.ok(view.cards.every(box => box.x + view.w <= view.width && box.y + view.h <= view.height));
  }
});

test('Layout and chain selection handle a deep plan without recursive traversal', () => {
  const items = Array.from({ length: 500 }, (_, i) => task(String(i), i ? [String(i - 1)] : []));
  const large = taskGraph([{ id: 'pipeline', tasks: items }], 'dependencies');
  assert.equal(large.vertices.get('499').level, 499);
  assert.equal(related(large.vertices.get('250')).size, items.length);
  assert.equal(graphLayout(graphScope(large, items), options).links.length, 499);
});
