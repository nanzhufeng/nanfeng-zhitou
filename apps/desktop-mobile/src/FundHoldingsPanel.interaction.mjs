import assert from 'node:assert/strict';
import {readFile} from 'node:fs/promises';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {FundHoldingsPanel}=await server.ssrLoadModule('/src/FundHoldingsPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
assert.ok(process.env.NANFENG_FUND_HOLDINGS_STORAGE_SNAPSHOT,'Explicit public storage snapshot required');
const storage=JSON.parse(await readFile(process.env.NANFENG_FUND_HOLDINGS_STORAGE_SNAPSHOT,'utf8'));
assert.equal(storage.confirmed.holdings.length,1);assert.equal(storage.confirmed.holdings[0].projection.projection.confirmed_shares,'9');
assert.equal(storage.confirmed.holdings[0].fund_code,'SYNFUND');assert.equal(storage.confirmed.holdings[0].fund_name,null);
async function fixture(request){const c=document.createElement('div');document.body.append(c);const root=createRoot(c);const render=(active=true,revision=0)=>act(async()=>root.render(h(FundHoldingsPanel,{request,active,revision})));await render();const toggle=open=>act(async()=>{const d=c.querySelector('[aria-label="基金确认持仓清单"]');d.open=open;d.dispatchEvent(new Event('toggle'))});return {c,render,toggle,close:async()=>{await act(async()=>root.unmount());c.remove()}}}
test('public storage confirmed holding shows one row, exact decimal strings and historical NAV with two order sources',async()=>{
 const calls=[];const f=await fixture(async o=>{calls.push(o);return {fund_orders_view:storage.confirmed}});
 try{assert.equal(calls.length,0,'collapsed holdings must not read');await f.toggle(true);assert.deepEqual(calls,[{action:'fund_orders_view'}]);const rows=f.c.querySelectorAll('tbody tr');assert.equal(rows.length,1);const cells=rows[0].querySelectorAll('td');assert.equal(cells[1].textContent,'9');assert.match(cells[2].textContent,/18 CNY/);assert.match(cells[4].textContent,/2 CNY/);for(const id of storage.confirmed.holdings[0].orders)assert.ok(cells[0].textContent.includes(id));assert.ok(f.c.textContent.includes('不代表最新官方净值或实时估算'));assert.equal(f.c.querySelectorAll('button').length,0)}finally{await f.close()}
});
test('pending projection remains Unknown and independent accounts never collapse in the client',async()=>{
 const second=structuredClone(storage.pending.holdings[0]);second.account='independent-B';
 const f=await fixture(async()=>({fund_orders_view:{...storage.pending,holdings:[storage.pending.holdings[0],second]}}));
 try{await f.toggle(true);assert.equal(f.c.querySelectorAll('tbody tr').length,2);for(const row of f.c.querySelectorAll('tbody tr')){assert.equal(row.querySelectorAll('td')[1].textContent,'未知');assert.match(row.querySelectorAll('td')[5].textContent,/1 笔/)}assert.ok(f.c.textContent.includes('尚无独立确认订单'));assert.ok(f.c.textContent.includes('不代表在途现金已结算'))}finally{await f.close()}
});
test('leaving the page removes old values and rejects late read responses; failure stays Unknown and reopen rereads',async()=>{
 let resolveLate,calls=0;const f=await fixture(()=>{calls++;if(calls===1)return new Promise(resolve=>{resolveLate=resolve});if(calls===2)throw Error('synthetic read failure');return Promise.resolve({fund_orders_view:storage.confirmed})});
 try{await f.toggle(true);assert.equal(calls,1);await f.render(false);await act(async()=>resolveLate({fund_orders_view:storage.confirmed}));assert.equal(f.c.querySelector('table'),null);await f.render(true);assert.match(f.c.querySelector('[role="alert"]').textContent,/synthetic read failure/);assert.equal(f.c.querySelector('table'),null);await f.toggle(false);await f.toggle(true);assert.equal(calls,3);assert.equal(f.c.querySelectorAll('tbody tr').length,1);await f.render(true,1);assert.equal(calls,4)}finally{await f.close()}
});
test('missing holdings capability is unavailable rather than a zero balance',async()=>{
 const f=await fixture(async()=>({fund_orders_view:{at_ms:209,rows:[],facts:[]}}));
 try{await f.toggle(true);assert.match(f.c.querySelector('[role="alert"]').textContent,/未取得完整基金持仓读取结果/);assert.equal(f.c.querySelector('table'),null)}finally{await f.close()}
});
test('authenticated Native readonly response binds the same honest pending holding DOM',async()=>{
 assert.ok(process.env.NANFENG_FUND_HOLDINGS_NATIVE_SNAPSHOT,'Explicit current Native snapshot required');
 const native=JSON.parse(await readFile(process.env.NANFENG_FUND_HOLDINGS_NATIVE_SNAPSHOT,'utf8'));
 assert.equal(native.readonly,true);assert.equal(native.fund_orders_view.holdings.length,1);assert.equal(native.fund_orders_view.holdings[0].pending_orders,1);
 const f=await fixture(async()=>native);
 try{await f.toggle(true);assert.equal(f.c.querySelectorAll('tbody tr').length,1);assert.match(f.c.textContent,/南方基金/);assert.match(f.c.textContent,/历史逻辑槽：账户归属待核实/);assert.match(f.c.textContent,/基金名称未提供/);assert.equal(f.c.querySelectorAll('tbody td')[1].textContent,'未知');assert.match(f.c.textContent,/不增加确认份额/)}finally{await f.close()}
});
