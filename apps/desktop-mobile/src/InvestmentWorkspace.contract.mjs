import assert from 'node:assert/strict';
import { after, test } from 'node:test';
import { createServer } from 'vite';
import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { readFileSync } from 'node:fs';

const server = await createServer({ server: { middlewareMode: true, watch: null }, appType: 'custom' });
let InvestmentWorkspace;
let AboutPanel;
try {
  ({ InvestmentWorkspace } = await server.ssrLoadModule('/src/InvestmentWorkspace.tsx'));
  ({ AboutPanel } = await server.ssrLoadModule('/src/AboutPanel.tsx'));
} catch (error) {
  await server.close();
  throw error;
}
after(() => server.close());

const base = {
  profile: { username: '隔离验收', email: 'fixture@local.invalid', device_id: 'test-device' },
  busy: false, devices: [], sample: '', sampleEnabled: true,
  onCheck() {}, onDevices() {}, onLogout() {}, onRevoke() {}, onSampleChange() {}, onSaveSample() {},
};
const render = props => renderToStaticMarkup(createElement(InvestmentWorkspace, { ...base, ...props }));

test('native close confirmation can actually destroy the window after an explicit discard', () => {
  const capability = JSON.parse(readFileSync(new URL('../src-tauri/capabilities/default.json', import.meta.url), 'utf8'));
  assert.ok(capability.permissions.includes('core:window:allow-destroy'));
});

test('About marks an unembedded source commit as unavailable', () => {
  const html = renderToStaticMarkup(createElement(AboutPanel, { buildInfo: { appVersion: '0.1.0', gitCommit: 'unavailable' }, onBack() {} }));
  assert.match(html, /构建基准 Commit<\/dt><dd>未嵌入/);
  assert.match(html, /构建时间<\/dt><dd>未嵌入/);
  assert.doesNotMatch(html, /构建基准 Commit<\/dt><dd>0\.1\.0/);
  assert.doesNotMatch(html, /<dt>构建号<\/dt>/);
});

test('About displays the embedded build date rather than a fixed development year', () => {
  const buildEpochSeconds = String(Date.UTC(2026, 8, 28) / 1000);
  const html = renderToStaticMarkup(createElement(AboutPanel, { buildInfo: { appVersion: '0.1.0', gitCommit: 'a'.repeat(40), buildEpochSeconds }, onBack() {} }));
  assert.match(html, /datetime="2026-09-28T00:00:00.000Z"/i);
  assert.match(html, /构建基准 Commit<\/dt><dd><code title="a{40}">a{40}<\/code>/);
});

test('About shows the real base commit and separately warns of uncommitted build inputs', () => {
  const html = renderToStaticMarkup(createElement(AboutPanel, { buildInfo: { appVersion: '0.1.0', gitCommit: 'b'.repeat(40), sourceState: 'dirty' }, onBack() {} }));
  assert.match(html, /构建基准 Commit<\/dt><dd><code title="b{40}">b{40}<\/code>/);
  assert.match(html, /含未提交改动/);
  assert.match(html, /不能仅凭该提交重建本构建/);
});

test('authenticated workspace exposes the actual successful operation receipt', () => {
  const html = render({ feedback: { message: '加密样本已保存，重开后可读取。' } });
  assert.ok(/role="status"[^>]*>加密样本已保存，重开后可读取。/.test(html), 'successful receipt must be visible in the signed-in workspace');
});

test('authenticated workspace exposes errors without presenting an old success receipt', () => {
  const html = render({ feedback: { message: '上一次保存成功', error: '设备已撤销，请重新验证。' } });
  assert.ok(/role="alert"[^>]*>设备已撤销，请重新验证。/.test(html), 'failure must be visible in the signed-in workspace');
  assert.doesNotMatch(html, /上一次保存成功/);
});

test('pending operations announce progress, not a previous completion', () => {
  const html = render({ busy: true, feedback: { message: '上一次保存成功' } });
  assert.ok(/role="status"[^>]*>正在处理请求…/.test(html), 'pending state must be announced');
  assert.doesNotMatch(html, /上一次保存成功/);
});

test('receipts remain text and no success is invented when a receipt is absent', () => {
  const html = render({ feedback: { error: '<script>alert(1)</script>' } });
  assert.ok(/&lt;script&gt;alert\(1\)&lt;\/script&gt;/.test(html), 'receipt markup must be escaped');
  assert.doesNotMatch(html, /<script/);
  assert.doesNotMatch(render({}), /role="(?:alert|status)"/);
});

test('normal signed-in entry renders the identity ledger, never the demonstration balances', () => {
  const html = render({ ledger: page => createElement('section', { 'aria-label': '身份财务工作区' }, `真实入口 ${page}`) });
  assert.ok(html.includes('真实入口 overview'), 'the actual ledger must be mounted on first entry');
  for (const sample of ['1,268,350', '980,120', '288,230', '设计预览 · 示例数据', '2026年9月15日']) {
    assert.ok(!html.includes(sample), `production entry must not expose sample ${sample}`);
  }
});

test('missing financial access fails closed rather than falling back to demonstration data', () => {
  const html = render({});
  assert.ok(html.includes('财务访问尚未就绪'), 'missing access must have an explicit recovery state');
  assert.ok(!html.includes('1,268,350'), 'missing access must not show sample balances');
});

test('approved modules and the asset workspace are reachable without a portfolio entry', () => {
  const html = render({});
  for (const label of ['首页', '投资终端', '基金', '资产', '市场观察台', '公司研究', '估值', '机会观察', '投资日志与会议', '提醒中心', '设置']) {
    assert.ok(html.includes(`aria-label="${label}"`), `missing module navigation: ${label}`);
  }
});
