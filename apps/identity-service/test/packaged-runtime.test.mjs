import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { existsSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

test('deployed Windows service runs without the source tree and writes only its assigned root', async t => {
  if (process.platform !== 'win32') return t.skip('Windows sidecar contract');
  const packageRoot = process.env.NANFENG_IDENTITY_PACKAGE;
  if (!packageRoot) return t.skip('set NANFENG_IDENTITY_PACKAGE to a staged package');
  const executable = join(resolve(packageRoot), 'node.exe');
  const server = join(resolve(packageRoot), 'src', 'server.mjs');
  assert.ok(existsSync(executable));
  assert.ok(existsSync(server));
  try {
    await fetch('http://127.0.0.1:17365/health', { signal: AbortSignal.timeout(500) });
    throw new Error('identity port is already occupied; do not reuse another service');
  } catch (error) {
    if (String(error).includes('already occupied')) throw error;
  }
  const root = mkdtempSync(join(tmpdir(), 'nanfeng-identity-sidecar-'));
  const child = spawn(executable, [server], {
    cwd: resolve(packageRoot), windowsHide: true, stdio: ['pipe', 'pipe', 'pipe'],
    env: { ...process.env, NANFENG_IDENTITY_SERVICE_ROOT: root, NANFENG_IDENTITY_MANAGED: '1' },
  });
  try {
    let health;
    for (let attempt = 0; attempt < 30; attempt++) {
      if (child.exitCode !== null) throw new Error(`service exited before health: ${child.exitCode}`);
      try {
        const response = await fetch('http://127.0.0.1:17365/health', {
          headers: { Origin: 'http://127.0.0.1:17365', 'x-nanfeng-native': '1' },
          signal: AbortSignal.timeout(500),
        });
        if (response.ok) { health = await response.json(); break; }
      } catch { /* Wait for the exact spawned process, not an arbitrary local server. */ }
      await new Promise(resolve => setTimeout(resolve, 100));
    }
    assert.deepEqual(health, { service: 'nanfeng-local-identity', protocol: 1 });
    assert.ok(existsSync(join(root, 'service-secret')));
    assert.ok(existsSync(join(root, 'identity.sqlite')));
    child.stdin.end();
    const exitCode = await Promise.race([
      new Promise(resolve => child.once('exit', resolve)),
      new Promise((_, reject) => setTimeout(() => reject(new Error('managed service did not exit after stdin closed')), 2000)),
    ]);
    assert.equal(exitCode, 0);
  } finally {
    await new Promise(resolve => {
      if (child.exitCode !== null) resolve();
      else { child.once('exit', resolve); child.kill(); }
    });
    rmSync(root, { recursive: true, force: true });
  }
});
