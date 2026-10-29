import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {after, test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

// Consume the actual disposable Native output; this test supplies no rate or financial result.
const log = await readFile(new URL('../../../.runtime/g10-single-sign-native-final.log', import.meta.url), 'utf8');
const marker = 'G10_NATIVE_FROZEN=';
const row = log.split(/\r?\n/).find(line => line.includes(marker));
assert.ok(row, 'Native frozen DTO must be emitted by the successful targeted Native run');
assert.match(log, /1 passed; 0 failed; 0 ignored/);
const frozen = JSON.parse(row.slice(row.indexOf(marker) + marker.length));
assert.equal(frozen.report.result.xirr.algorithm, 'xirr-act365-bounded-single-sign-v3');
assert.equal(frozen.report.result.xirr.status.status, 'unique');
assert.equal(frozen.report.result.approximate, null);

const window = new Window({url:'http://fixture.local.invalid', settings:{enableJavaScriptEvaluation:false,
  disableJavaScriptFileLoading:true, disableCSSFileLoading:true, enableImageFileLoading:false}});
for (const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','MouseEvent','Node'])
  globalThis[name] = name === 'window' ? window : window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const {createElement:h, act} = await import('react');
const {createRoot} = await import('react-dom/client');
const server = await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {ReturnResult, FrozenReturnHome} = await server.ssrLoadModule('/src/PortfolioReturnsPanel.tsx');
after(async () => {await server.close(); await window.happyDOM.close();});

test('actual Native v3 DTO renders exact certified bounds and historical scope without a single estimated rate', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const {lower, upper} = frozen.report.result.xirr.status.root;
  const bytes = JSON.stringify(frozen);
  try {
    await act(async () => root.render(h(ReturnResult, {report:frozen.report})));
    assert.ok(host.querySelector('[aria-label="预览范围收益"]'));
    assert.ok(host.textContent.includes(`认证年化区间 [${lower}, ${upper}]`));
    assert.ok(host.textContent.includes('区间金额盈亏：10 CNY'));
    assert.doesNotMatch(host.textContent, /近似年化比率|另列受控近似 XIRR/);
    assert.equal(host.querySelectorAll('button').length, 0);
    await act(async () => root.render(h(ReturnResult, {report:frozen.report, frozen:true})));
    assert.ok(host.querySelector('[aria-label="冻结范围收益"]'));
    assert.ok(host.textContent.includes(`认证年化区间 [${lower}, ${upper}]`));
    await act(async () => root.render(h(FrozenReturnHome, {frozen})));
    assert.match(host.textContent, /历史冻结收益 · 不是当前收益/);
    assert.ok(host.textContent.includes(frozen.report.draft.query.summary.fund_scope.id));
    assert.ok(host.textContent.includes(`认证年化区间 [${lower}, ${upper}]`));
    assert.equal(JSON.stringify(frozen), bytes);
  } finally {await act(async () => root.unmount()); host.remove();}
});
