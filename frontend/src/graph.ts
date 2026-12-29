import type { Phase, Task } from './plan';

export type GraphMode = 'dependencies' | 'hierarchy';

interface Vertex {
  task: Task;
  phase: Phase;
  level: number;
  incoming: Vertex[];
  outgoing: Vertex[];
}

interface Edge {
  from: Vertex;
  to: Vertex;
  cross: boolean;
}

// Rust validates both DAGs independently. Rank the whole plan before hiding any tasks.
export function taskGraph(phases: Phase[], mode: GraphMode) {
  const vertices = new Map<string, Vertex>();
  const edges: Edge[] = [];
  for (const phase of phases) {
    for (const task of phase.tasks) {
      vertices.set(task.id, { task, phase, level: 0, incoming: [], outgoing: [] });
    }
  }
  const remaining = new Map<Vertex, number>();
  const queue: Vertex[] = [];
  for (const to of vertices.values()) {
    const parent = to.task.details?.parent;
    const ids = mode === 'hierarchy' ? (parent ? [parent] : []) : to.task.dependsOn;
    for (const id of new Set(ids)) {
      const from = vertices.get(id);
      if (!from) continue;
      to.incoming.push(from);
      from.outgoing.push(to);
      edges.push({ from, to, cross: from.phase !== to.phase });
    }
    remaining.set(to, to.incoming.length);
    if (!to.incoming.length) queue.push(to);
  }
  for (const from of queue) {
    for (const to of from.outgoing) {
      to.level = Math.max(to.level, from.level + 1);
      const left = remaining.get(to)! - 1;
      remaining.set(to, left);
      if (!left) queue.push(to);
    }
  }
  return { phases, vertices, edges };
}

type Graph = ReturnType<typeof taskGraph>;

// Walk each direction separately so siblings of a selected task stay out of its chain.
export function related(start: Vertex, direct = false) {
  const result = new Set([start]);
  for (const direction of ['incoming', 'outgoing'] as const) {
    const queue = [start];
    for (const node of queue) {
      for (const next of node[direction]) {
        if (result.has(next)) continue;
        result.add(next);
        if (!direct) queue.push(next);
      }
    }
  }
  return result;
}

export function graphScope(graph: Graph, matches: Task[], focus?: Vertex) {
  const matched = new Set(matches.map(t => t.id));
  const shown = focus ? related(focus) : new Set<Vertex>();
  if (!focus) {
    for (const id of matched) {
      const node = graph.vertices.get(id);
      if (node) for (const neighbor of related(node, true)) shown.add(neighbor);
    }
  }
  const edges = graph.edges.filter(({ from, to }) => shown.has(from) && shown.has(to));
  return { ...graph, matched, shown, edges };
}

interface Lane {
  phase: Phase;
  top: number;
  height: number;
  folded: boolean;
  incoming: number;
  outgoing: number;
  destinations: Map<Phase, number>;
}

interface Box {
  node: Vertex;
  lane: Lane;
  x: number;
  y: number;
  column: number;
}

interface LayoutOptions {
  overview: boolean;
  folded: string[];
  width: number;
  crossOnly: boolean;
}

