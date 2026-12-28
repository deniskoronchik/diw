import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { once } from 'node:events';
import { copyFileSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createInterface } from 'node:readline';
import test from 'node:test';

test('a copied binary can initialize, serve and edit a roadmap', { timeout: 30000 }, async (t) => {
  const cwd = mkdtempSync(join(tmpdir(), 'diw-package-'));
  t.after(() => rmSync(cwd, { recursive: true, force: true, maxRetries: 3 }));
  const file = process.platform === 'win32' ? 'diw.exe' : 'diw';
  const bin = join(cwd, file);
  copyFileSync(join('target', 'release', file), bin);
  const options = { cwd, env: { ...process.env, PATH: '' }, windowsHide: true };
  const run = (...args) => execFileSync(bin, args, { ...options, encoding: 'utf8' });
  const read = (...args) => JSON.parse(run(...args, '--json'));
  const save = (name, value) => writeFileSync(join(cwd, name), value);
  const load = (name) => readFileSync(join(cwd, name), 'utf8');

  assert.match(run('--version'), /^diw /);
  assert.match(run('--help'), /Development in Writing/);
  save('AGENTS.md', 'Local instructions');
  run('init', '--agent', 'codex');
  assert.match(load('diw.toml'), /blocking_priorities/);
  assert.equal(read('summary').summary.total, 2);
  save('CLAUDE.md', 'Local instructions');
  run('init', '--agent', 'claude');
  run('init', '--agent', 'generic');
  assert.match(load('.claude/skills/diw/SKILL.md'), /--if-version/);
  assert.match(load('.diw/AGENT.md'), /--if-version/);
  assert.equal(load('CLAUDE.md'), 'Local instructions');
  const skill = '.agents/skills/diw/SKILL.md';
  assert.match(load(skill), /^name: diw\r?$/m);
  assert.match(load(skill), /diw list --ready --json/);
  assert.match(load(skill), /--if-version/);
  save(skill, 'Local skill');
  save('ROADMAP.md', load('ROADMAP.md') + '\nKeep this note.\n');
  save('diw.toml', '[project]\nname = "Sandbox"\n[release]\nblocking_priorities = ["P1"]\n');
  run('init', '--agent', 'codex');
  assert.equal(load('AGENTS.md'), 'Local instructions');
  assert.equal(load(skill), 'Local skill');
  assert.match(load('ROADMAP.md'), /Keep this note/);
  assert.equal(read('summary').project.name, 'Sandbox');
  assert.equal(read('list', '--ready').tasks[0].id, 'TASK-001');
  const server = spawn(bin, ['serve', '--port', '0'], { ...options, stdio: ['ignore', 'pipe', 'inherit'] });
  try {
    const lines = createInterface({ input: server.stdout });
    const [line] = await once(lines, 'line', { signal: AbortSignal.timeout(10000) });
    const url = line.match(/http:\/\/127\.0\.0\.1:\d+/)[0];
    for (const resource of ['/', '/app.js', '/app.css', '/diw.svg']) {
      const response = await fetch(url + resource);
      assert.equal(response.status, 200);
      assert.ok((await response.text()).length);
    }
    const plan = await (await fetch(url + '/api/plan')).json();
    assert.equal(plan.version, read('summary').version);
    assert.equal(plan.phases[0].tasks[0].blocker, true);
    const patch = (id) => fetch(url + '/api/tasks/' + id, {
      method: 'PATCH',
      headers: { 'content-type': 'application/json', origin: url },
      body: JSON.stringify({ version: plan.version, status: 'in_progress', evidence: '' }),
    });
    assert.equal((await patch('TASK-002')).status, 422);
    const updated = await patch('TASK-001');
    assert.equal(updated.status, 200);
    const fromCli = read('show', 'TASK-001');
    assert.equal(fromCli.version, (await updated.json()).version);
    assert.equal(fromCli.task.status, 'in_progress');
    assert.equal((await patch('TASK-001')).status, 409);
  } finally {
    if (server.exitCode === null && server.signalCode === null) {
      const exited = once(server, 'exit');
      server.kill();
      await exited;
    }
  }
});
