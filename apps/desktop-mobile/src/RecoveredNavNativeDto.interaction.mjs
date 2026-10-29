import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const path=process.env.NF_RECOVERED_NAV_NATIVE_DTO;
assert.ok(path,'A genuine authenticated Native recovered-list Finance reply is required');
const native=JSON.parse(readFileSync(path,'utf8'));
assert.ok(native.finance?.broker_nav_recovered?.rows.length);
const window=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {RecoveryPanel}=await server.ssrLoadModule('/src/RecoveryPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});
async function mounted(request,run){
 const container=document.createElement('div');document.body.append(container);const root=createRoot(container);
 const props={owner:native.owner,candidate:native.candidate,blocked:false,request};
 const render=async extra=>act(async()=>root.render(h(RecoveryPanel,{...props,...extra})));
 try{await render({});await run(container,render);}finally{await act(async()=>root.unmount());container.remove();}
}
const click=async container=>act(async()=>{[...container.querySelector('[aria-label="恢复库已归档NAV回执"]').querySelectorAll('button')].find(b=>b.textContent==='列出恢复库NAV回执').click();await new Promise(r=>setTimeout(r,0));});
test('normal RecoveryPanel consumes exact authenticated Native archive page',async()=>mounted(async op=>{assert.deepEqual(op,{action:'broker_nav_recovered_list',after:null});return native.finance;},async c=>{
 await click(c);const rows=c.querySelectorAll('[aria-label^="恢复NAV回执 "]');assert.equal(rows.length,native.finance.broker_nav_recovered.rows.length);
 for(const v of native.finance.broker_nav_recovered.rows){const row=c.querySelector(`[aria-label="恢复NAV回执 ${v.receipt.id}"]`);assert.equal(row.open,false);const pre=row.querySelector('pre');assert.equal(pre.textContent,JSON.stringify(v.receipt,null,2));assert.equal(pre.style.whiteSpace,'pre-wrap');assert.equal(pre.style.overflowWrap,'anywhere');assert.match(row.querySelector('summary').textContent,/年.*月.*日/);assert.match(row.textContent,/原结论保持/);assert.equal(row.textContent.includes('Stock'),false);for(const p of row.querySelectorAll(':scope > p'))if(p.textContent.startsWith('原归档缺口：'))assert.doesNotMatch(p.textContent,/原归档缺口：[a-z_]+$/);}
}));
for(const transition of [{blocked:true},{owner:'3'.repeat(32)},{candidate:'different-recovery'}])test('late Native reply discarded on '+JSON.stringify(transition),async()=>{
 let resolve;await mounted(()=>new Promise(r=>{resolve=r;}),async(c,render)=>{await click(c);await render(transition);await act(async()=>resolve(native.finance));assert.equal(c.querySelector('[aria-label^="恢复NAV回执 "]'),null);});
});
for(const failure of ['owner','protocol','capacity','cursor'])test('reject corrupted actual Native page '+failure,async()=>{
 const bad=structuredClone(native.finance),p=bad.broker_nav_recovered;
 if(failure==='owner')p.rows[0].receipt.owner='3'.repeat(32);
 if(failure==='protocol')p.rows[0].receipt.coverage={protocol:'future-unsupported'};
 if(failure==='capacity')p.rows=Array.from({length:101},()=>p.rows[0]);
 if(failure==='cursor')p.next='illegal';
 await mounted(async()=>bad,async c=>{await click(c);assert.equal(c.querySelector('[aria-label^="恢复NAV回执 "]'),null);assert.match(c.textContent,/未核实/);});
});
