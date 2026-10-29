import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','navigator','HTMLElement','Event','MouseEvent','Node','File'])Object.defineProperty(globalThis,name,{configurable:true,value:name==='window'?window:window[name]});
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {NativeCsvSelection}=await server.ssrLoadModule('/src/NativeCsvSelection.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
async function fixture(props,work){const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const click=label=>act(async()=>{const button=[...host.querySelectorAll('button')].find(b=>b.textContent===label);assert.ok(button);button.click();await new Promise(r=>setTimeout(r,0))});
 try{await act(async()=>root.render(h(NativeCsvSelection,{kind:'trade',label:'成交 CSV 文件',disabled:false,dirty:false,...props})));await work({host,root,click});}finally{await act(async()=>root.unmount());host.remove()}}
test('native choose stages without giving bytes to the archive; explicit read supplies the exact CSV',async()=>{
 const calls=[],selected=[];
 await fixture({request:async op=>{calls.push(op);return op.action==='choose'?{status:'staged'}:{status:'ready',candidateId:'one',name:'original.csv',raw:[65,44,66,10]}},onSelected:async file=>selected.push({name:file.name,raw:[...new Uint8Array(await file.arrayBuffer())]})},async({host,click})=>{
  await click('选择成交 CSV 文件');assert.equal(selected.length,0);assert.match(host.textContent,/重新验证/);
  await click('读取已选成交 CSV 文件');assert.deepEqual(selected,[{name:'original.csv',raw:[65,44,66,10]}]);assert.deepEqual(calls,[{action:'choose',kind:'trade'},{action:'read',kind:'trade'}]);
 });
});
test('empty, cancelled and malformed native candidates never archive',async()=>{
 let count=0,selection=0;const results=[{status:'empty'},{status:'ready',candidateId:'one',name:'bad.csv',raw:[256]},{status:'cancelled'}];
 await fixture({request:async()=>results[count++],onSelected:()=>selection++},async({host,click})=>{
  await click('读取已选成交 CSV 文件');assert.match(host.textContent,/没有同一身份/);
  await click('读取已选成交 CSV 文件');assert.match(host.textContent,/未完成/);
  await click('选择成交 CSV 文件');assert.match(host.textContent,/已取消/);assert.equal(selection,0);
 });
});
test('a dirty draft cannot launch the external selector; disabled flow cannot read',async()=>{
 let calls=0;
 await fixture({dirty:true,request:async()=>{calls++;return {status:'empty'}},onSelected:()=>assert.fail()},async({host,click})=>{
  assert.equal(host.querySelector('button').disabled,true);await click('选择成交 CSV 文件');assert.equal(calls,0);
 });
 await fixture({disabled:true,request:async()=>{calls++;return {status:'empty'}},onSelected:()=>assert.fail()},async({host,click})=>{
  assert.ok([...host.querySelectorAll('button')].every(b=>b.disabled));await click('读取已选成交 CSV 文件');assert.equal(calls,0);
 });
});
test('late candidate after private tree unmount never reaches the archive',async()=>{
 let resolve,calls=0;
 await fixture({request:()=>new Promise(r=>resolve=r),onSelected:()=>calls++},async({root,click})=>{
  await click('读取已选成交 CSV 文件');await act(async()=>root.unmount());
  await act(async()=>{resolve({status:'ready',candidateId:'one',name:'late.csv',raw:[65]});await Promise.resolve()});assert.equal(calls,0);
 });
});
test('fund JSON candidates keep separate purposes and a 16KiB limit before explicit archive',async()=>{
 for(const kind of ['fund_confirmation','fund_settlement']){
  const calls=[],selected=[];let result={status:'ready',candidateId:'fund',name:'source.json',raw:[123,125]};
  await fixture({kind,label:'基金 JSON 文件',request:async op=>{calls.push(op);return op.action==='choose'?{status:'staged'}:result},onSelected:async file=>selected.push({name:file.name,raw:[...new Uint8Array(await file.arrayBuffer())]})},async({host,click})=>{
   await click('选择基金 JSON 文件');assert.equal(selected.length,0);
   await click('读取已选基金 JSON 文件');assert.deepEqual(selected,[{name:'source.json',raw:[123,125]}]);
   assert.deepEqual(calls,[{action:'choose',kind},{action:'read',kind}]);assert.match(host.textContent,/16KiB/);
   for(const invalid of [{...result,name:'source.csv'},{...result,raw:Array(16385).fill(65)}]){
    result=invalid;await click('读取已选基金 JSON 文件');assert.equal(selected.length,1);assert.match(host.textContent,/未完成/);
   }
  });
 }
});
