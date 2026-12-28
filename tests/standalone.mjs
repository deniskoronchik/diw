import assert from 'node:assert/strict';
import { execFileSync, spawn } from 'node:child_process';
import { once } from 'node:events';
import { copyFileSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createInterface } from 'node:readline';
import test from 'node:test';

const metadata = JSON.parse(execFileSync('cargo', ['metadata', '--locked', '--no-deps', '--format-version', '1']));
const { version } = metadata.packages.find((pkg) => pkg.name === 'diw');

test('release tags match the application version exactly', () => {
  const check = (tag) => execFileSync(process.execPath, ['scripts/release-tag.mjs', 'check'], {
    env: { ...process.env, GITHUB_REF_NAME: tag }, stdio: 'pipe',
  });
  check(`v${version}`);
  assert.throws(() => check(`v${version}-other`), (error) => error.stderr.includes('Expected tag'));
});

test('Windows file properties identify the release', { skip: process.platform !== 'win32' }, () => {
  const properties = JSON.parse(execFileSync('powershell.exe', ['-NoProfile', '-Command',
    '(Get-Item target/release/diw.exe).VersionInfo | Select-Object FileVersion,ProductName,ProductVersion | ConvertTo-Json',
  ], { windowsHide: true }));
  assert.equal(properties.ProductName, 'diw');
  assert.equal(properties.ProductVersion, version);
  assert.equal(properties.FileVersion, version.split(/[-+]/)[0] + '.0');
});

test('a copied binary can initialize, serve and edit a roadmap', { timeout: 30000 }, async (t) => {
  const cwd = mkdtempSync(join(tmpdir(), 'diw-package-'));
  t.after(() => rmSync(cwd, { recursive: true, force: true, maxRetries: 3 }));
  const file = process.platform === 'win32' ? 'diw.exe' : 'diw';
  const bin = join(cwd, file);
  copyFileSync(join('target', 'release', file), bin);
  const options = { cwd, env: { ...process.env, PATH: '' }, windowsHide: true };
  const run = (...args) => execFileSync(bin, args, { ...options, encoding: 'utf8', timeout: 10000 });
  const read = (...args) => JSON.parse(run(...args, '--json'));
  const save = (name, value) => writeFileSync(join(cwd, name), value);
  const load = (name) => readFileSync(join(cwd, name), 'utf8');

  assert.equal(run('--version').trim(), `diw ${version}`);
  const help = run('help');
  assert.equal(run(), help);
  assert.equal(help, run('--help'));
  assert.match(help, /Development in Writing/);
  assert.match(help, /diw agent/);
  assert.match(help, /diw customize/);
  const customize = run('customize');
  assert.match(customize, /2400 × 400 px/);
  assert.match(customize, /\.diw\/config\.toml/);
  assert.match(customize, /\[appearance\]/);
  assert.match(help, /diw serve --port 0/);
  assert.match(run('help', 'init'), /--agent/);
  assert.match(run('help', 'serve'), /--port/);
  save('AGENTS.md', 'Local instructions');
  const guide = run('agent');
  const firstRun = run('init');
  assert.match(firstRun, /diw help/);
  assert.match(firstRun, /diw list --ready/);
  assert.match(firstRun, /diw serve/);
  assert.match(firstRun, /diw customize/);
  assert.match(firstRun, /Run diw agent/);
  assert.equal(run(), help);
  assert.equal(run('--port', '0'), run('summary'));
  assert.deepEqual(read(), read('summary'));
  assert.ok(run('init', '--agent', 'codex').includes('Read .agents/skills/diw/SKILL.md'));
  assert.match(load('diw.toml'), /blocking_priorities/);
  assert.equal(read('summary').summary.total, 2);
  save('CLAUDE.md', 'Local instructions');
  run('init', '--agent', 'claude');
  run('init', '--agent', 'generic');
  assert.equal(load('.claude/skills/diw/SKILL.md'), guide);
  assert.equal(load('.diw/AGENT.md'), guide);
  assert.equal(load('CLAUDE.md'), 'Local instructions');
  const skill = '.agents/skills/diw/SKILL.md';
  assert.equal(load(skill), guide);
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
    const url = line.match(/^Open (http:\/\/127\.0\.0\.1:\d+) in your browser/)[1];
    const port = new URL(url).port;
    assert.throws(
      () => execFileSync(bin, ['serve', '--port', port], { ...options, stdio: 'pipe', timeout: 5000 }),
      (error) => error.status === 1 && error.stderr.toString().includes(`Port ${port} is busy`),
    );
    for (const resource of ['/', '/app.js', '/app.css', '/diw.svg']) {
      const response = await fetch(url + resource);
      assert.equal(response.status, 200);
      const body = await response.text();
      assert.ok(body.length);
      if (resource === '/app.js') assert.ok(body.includes(version));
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

test('a copied binary can import, serve and edit a directory project', { timeout: 45000 }, async (t) => {
  const cwd = mkdtempSync(join(tmpdir(), 'diw-directory-'));
  t.after(() => rmSync(cwd, { recursive: true, force: true, maxRetries: 3 }));
  const file = process.platform === 'win32' ? 'diw.exe' : 'diw';
  const bin = join(cwd, file);
  copyFileSync(join('target', 'release', file), bin);
  const options = { cwd, env: { ...process.env, PATH: '', TMPDIR: cwd, TEMP: cwd, TMP: cwd }, windowsHide: true };
  const run = (...args) => execFileSync(bin, args, { ...options, encoding: 'utf8', stdio: 'pipe' });
  const read = (...args) => JSON.parse(run(...args, '--json'));
  const load = (name) => readFileSync(join(cwd, name), 'utf8');
  run('init');
  const source = load('ROADMAP.md');
  const preview = read('import', 'ROADMAP.md', '--dry-run');
  assert.equal(preview.dryRun, true);
  assert.equal(preview.backup, null);
  const converted = read('import', 'ROADMAP.md');
  assert.equal(readFileSync(join(converted.backup, 'ROADMAP.md'), 'utf8'), source);
  assert.equal(read('summary').directory.schemaVersion, 1);
  assert.equal(read('check').counts.tasks, 2);
  assert.equal(read('--plan', 'ROADMAP.md', 'check').valid, true);
  const server = spawn(bin, ['serve', '--port', '0'], { ...options, stdio: ['ignore', 'pipe', 'pipe'] });
  try {
    const lines = createInterface({ input: server.stdout });
    const [line] = await once(lines, 'line', { signal: AbortSignal.timeout(12000) });
    const url = line.match(/http:\/\/127\.0\.0\.1:\d+/)[0];
    const plan = await (await fetch(url + '/api/plan')).json();
    const claim = await fetch(url + '/api/tasks/TASK-001', {
      method: 'PATCH',
      headers: { 'Content-Type': 'application/json', origin: url },
      body: JSON.stringify({ version: plan.version, actor: 'sam', operation: { action: 'start' } }),
    });
    assert.equal(claim.status, 200);
    const updated = await claim.json();
    assert.equal(read('show', 'TASK-001').task.details.assignee, 'sam');
    run('block', 'TASK-001', 'Pending access', '--if-version', updated.version);
    const refreshed = await (await fetch(url + '/api/plan')).json();
    assert.equal(refreshed.phases[0].tasks[0].details.blocked, true);
    assert.equal(load('ROADMAP.md'), source);
    assert.equal(read('--plan', 'ROADMAP.md', 'show', 'TASK-001').task.status, 'todo');
  } finally {
    if (server.exitCode === null && server.signalCode === null) {
      const exited = once(server, 'exit');
      server.kill();
      await exited;
    }
  }
});
