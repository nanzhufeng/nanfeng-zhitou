import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const log=await readFile(new URL('../../../.runtime/g10-frozen-net-worth-native-final.log',import.meta.url),'utf8');
assert.match(log,/1 passed; 0 failed; 0 ignored/);
const marker='G10_FROZEN_NET_WORTH_NATIVE=';
const line=log.split(/\r?\n/).find(line=>line.includes(marker));
assert.ok(line,'actual successful Native DTO required');
const dto=JSON.parse(line.slice(line.indexOf(marker)+marker.length));
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,
  disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','MouseEvent','Node'])
  globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {CurrencySummaryPanel}=await server.ssrLoadModule('/src/CurrencySummaryPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});
test('actual Native preview identity is submitted and saved historical net worth is displayed without recomputation',async()=>{
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  const operations=[];const original=JSON.stringify(dto);
  const legacy={...dto.frozen,id:'legacy-asset-only'};delete legacy.net_worth;
  const request=async operation=>{
    operations.push(operation);
    if(operation.action==='summary_read')return dto.preview;
    if(operation.action==='summary_freeze'){
      assert.equal(operation.expected_net_worth,dto.preview.summary_net_worth_preview.fingerprint);
      assert.equal(operation.expected,dto.preview.summary.fingerprint);
      assert.equal(operation.confirmed,true);
      return {summary_frozen:dto.frozen};
    }
    if(operation.action==='summary_history')return {summary_history:[...dto.history,legacy]};
    return {};
  };
  const button=text=>{const found=[...host.querySelectorAll('button')].find(b=>b.textContent===text);assert.ok(found,text);return found;};
  try{
    await act(async()=>root.render(h(CurrencySummaryPanel,{owner:'synthetic-native',readonly:false,
      revision:1,reportCurrency:'EUR',accounts:dto.preview.summary.rows.map(r=>({id:r.account,currency:r.currency})),request})));
    await act(async()=>button('读取跨币汇总').click());
    assert.equal(button('确认冻结汇总').disabled,true);
    const checkbox=[...host.querySelectorAll('input[type="checkbox"]')].find(input=>input.parentElement.textContent.includes('确认冻结上述'));
    assert.ok(checkbox);await act(async()=>checkbox.click());
    await act(async()=>button('确认冻结汇总').click());
    assert.ok(operations.some(o=>o.action==='summary_freeze'));
    await act(async()=>button('读取冻结汇总历史').click());
    const history=host.querySelector('[aria-label="冻结净资产历史"]');assert.ok(history);
    assert.match(history.textContent,/范围净资产估算 801 EUR/);
    const fields=[...history.querySelectorAll('dt')];assert.equal(fields.find(e=>e.textContent==='资产')?.nextElementSibling?.textContent,'900');assert.equal(fields.find(e=>e.textContent==='负债')?.nextElementSibling?.textContent,'99');
    assert.match(history.textContent,/此历史冻结仅含资产，没有冻结净资产/);
    assert.ok(history.textContent.includes(dto.frozen.net_worth.report.rows[0].converted_liability.context_ids[0]));
    assert.equal(JSON.stringify(dto),original);
  }finally{await act(async()=>root.unmount());host.remove();}
});