export function graphLayout(scope: ReturnType<typeof graphScope>, options: LayoutOptions) {
  const { overview, folded, width } = options;
  const levels = [...new Set(Array.from(scope.shown, n => n.level))].sort((a, b) => a - b);
  const columns = new Map(levels.map((level, i) => [level, i]));
  const sidebar = width < 600 ? 98 : 148;
  const space = width - sidebar - 32;
  const unit = Math.max(104, Math.min(136, Math.floor(space / Math.max(1, levels.length))));
  const gap = overview ? Math.floor(unit * 0.34) : 54;
  const longIds = overview && Array.from(scope.shown).some(node => node.task.id.length > 6);
  const w = overview ? Math.max(longIds ? 90 : 68, unit - gap) : 214;
  const h = overview ? 34 : 80;
  const row = h + (overview ? 9 : 14);
  const perRow = Math.max(1, Math.floor((space + gap) / (w + gap)));
  const boxes = new Map<Vertex, Box>();
  const lanes: Lane[] = [];
  const byPhase = new Map<Phase, Lane>();
  let right = width;
  let top = 0;
  for (const phase of scope.phases) {
    const nodes = phase.tasks.map(t => scope.vertices.get(t.id)!).filter(n => scope.shown.has(n));
    if (!nodes.length) continue;
    const lane: Lane = {
      phase, top, folded: folded.includes(phase.id), height: 0,
      incoming: 0, outgoing: 0, destinations: new Map(),
    };
    lanes.push(lane);
    byPhase.set(phase, lane);
    const stacks = new Map<number, Vertex[]>();
    const isolated: Vertex[] = [];
    let rows = 0;
    for (const n of nodes) {
      if (!n.incoming.length && !n.outgoing.length) {
        isolated.push(n);
        continue;
      }
      const col = columns.get(n.level)!;
      const stack = stacks.get(col) ?? [];
      stack.push(n);
      stacks.set(col, stack);
      rows = Math.max(rows, stack.length);
    }
    function place(node: Vertex, column: number, index: number) {
      const x = sidebar + 16 + column * (w + gap);
      const y = top + 16 + index * row;
      boxes.set(node, { node, lane, x, y, column });
      if (!lane.folded) right = Math.max(right, x + w + 16);
    }
    for (const [col, stack] of stacks) {
      stack.forEach((node, i) => place(node, col, i + (rows - stack.length) / 2));
    }
    isolated.forEach((node, i) => place(node, i % perRow, rows + Math.floor(i / perRow)));
    lane.height = lane.folded ? 60 : (rows + Math.ceil(isolated.length / perRow) - 1) * row + h + 32;
    top += lane.height;
  }

  // Group only the displayed endpoints. Collapsing groups can create apparent cycles
  // even when the underlying tasks have an unambiguous order.
  const bundles = new Map<string, Edge[]>();
  for (const edge of scope.edges) {
    const { from, to, cross } = edge;
    const a = byPhase.get(from.phase)!;
    const b = byPhase.get(to.phase)!;
    if (cross) {
      a.outgoing++;
      b.incoming++;
      if (a.folded && b.folded) {
        a.destinations.set(b.phase, (a.destinations.get(b.phase) ?? 0) + 1);
        continue;
      }
    } else if (options.crossOnly || a.folded) continue;
    const key = JSON.stringify([a.folded ? a.top : from.task.id, b.folded ? b.top : to.task.id]);
    const bundle = bundles.get(key) ?? [];
    bundle.push(edge);
    bundles.set(key, bundle);
  }
  const links = Array.from(bundles, ([key, edges]) => {
    const { from, to } = edges[0];
    const a = boxes.get(from)!;
    const b = boxes.get(to)!;
    const line = route(a, b, w, h, gap);
    if (line.target) right = Math.max(right, line.tip.x + 24);
    return { key, edges, ...line };
  });
  const cards = Array.from(boxes.values()).filter(box => !box.lane.folded);
  return { width: right, height: top, w, h, sidebar, cards, lanes, links };
}

interface Point { x: number; y: number }

function rounded(points: Point[]) {
  let path = 'M' + points[0].x + ' ' + points[0].y;
  for (let i = 1; i < points.length - 1; i++) {
    const a = points[i - 1], b = points[i], c = points[i + 1];
    const r = Math.min(7, Math.hypot(a.x - b.x, a.y - b.y) / 2, Math.hypot(c.x - b.x, c.y - b.y) / 2);
    const near = (p: Point) => (b.x + Math.sign(p.x - b.x) * r) + ' ' + (b.y + Math.sign(p.y - b.y) * r);
    path += ' L' + near(a) + ' Q' + b.x + ' ' + b.y + ' ' + near(c);
  }
  const end = points[points.length - 1];
  return path + ' L' + end.x + ' ' + end.y;
}

// Reserve the gutters between columns for vertical runs. Long edges skip columns
// along the clear strip at the lane boundary, never through an intervening card.
function route(a: Box, b: Box, w: number, h: number, gap: number) {
  const down = b.lane.top > a.lane.top;
  const source = a.lane.folded;
  const target = b.lane.folded;
  const x = a.x + w;
  const offset = (a.node.outgoing.indexOf(b.node) % 3 - 1) * 5;
  const y = source ? a.lane.top + (down ? a.lane.height : 0) : a.y + h / 2;
  const end = target ? b.lane.top + (down ? 0 : b.lane.height)
    : b.y + h / 2 + Math.min(2, b.node.incoming.indexOf(a.node)) * 6;
  const left = x + gap / 2 + offset;
  const right = b.x - gap / 2 + offset;
  let points: Point[];
  if (source) {
    points = [{ x: right, y }, { x: right, y: end }, { x: b.x, y: end }];
  } else if (target) {
    points = [{ x, y }, { x: left, y }, { x: left, y: end }];
  } else {
    points = [{ x, y }, { x: left, y }];
    if (b.column > a.column + 1) {
      const bend = a.lane.top + (down ? a.lane.height - 8 : 8) + offset / 2;
      points.push({ x: left, y: bend }, { x: right, y: bend });
    }
    points.push({ x: right, y: end }, { x: b.x, y: end });
  }
  const anchor = points[source ? 0 : points.length - 1];
  return { path: rounded(points), anchor, tip: points[points.length - 1], target, down };
}
