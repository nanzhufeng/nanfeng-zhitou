import { test } from 'node:test';
import assert from 'node:assert/strict';
import { spawn, spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, isAbsolute, join, resolve } from 'node:path';
import { createServer } from 'node:net';

const healthUrl = 'http://127.0.0.1:17365/health';
async function health() {
  try {
    const response = await fetch(healthUrl, {
      headers: { Origin: healthUrl.replace('/health', ''), 'x-nanfeng-native': '1' },
      signal: AbortSignal.timeout(500),
    });
    return response.ok ? response.json() : null;
  } catch { return null; }
}

async function freeLocalPort() {
  const server = createServer();
  await new Promise((resolve, reject) => server.once('error', reject).listen(0, '127.0.0.1', resolve));
  const port = server.address().port;
  await new Promise(resolve => server.close(resolve));
  return port;
}

test('normal Windows EXE starts and stops its bundled identity service in isolated AppData', async t => {
  if (process.platform !== 'win32') return t.skip('Windows native contract');
  const requested = process.env.NANFENG_NATIVE_EXE;
  if (!requested) return t.skip('set NANFENG_NATIVE_EXE to the built application');
  const exe = resolve(requested);
  assert.ok(isAbsolute(exe) && existsSync(exe));
  assert.ok(existsSync(join(dirname(exe), 'identity-service', 'node.exe')));
  assert.equal(await health(), null, 'do not reuse a service already listening on the fixed port');
  const root = mkdtempSync(join(tmpdir(), 'nanfeng-native-identity-'));
  const roaming = join(root, 'Roaming');
  const local = join(root, 'Local');
  const debugPort = await freeLocalPort();
  mkdirSync(roaming); mkdirSync(local);
  const child = spawn(exe, [], {
    cwd: dirname(exe), stdio: 'ignore',
    env: { ...process.env, APPDATA: roaming, LOCALAPPDATA: local,
      NANFENG_FOUNDATION_PROBE_ROOT: root, WEBVIEW2_USER_DATA_FOLDER: join(root, 'WebView2'),
      WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${debugPort}` },
  });
  let success = false;
  try {
    let response;
    for (let attempt = 0; attempt < 50; attempt++) {
      if (child.exitCode !== null) throw new Error(`native app exited before service: ${child.exitCode}`);
      response = await health();
      if (response) break;
      await new Promise(resolve => setTimeout(resolve, 100));
    }
    if (!response) {
      const processView = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command',
        `Get-Process -Id ${child.pid} -ErrorAction SilentlyContinue | Select-Object Id,Path,MainWindowTitle,MainWindowHandle,Responding | ConvertTo-Json -Compress`],
        { windowsHide: true, encoding: 'utf8', timeout: 3000 });
      console.error(`Native process before failed health: ${processView.stdout?.trim() || processView.stderr?.trim()}`);
      const children = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command',
        `Get-CimInstance Win32_Process -Filter "ParentProcessId = ${child.pid}" | Select-Object ProcessId,Name | ConvertTo-Json -Compress`],
        { windowsHide: true, encoding: 'utf8', timeout: 3000 });
      console.error(`Native child processes: ${children.stdout?.trim() || 'none'}`);
    }
    assert.deepEqual(response, { service: 'nanfeng-local-identity', protocol: 1 });
    const windowCheck = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command',
      `$app=Get-Process -Id ${child.pid} -ErrorAction Stop; $node=Get-CimInstance Win32_Process -Filter "ParentProcessId = ${child.pid} AND Name = 'node.exe'"; [pscustomobject]@{AppWindow=$app.MainWindowHandle;AppResponding=$app.Responding;NodeCount=@($node).Count;NodeWindow=@($node | ForEach-Object {(Get-Process -Id $_.ProcessId).MainWindowHandle})} | ConvertTo-Json -Compress`],
      { windowsHide: true, encoding: 'utf8', timeout: 5000 });
    assert.equal(windowCheck.status, 0, windowCheck.stderr);
    const windows = JSON.parse(windowCheck.stdout);
    assert.ok(windows.AppWindow > 0 && windows.AppResponding, 'the normal application window must respond');
    assert.equal(windows.NodeCount, 1, 'the window must own exactly one bundled service process');
    assert.deepEqual(windows.NodeWindow, [0], 'the bundled Node process must not show a black console window');
    let nativePage;
    for (let attempt = 0; attempt < 50 && !nativePage; attempt++) {
      try {
        const response = await fetch(`http://127.0.0.1:${debugPort}/json/list`, { signal: AbortSignal.timeout(300) });
        nativePage = (await response.json()).find(item => item.type === 'page' && item.url);
      } catch { /* WebView2 is still starting. */ }
      if (!nativePage) await new Promise(resolve => setTimeout(resolve, 100));
    }
    assert.ok(nativePage, 'the native WebView2 must expose its application page');
    assert.equal(new URL(nativePage.url).hostname, 'tauri.localhost',
      'release EXE must use embedded Tauri assets, not the development server');
    assert.match(nativePage.title, /南枫智投/, 'the embedded app must render its product page');
    const hasSecret = existsSync(join(root, 'identity-service-v1', 'service-secret'));
    assert.ok(hasSecret, 'service data must be created under this isolated probe root');
    const closed = spawnSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command',
      `$p=Get-Process -Id ${child.pid} -ErrorAction Stop; if(-not $p.CloseMainWindow()){exit 2}`],
      { windowsHide: true, encoding: 'utf8', timeout: 5000 });
    assert.equal(closed.status, 0, closed.stderr);
    if (child.exitCode === null && child.signalCode === null) await Promise.race([
      new Promise(resolve => child.once('exit', resolve)),
      new Promise((_, reject) => setTimeout(() => reject(new Error('native window did not close')), 7000)),
    ]);
    for (let attempt = 0; attempt < 30 && await health(); attempt++)
      await new Promise(resolve => setTimeout(resolve, 100));
    assert.equal(await health(), null, 'managed identity service should exit with its window');
    success = true;
  } finally {
    if (child.exitCode === null && child.signalCode === null) child.kill();
    if (success) {
      try { rmSync(root, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 }); }
      catch (error) { console.warn(`Synthetic native root retained because Windows denied cleanup: ${root}; ${error.code}`); }
    } else console.error(`Isolated native root retained for diagnosis: ${root}`);
  }
});
