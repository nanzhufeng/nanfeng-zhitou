import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {after, test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

const log = await readFile(new URL('../../../.runtime/g10-cross-currency-net-worth-native-initial.log', import.meta.url), 'utf8');
assert.match(log, /1 passed; 0 failed; 0 ignored/);
const marker = 'G10_NET_WORTH_NATIVE=';
const row = log.split(/\r?\n/).find(line => line.includes(marker));
assert.ok(row, 'successful actual Native DTO is required');
const dto = JSON.parse(row.slice(row.indexOf(marker) + marker.length));
assert.equal(dto.net_worth.asset_fingerprint, dto.summary.fingerprint);
const window = new Window({url:'http://fixture.local.invalid', settings:{enableJavaScriptEvaluation:false,
  disableJavaScriptFileLoading:true, disableCSSFileLoading:true, enableImageFileLoading:false}});
for (const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','MouseEvent','Node'])
  globalThis[name] = name === 'window' ? window : window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
const {createElement:h, act} = await import('react');
const {createRoot} = await import('react-dom/client');
const server = await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {LiabilityOverview} = await server.ssrLoadModule('/src/LiabilityOverview.tsx');
const {CurrencySummaryPanel} = await server.ssrLoadModule('/src/CurrencySummaryPanel.tsx');
after(async () => {await server.close(); await window.happyDOM.close();});

test('actual Native cross-currency debt DTO renders exact amounts and sources; mismatched asset fingerprint is withheld', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const root = createRoot(host);
  const bytes = JSON.stringify(dto);
  try {
    await act(async () => root.render(h(LiabilityOverview, {report:dto.net_worth})));
    assert.match(host.textContent, /范围净资产估算 801 EUR/);
    const field=label=>[...host.querySelectorAll('dt')].find(e=>e.textContent===label)?.nextElementSibling?.textContent;
    assert.equal(field('资产'),'900');assert.equal(field('负债'),'99');assert.equal(field('未偿本金'),'100');assert.equal(field('应计利息'),'10');
    const conversion = dto.net_worth.rows[0].converted_liability;
    for (const id of [...conversion.context_ids, ...conversion.observation_ids]) assert.ok(host.textContent.includes(id));
    assert.equal(host.querySelectorAll('button').length, 0);
    for (const mismatch of [false, true]) {
      const response = mismatch ? {...dto,net_worth:{...dto.net_worth,asset_fingerprint:'different-source'}} : dto;
      const actions = [];
      const request = async operation => {actions.push(operation.action); return operation.action === 'summary_read' ? response : {};};
      await act(async () => root.render(h(CurrencySummaryPanel, {key:String(mismatch), owner:'synthetic-native',
        accounts:dto.summary.rows.map(r => ({id:r.account,currency:r.currency})), reportCurrency:'EUR',
        readonly:true, revision:1, autoRead:true, home:true, request})));
      for (let i=0;i<10 && !actions.includes('summary_read');i++)
        await act(async () => {await new Promise(resolve => setTimeout(resolve,10));});
      assert.ok(actions.includes('summary_read'));
      assert.ok(host.querySelector('[aria-label="范围净资产与负债来源"]'));
      assert.equal(host.textContent.includes('范围净资产估算 801 EUR'), !mismatch);
      assert.equal(host.textContent.includes('本次汇总未返回同源负债读模型'), mismatch);
      assert.equal(host.querySelector('[aria-label="本地FX文件"]'), null, 'read-only panel must hide FX write input');
    }
    assert.equal(JSON.stringify(dto), bytes);
  } finally {await act(async () => root.unmount()); host.remove();}
});
