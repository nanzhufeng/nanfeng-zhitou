import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';

const window = new Window({ url: 'http://fixture.local.invalid', settings: {
  enableJavaScriptEvaluation: false, disableJavaScriptFileLoading: true,
  disableCSSFileLoading: true, enableImageFileLoading: false,
} });
for (const name of ['window', 'document', 'HTMLElement', 'Event', 'MouseEvent', 'Node'])
  globalThis[name] = name === 'window' ? window : window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const { createElement, act } = await import('react');
const { createRoot } = await import('react-dom/client');
const server = await createServer({ server: { middlewareMode: true, watch: null }, appType: 'custom' });
const { LinkedTradeSource } = await server.ssrLoadModule('/src/LinkedTradeSource.tsx');
after(async () => { await server.close(); await window.happyDOM.close(); });

test('exact imported source reads by file ID and never substitutes another row', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const calls = [];
  const source = { id: 'file-1', name: 'statement.csv', parser: 'csv-v2', raw_sha256: 'abc123',
    document: { rows: [{ line: 41, reference: 'WRONG' }, { line: 42, reference: 'RIGHT' }] } };
  const request = async operation => { calls.push(operation); return { file: source }; };
  await act(async () => root.render(createElement(LinkedTradeSource, {
    target: { fileId: 'file-1', sourceLine: 42 }, request,
  })));
  assert.deepEqual(calls, [{ action: 'file_source', file_id: 'file-1' }]);
  assert.match(host.textContent, /RIGHT/);
  assert.doesNotMatch(host.textContent, /WRONG/);
  await act(async () => root.render(createElement(LinkedTradeSource, {
    target: { fileId: 'file-1', sourceLine: 43 }, request,
  })));
  assert.match(host.textContent, /不能拿其他行代替/);
  await act(async () => root.unmount()); host.remove();
});
