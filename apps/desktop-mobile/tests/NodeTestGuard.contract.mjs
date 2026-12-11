import assert from 'node:assert/strict';
import { spawn, spawnSync } from 'node:child_process';
import { once } from 'node:events';
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';
import { setTimeout as delay } from 'node:timers/promises';

const runner = fileURLToPath(new URL('../../../scripts/run-node-test.mjs', import.meta.url));
const windows = process.platform === 'win32';

function run(options, code) {
  const result = spawnSync(process.execPath, [runner, ...options, '--', '-e', code],
    { encoding: 'utf8', timeout: 16_000 });
  assert.ifError(result.error);
  const match = result.stderr.match(/^\[node-test\] log: (.+)$/m);
  assert.ok(match, result.stderr);
  return { ...result, log: readFileSync(match[1].trim(), 'utf8') };
}

function tree(childCode, ignoreSignal = false) {
  return `
    const { spawn } = require('node:child_process');
    ${ignoreSignal ? 'process.on("SIGTERM", () => {});' : ''}
    const child = spawn(process.execPath, ['-e', ${JSON.stringify(childCode)}], { stdio: 'inherit' });
    console.log('fixture pids=' + process.pid + ',' + child.pid);
    setInterval(() => {}, 1000);
  `;
}

function alive(pid) {
  try {
    process.kill(pid, 0);
    if (windows) return true;
    const p = spawnSync('/bin/ps', ['-p', String(pid), '-o', 'stat='], { encoding: 'utf8' });
    return p.status === 0 && !p.stdout.trim().startsWith('Z');
  } catch (error) {
    if (error.code !== 'ESRCH') throw error;
    return false;
  }
}

function assertTreeStopped(result) {
  const pids = result.stdout.match(/fixture pids=(\d+),(\d+)/);
  assert.ok(pids, result.log);
  for (const pid of pids.slice(1)) assert.equal(alive(Number(pid)), false, `fixture PID ${pid} still running`);
}

test('preserves normal output and exit status in the log', () => {
  const success = run([], 'console.log("guard success")');
  assert.equal(success.status, 0, success.log);
  assert.match(success.log, /guard success/);
  const failed = run([], 'console.error("fixture failure"); process.exitCode = 7');
  assert.equal(failed.status, 7, failed.log);
  assert.match(failed.log, /fixture failure/);
});

test('memory limit sees a grandchild allocating outside the V8 heap', () => {
  const result = run(['--memory-mib', '144', '--timeout-ms', '8000'],
    tree('globalThis.fixture = Buffer.alloc(180 * 1024 ** 2, 27); setInterval(() => {}, 1000);'));
  assert.equal(result.status, 137, result.log);
  assert.match(result.log, /over limit: \d+ MiB; pid=\d+:/);
  assert.match(result.log, /reason=memory limit/);
  assertTreeStopped(result);
});

test('timeout stops resistant children and leaves unrelated processes running', async () => {
  const unrelated = spawn(process.execPath, ['-e', 'setInterval(() => {}, 1000)'], { stdio: 'ignore' });
  const closed = once(unrelated, 'close');
  try {
    const result = run(['--timeout-ms', '1350'],
      tree('process.on("SIGTERM", () => {}); setInterval(() => {}, 1000);', true));
    assert.equal(result.status, 124, result.log);
    assert.match(result.log, /reason=timeout/);
    assertTreeStopped(result);
    assert.equal(alive(unrelated.pid), true);
  } finally {
    unrelated.kill('SIGKILL');
    await closed;
  }
});

test('SIGTERM to the guard cleans its running test tree', { skip: windows }, async () => {
  const child = spawn(process.execPath, [runner, '--timeout-ms', '8000', '--', '-e',
    tree('setInterval(() => {}, 1000);')], { stdio: ['ignore', 'pipe', 'pipe'] });
  let stdout = '';
  let stderr = '';
  child.stderr.on('data', chunk => { stderr += chunk; });
  child.stdout.on('data', chunk => { stdout += chunk; });
  const closed = once(child, 'close');
  try {
    for (let i = 0; i < 100 && !stdout.includes('fixture pids='); i++) await delay(30);
    assert.ok(stdout.includes('fixture pids='), stderr);
    child.kill('SIGTERM');
    const [code] = await closed;
    assert.equal(code, 143, stderr);
    assert.match(stderr, /reason=SIGTERM/);
    assertTreeStopped({ stdout, log: stderr });
  } finally {
    if (child.exitCode === null && child.signalCode === null) child.kill('SIGTERM');
    await closed;
  }
});
