import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const browser=new Window({url:'http://source-history.invalid'});
for(const n of ['window','document','HTMLElement','HTMLSelectElement','Event','Node','MutationObserver'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {SourceHistory}=await server.ssrLoadModule('/src/SourceHistory.tsx');
const {SourceSettingsPanel}=await server.ssrLoadModule('/src/SourceSettingsPanel.tsx');
after(async()=>{await server.close();await browser.happyDOM.close()});
const file={id:'archived-file',name:'已归档公开合成来源.csv',parser:'activity-v5',raw_sha256:'a'.repeat(64),groups:[],document:{issues:[],subtotal_lines:[],balances:[],rows:[]}};
const receipt={file_id:file.id,review_id:'review-1',commits:[{imported:[{id:'trade-1'}],skipped:['3']}]};
async function scene(request,run){const host=document.createElement('div');document.body.append(host);const root=createRoot(host);try{await act(async()=>root.render(h(SourceHistory,{request})));const click=async name=>{const b=[...host.querySelectorAll('button')].find(e=>e.textContent===name);assert.ok(b,name);await act(async()=>{b.click()})};const select=async()=>{await act(async()=>{const e=host.querySelector('select');e.value=file.id;e.dispatchEvent(new Event('change',{bubbles:true}))})};await run({host,click,select});}finally{await act(async()=>root.unmount());host.remove()}}
test('archived source distinguishes explicit no receipt, confirmed receipt and incomplete or foreign replies',async()=>{
 for(const [name,response,state] of [['none',{file_receipt:null},'此来源尚无整文件确认回执'],['confirmed',{file_receipt:receipt},'1 条交易，1 行跳过'],['omitted',{},'回执读取失败'],['foreign',{file_receipt:{...receipt,file_id:'other-file'}},'回执读取失败'],['malformed',{file_receipt:{file_id:file.id,review_id:'r',commits:[{}]}},'回执读取失败']]){
  await scene(async o=>o.action==='file_sources'?{file_page:[file]}:structuredClone(response),async({host,click,select})=>{await click('读取下一页来源文件');await select();assert.ok(host.textContent.includes(state),name+': '+host.textContent);if(state==='回执读取失败')assert.ok(!host.textContent.includes('此来源尚无整文件确认回执'));});
 }
});
test('a repeated source page is rejected without duplicating archived files',async()=>{
 await scene(async()=>({file_page:[file]}),async({host,click})=>{await click('读取下一页来源文件');await click('读取下一页来源文件');assert.equal(host.querySelectorAll('select option').length,2);assert.match(host.querySelector('[role=alert]')?.textContent??'',/来源.*不一致/);});
});
test('missing cash reply retains the last historical rows and reports failure instead of an empty result',async()=>{
 let reads=0;await scene(async()=>++reads===1?{cash_reports:[{file_id:file.id,account:'account',currency:'USD',source:'公开合成来源',raw_sha256:file.raw_sha256,cutoff_ms:1790000000000,status:{status:'difference',derived:'9007199254740993.125',stated:'9007199254740993.12',difference:'0.005'}}]}:{},async({host,click})=>{await click('读取历史现金对账');assert.match(host.textContent,/9007199254740993.125/);await click('读取历史现金对账');assert.match(host.textContent,/9007199254740993.125/);assert.ok(host.querySelector('[role=alert]'));assert.ok(!host.textContent.includes('暂无历史现金核对记录'));});
});
test('settings source consumer also refuses undefined or malformed confirmation replies',async()=>{
 for(const response of [{file_receipt:undefined},{file_receipt:{file_id:file.id,commits:[]}}]){
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);try{await act(async()=>root.render(h(SourceSettingsPanel,{active:true,unlocked:true,accounts:[],files:[file],request:async o=>o.action==='fund_view'?{fund_view:{platforms:[]}}:response})));await act(async()=>[...host.querySelectorAll('button')].find(e=>e.textContent==='核对确认回执').click());assert.match(host.textContent,/确认状态读取失败/);assert.ok(!host.textContent.includes('未查得整文件确认回执'));}finally{await act(async()=>root.unmount());host.remove()}
 }
});
