import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {Ledger}=await server.ssrLoadModule('/src/Ledger.tsx');
const {revealFocusedWorkspaceInput}=await server.ssrLoadModule('/src/InvestmentWorkspace.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});

test('short editing state restores without changing the draft selection or navigation entries',()=>{
 const host=document.createElement('main'),header=document.createElement('header'),scroll=document.createElement('div'),footer=document.createElement('nav'),input=document.createElement('textarea');
 host.className='investment-workspace workspace-product';header.className='investment-topbar';footer.className='mobile-bottom-nav';scroll.className='workspace-page';scroll.style.overflowY='auto';host.append(header,scroll,footer);scroll.append(input);document.body.append(host);
 for(const text of ['首页','市场','自选','研究','资产']){const button=document.createElement('button');button.textContent=text;footer.append(button);}
 const previousHeight=window.innerHeight,previousWidth=window.innerWidth;Object.defineProperty(window,'innerHeight',{configurable:true,value:150});Object.defineProperty(window,'innerWidth',{configurable:true,value:797});
 const rect=(top,height)=>({top,bottom:top+height,left:0,right:300,x:0,y:top,width:300,height,toJSON(){return {}}});
 header.getBoundingClientRect=()=>rect(0,74);footer.getBoundingClientRect=()=>rect(83,67);scroll.getBoundingClientRect=()=>rect(74,76);
 Object.defineProperty(scroll,'clientHeight',{value:76});Object.defineProperty(scroll,'scrollHeight',{value:1400});scroll.scrollTop=50;input.getBoundingClientRect=()=>rect(90-(scroll.scrollTop-50),149);
 input.value='Keep the entire unpublished text and exact selection.';input.focus();input.setSelectionRange(7,13);
 try{
  revealFocusedWorkspaceInput(host);
  assert.ok(host.classList.contains('is-short-editor'));
  assert.deepEqual([...footer.children].map(e=>e.textContent),['首页','市场','自选','研究','资产']);
  assert.equal(input.value,'Keep the entire unpublished text and exact selection.');assert.equal(input.selectionStart,7);assert.equal(input.selectionEnd,13);
  Object.defineProperty(window,'innerHeight',{configurable:true,value:797});revealFocusedWorkspaceInput(host);assert.equal(host.classList.contains('is-short-editor'),false);
 }finally{Object.defineProperty(window,'innerHeight',{configurable:true,value:previousHeight});Object.defineProperty(window,'innerWidth',{configurable:true,value:previousWidth});host.remove();}
});

test('focused editor scrolls above fixed navigation without changing draft or selection',()=>{
 const host=document.createElement('main'),header=document.createElement('header'),scroll=document.createElement('div'),footer=document.createElement('nav'),input=document.createElement('textarea');
 header.className='investment-topbar';footer.className='mobile-bottom-nav';scroll.style.overflowY='auto';host.append(header,scroll,footer);scroll.append(input);document.body.append(host);
 const rect=(top,height)=>({top,bottom:top+height,left:0,right:300,x:0,y:top,width:300,height,toJSON(){return {}}});
 const previousHeight=window.innerHeight;header.getBoundingClientRect=()=>rect(0,74);footer.getBoundingClientRect=()=>rect(398,67);scroll.getBoundingClientRect=()=>rect(74,391);
 Object.defineProperty(scroll,'clientHeight',{value:391});Object.defineProperty(scroll,'scrollHeight',{value:1400});Object.defineProperty(window,'innerHeight',{configurable:true,value:465});
 scroll.scrollTop=50;input.getBoundingClientRect=()=>rect(290-(scroll.scrollTop-50),149);input.value='Unpublished fixture; keep every character.';input.focus();input.setSelectionRange(7,11);
 try{assert.equal(revealFocusedWorkspaceInput(host),53);assert.equal(scroll.scrollTop,103);assert.ok(input.getBoundingClientRect().bottom<398);assert.equal(input.value,'Unpublished fixture; keep every character.');assert.equal(input.selectionStart,7);assert.equal(input.selectionEnd,11);assert.equal(document.activeElement,input);assert.equal(revealFocusedWorkspaceInput(host),0,'no repeated correction after the editor fits');}
 finally{Object.defineProperty(window,'innerHeight',{configurable:true,value:previousHeight});host.remove();}
});

test('visible editor and controls outside the workspace never move its scroll position',()=>{
 const host=document.createElement('main'),scroll=document.createElement('div'),input=document.createElement('textarea');host.append(scroll);scroll.append(input);document.body.append(host);scroll.style.overflowY='auto';
 const rect=(top,height)=>({top,bottom:top+height,left:0,right:300,x:0,y:top,width:300,height,toJSON(){return {}}});scroll.getBoundingClientRect=()=>rect(74,391);input.getBoundingClientRect=()=>rect(100,100);Object.defineProperty(scroll,'clientHeight',{value:391});Object.defineProperty(scroll,'scrollHeight',{value:1400});scroll.scrollTop=70;input.focus();
 try{assert.equal(revealFocusedWorkspaceInput(host),0);assert.equal(scroll.scrollTop,70);const outside=document.createElement('input');document.body.append(outside);outside.focus();assert.equal(revealFocusedWorkspaceInput(host),0);assert.equal(scroll.scrollTop,70);outside.remove();}
 finally{host.remove();}
});
const account={id:'a',label:'隔离美元账户',currency:'USD',opening:'123.45',opening_ms:1000,evidence:'fixture'};
const snapshot={account,as_of_ms:2000,securities:[],view:{cash:'112.45',cash_fact_balance:'133.45',positions:[]},cash_events:[],trades:[],trade_sources:{},reversible_cash_ids:[],reversible_trade_ids:[]};
const base={unlocked:true,readonly:false,location:'fixture-vault',accounts:[account],securities:[],files:[],receipt:null,snapshot:null};
async function fixture(run){
 const calls=[],navigation=[],host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const transport=async op=>{calls.push(op);if(op.action==='read')return {...base,snapshot};if(op.action==='summary_scope_view')return {...base,summary_scope_inventory:{cash:[account],groups:[],scopes:[]}};if(op.action==='summary_read')return {...base,summary:{query:op.query,fingerprint:'fixture',status:'partial',total:null,rows:[{account:'a',label:account.label,currency:'USD',cash:'112.45',holdings:null,issues:['missing_quote']} ]}};return base;};
 const render=page=>root.render(h(Ledger,{identity:'隔离身份',identityOwner:'owner',page,transport,onNavigate:p=>navigation.push(p)}));
 try{await act(async()=>{render('portfolio');await new Promise(r=>setTimeout(r,0));});await run({host,root,render,calls,navigation});}finally{await act(async()=>root.unmount());host.remove();}
}
test('asset reading precedes preserved low-frequency tools and keeps unknown valuation honest',async()=>fixture(async({host,calls,navigation})=>{
 assert.equal(host.querySelector('[aria-label="资产数据概览"] h2').textContent,'资产概览');
 const numbers=host.querySelector('[aria-label="资产数据概览"]'),accounts=host.querySelector('[aria-label="资产账户与币种"]'),positions=host.querySelector('[aria-label="资产持仓"]'),maintenance=host.querySelector('[aria-label="账户与录入管理"]');
 assert.ok(numbers.compareDocumentPosition(accounts)&Node.DOCUMENT_POSITION_FOLLOWING);
 assert.ok(accounts.compareDocumentPosition(positions)&Node.DOCUMENT_POSITION_FOLLOWING);
 assert.ok(positions.compareDocumentPosition(maintenance)&Node.DOCUMENT_POSITION_FOLLOWING);
 assert.match(accounts.textContent,/112.45 USD/);assert.match(accounts.textContent,/持仓估值未核验 USD/);
 assert.match(numbers.textContent,/未核验/);
 for(const label of ['账户与录入管理','定存与负债管理','身份多币种汇总','净资产与负债来源'])assert.equal(host.querySelector(`details[aria-label="${label}"]`).open,false);
 assert.equal(calls.filter(op=>op.action==='summary_read').length,1);
 const before=calls.length;
 await act(async()=>{maintenance.open=true;maintenance.dispatchEvent(new Event('toggle'));});
 assert.equal(calls.length,before,'expansion never writes or re-reads financial facts');
 await act(async()=>[...accounts.querySelectorAll('button')][0].click());
 assert.deepEqual(navigation,['holdings']);
 assert.equal(calls.filter(op=>!['open','read','summary_scope_view','summary_read','liability_view','term_deposit_view','liability_cash_view'].includes(op.action)).filter(op=>op.action.includes('confirm')).length,0);
}));
test('closing maintenance and opening analysis preserve account selection and the current read',async()=>fixture(async({host,calls})=>{
 const maintenance=host.querySelector('[aria-label="账户与录入管理"]');maintenance.open=true;
 const select=maintenance.querySelector('select');assert.equal(select.value,'a');
 const before=calls.filter(op=>op.action==='summary_read').length;
 maintenance.open=false;
 const more=host.querySelector('.asset-more-actions');
 await act(async()=>{more.open=true;more.dispatchEvent(new Event('toggle'));});
 await act(async()=>[...more.querySelectorAll('button')].find(b=>b.textContent==='收益分析').click());
 assert.ok(host.querySelector('[role="dialog"][aria-label="资产分析"]'));
 await act(async()=>host.querySelector('button[aria-label="返回资产"]').click());
 assert.equal(select.value,'a');assert.equal(maintenance.open,false);
 assert.equal(calls.filter(op=>op.action==='summary_read').length,before);
}));
