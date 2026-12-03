import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';

const window = new Window({ settings: { enableJavaScriptEvaluation: false, disableJavaScriptFileLoading: true, disableCSSFileLoading: true } });
for (const name of ['window', 'document', 'HTMLElement', 'Event', 'MouseEvent', 'Node']) globalThis[name] = name === 'window' ? window : window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { createElement: h, act } = await import('react');
const { createRoot } = await import('react-dom/client');
const server = await createServer({ server: { middlewareMode: true, watch: null }, appType: 'custom' });
const { AboutPanel } = await server.ssrLoadModule('/src/AboutPanel.tsx');
const { diagnosticPreview } = await server.ssrLoadModule('/src/diagnosticPreview.ts');
after(async () => { await server.close(); await window.happyDOM.close(); });

test('diagnostics exposes only validated build fields and honest unchecked capability boundaries', () => {
  const secret = 'synthetic-private-value';
  const preview = diagnosticPreview({ appVersion: secret, gitCommit: secret, buildEpochSeconds: secret,
    email: secret, token: secret, path: secret, logs: secret, accounts: [secret] });
  assert.ok(!preview.includes(secret));
  assert.match(preview, /应用版本：不可用/);
  assert.match(preview, /Git Commit：未嵌入/);
  assert.match(preview, /未执行账户或服务健康检查/);
  assert.match(preview, /真实 provider 调用未验收/);
  assert.match(diagnosticPreview(null), /构建日期（UTC）：未嵌入/);
});

test('about diagnostics opens locally with selectable readonly text and preserves return navigation', async () => {
  const container = document.createElement('div'); document.body.append(container);
  const root = createRoot(container); let backs = 0;
  const info = { platform: 'android', appVersion: '0.1.0', gitCommit: 'a'.repeat(40), buildEpochSeconds: '1790726400' };
  try {
    await act(async () => root.render(h(AboutPanel, { buildInfo: info, onBack: () => backs++ })));
    const rows=new Map([...container.querySelectorAll('.workspace-record-fields > div')].map(row=>[row.querySelector('dt')?.textContent,row.querySelector('dd')?.textContent]));
    assert.equal(rows.get('平台'),'Android');assert.equal(rows.get('版本'),'0.1.0');
    const details = container.querySelector('[aria-label="本地诊断预览"]');
    assert.ok(details); assert.equal(details.open, false);
    details.open = true;
    const text = details.querySelector('textarea');
    assert.equal(text.readOnly, true);
    assert.equal(text.value, diagnosticPreview(info));
    text.select(); assert.equal(text.selectionEnd, text.value.length);
    assert.match(text.value, /应用版本：0.1.0/);
    assert.match(text.value, /构建日期（UTC）：2026-09-30/);
    await act(async () => container.querySelector('button').click());
    assert.equal(backs, 1);
    await act(async () => root.render(h(AboutPanel, { buildInfo: null, onBack: () => backs++ })));
    assert.match(container.querySelector('textarea').value, /应用版本：不可用/);
    assert.ok(!container.querySelector('textarea').value.includes('a'.repeat(40)));
  } finally { await act(async () => root.unmount()); container.remove(); }
});
