import assert from 'node:assert/strict';
import { test, after } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';
const window = new Window({ settings: { enableJavaScriptEvaluation: false, disableJavaScriptFileLoading: true, disableCSSFileLoading: true } });
for (const name of ['window', 'document', 'HTMLElement', 'Event', 'MouseEvent', 'Node']) globalThis[name] = name === 'window' ? window : window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { createElement: h, act } = await import('react');
const { createRoot } = await import('react-dom/client');
const server = await createServer({ server: { middlewareMode: true, watch: null }, appType: 'custom' });
const { LocalDiagnosticsPanel } = await server.ssrLoadModule('/src/LocalDiagnosticsPanel.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });
const report = () => ({ schema: 'nanfeng-local-diagnostics-v1', appVersion: '0.1.0', gitCommit: 'a'.repeat(40), buildEpochSeconds: '1790726400', checkedAt: 1790726400,
  identityService: 'offline', bundledResources: 'present', diagnosticDirectory: 'writable', privateDatabase: 'not_checked', journalScope: 'current_process_bounded_code_only',
  entries: [{ at: 1790726400, event: 'identity_action', outcome: 'failed', raw: 'private-token' }], raw: 'private-token' });
test('local selfcheck requires review, omits extra fields, preserves offline and retries export without showing errors', async () => {
  const container = document.createElement('div'); document.body.append(container); const root = createRoot(container);
  let fail = true; const calls = [];
  const bridge = { available: () => true, invoke: async command => {
    calls.push(command);
    if (command === 'local_diagnostic_check') return { report: report(), directory: 'D:/isolated/diagnostics-v1' };
    if (fail) throw Error('bearer private-token C:/private-db');
    return { fileName: 'nanfeng-diagnostics-12345678-1234-1234-1234-123456789012.json', directory: 'D:/isolated/diagnostics-v1', bytes: 400 };
  } };
  const button = text => [...container.querySelectorAll('button')].find(b => b.textContent === text);
  try {
    await act(async () => root.render(h(LocalDiagnosticsPanel, { bridge })));
    assert.equal(container.querySelector('textarea'), null);
    await act(async () => button('运行本地自检').click());
    assert.match(container.textContent, /身份服务：不可达/);
    assert.match(container.textContent, /私人数据库：未检查/);
    assert.ok(!container.querySelector('textarea').value.includes('private-token'));
    assert.equal(button('导出本地诊断文件').disabled, true);
    await act(async () => container.querySelector('input').click());
    await act(async () => button('导出本地诊断文件').click());
    assert.match(container.textContent, /导出未确认成功/);
    assert.ok(!container.textContent.includes('private-token'));
    assert.equal(container.querySelector('[aria-label="诊断导出回执"]'), null);
    fail = false;
    await act(async () => button('导出本地诊断文件').click());
    assert.match(container.querySelector('[aria-label="诊断导出回执"]').textContent, /400 字节/);
    assert.equal(button('导出本地诊断文件').disabled, true);
    assert.deepEqual(calls, ['local_diagnostic_check', 'local_diagnostic_export', 'local_diagnostic_export']);
  } finally { await act(async () => root.unmount()); container.remove(); }
});
test('invalid journal code refuses preview and unavailable native environment remains retryable', async () => {
  const container = document.createElement('div'); const root = createRoot(container); let available = true;
  const bridge = { available: () => available, invoke: async () => { const r = report(); r.entries[0].event = 'private-token'; return { report: r, directory: 'D:/isolated' }; } };
  try {
    await act(async () => root.render(h(LocalDiagnosticsPanel, { bridge })));
    await act(async () => container.querySelector('button').click());
    assert.equal(container.querySelector('textarea'), null);
    assert.match(container.textContent, /自检未完成/); assert.ok(!container.textContent.includes('private-token'));
    available = false;
    await act(async () => container.querySelector('button').click());
    assert.equal(container.querySelector('button').disabled, false);
  } finally { await act(async () => root.unmount()); }
});

test('Android diagnostic preview labels the original native transport and keeps offline truthful', async()=>{
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  try{
    await act(async()=>root.render(h(LocalDiagnosticsPanel,{bridge:{available:()=>true,invoke:async()=>({report:{...report(),platform:'android'},directory:'/isolated/android/diagnostics-v1'})}})));
    await act(async()=>host.querySelector('button').click());
    assert.match(host.textContent,/身份原生通道：齐备/);
    assert.match(host.textContent,/身份服务：不可达/);
    assert.equal(JSON.parse(host.querySelector('textarea').value).platform,'android');
    assert.ok(!host.textContent.includes('private-token'));
    assert.equal([...host.querySelectorAll('button')].find(b=>b.textContent==='导出本地诊断文件').disabled,true);
  }finally{await act(async()=>root.unmount());host.remove();}
});
