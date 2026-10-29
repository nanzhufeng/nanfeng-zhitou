import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const key of ['window','document','HTMLElement','HTMLInputElement','Event','Node'])globalThis[key]=key==='window'?window:window[key];globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act,useState}=await import('react');const {createRoot}=await import('react-dom/client');const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});const {StagedPurchaseEditor,StagedPurchaseView}=await server.ssrLoadModule('/src/StagedPurchase.tsx');after(async()=>{await server.close();await window.happyDOM.close()});
const visible=e=>!e.closest('[hidden]')&&(!e.closest('details')||e.closest('details').open||e.closest('summary'));
async function click(host,text){const b=[...host.querySelectorAll('button')].find(e=>visible(e)&&e.textContent===text);assert.ok(b,text);assert.equal(b.disabled,false);await act(async()=>b.click())}
async function change(host,label,value){const e=host.querySelector('[aria-label="'+label+'"]');assert.ok(e,label);assert.equal(visible(e),true);await act(async()=>{Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new Event('input',{bubbles:true}))})}
test('tranche edit, collapse, append and remove preserve exact declared values and enforce the original row bounds',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);let current,calls=0;function Harness(){const [rule,setRule]=useState(null);return h(StagedPurchaseEditor,{rule,currency:'USD',onChange:next=>{calls++;current=next;setRule(next)}})}
 try{await act(async()=>root.render(h(Harness)));const details=host.querySelector('details');await act(async()=>details.querySelector('summary').click());await act(async()=>host.querySelector('[aria-label="启用分批计划"]').click());assert.equal(current.tranches.length,2);assert.equal([...host.querySelectorAll('button')].filter(e=>e.textContent.startsWith('移除')).every(e=>e.disabled),true);
 await change(host,'分批 1 预算比例','0.400000000000000001');await change(host,'分批 1 价格上限','12.34567890123456789');await change(host,'分批 1 执行前验证条件','核对原估值与价格来源');await change(host,'分批 2 预算比例','0.599999999999999999');const saved=structuredClone(current),count=calls;await act(async()=>details.querySelector('summary').click());await act(async()=>details.querySelector('summary').click());assert.deepEqual(current,saved);assert.equal(calls,count);
 await click(host,'增加一批');await change(host,'分批 3 执行前验证条件','第三批原条件');await click(host,'移除第 2 批');assert.deepEqual(current.tranches[0],saved.tranches[0]);assert.equal(current.tranches[1].condition,'第三批原条件');assert.equal(current.version,'price-budget-tranches-v1');for(let i=0;i<8;i++)await click(host,'增加一批');assert.equal(current.tranches.length,10);assert.equal([...host.querySelectorAll('button')].find(e=>e.textContent==='增加一批').disabled,true);
 }finally{await act(async()=>root.unmount());host.remove()}
});
test('budget reading copies supplied calculation strings and keeps missing results unknown',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host),rule={version:'price-budget-tranches-v1',tranches:[{allocation:'0.4',max_price:'10.00',condition:'核对第一批'},{allocation:'0.6',max_price:'9.00',condition:'核对第二批'}]};
 try{await act(async()=>root.render(h(StagedPurchaseView,{rule,currency:'USD',rows:[{...rule.tranches[0],amount:'40.000000000000000001'}]})));const rows=host.querySelectorAll('tbody tr');assert.equal(rows.length,2);assert.ok(rows[0].textContent.includes('40.000000000000000001'));assert.ok(rows[1].textContent.includes('未提供计算结果'));assert.deepEqual(rule.tranches.map(r=>r.allocation),['0.4','0.6']);}finally{await act(async()=>root.unmount());host.remove()}
});
