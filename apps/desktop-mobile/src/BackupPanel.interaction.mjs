import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://fixture.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','navigator','HTMLElement','Event','MouseEvent','Node'])Object.defineProperty(globalThis,name,{configurable:true,value:name==='window'?window:window[name]});
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {BackupPanel}=await server.ssrLoadModule('/src/BackupPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
async function fixture(props,work){const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const button=text=>[...host.querySelectorAll('button')].find(e=>e.textContent===text);
 const click=async text=>{const b=button(text);assert.ok(b,`Missing ${text}`);await act(async()=>{b.click();await new Promise(r=>setTimeout(r,0))});};
 try{await act(async()=>root.render(h(BackupPanel,props)));await work({host,button,click});}finally{await act(async()=>root.unmount());host.remove()}}
test('Android export requires separate recovery material acknowledgement and only sends the selected backup id',async()=>{
 const calls=[],backup={id:'1'.repeat(32),package_path:'/private/encrypted.nfzbkp'};
 await fixture({androidFiles:true,request:async op=>op.action==='backup'?{backup}:{recovery_code:'synthetic-material'},fileRequest:async op=>{calls.push(op);return {status:'cancelled'}}},async({host,button,click})=>{
  await click('创建加密备份');assert.equal(button('保存加密备份文件').disabled,true);await click('读取备份导出回执');calls.length=0;
  await act(async()=>host.querySelector('input[type=checkbox]').click());
  await click('保存加密备份文件');assert.deepEqual(calls,[{action:'export',backup_id:backup.id,materials_saved:true}]);
  assert.match(host.textContent,/取消/);assert.equal(host.textContent.includes('synthetic-material'),false);
 });
});
test('after reauthentication export receipt can be queried without recreating a package or revealing material',async()=>{
 const calls=[];
 await fixture({androidFiles:true,request:async()=>{throw Error('No financial operation expected')},fileRequest:async op=>{calls.push(op);return {status:'completed',backupId:'2'.repeat(32),fileName:'encrypted.nfzbkp',bytes:123,sha256:'a'.repeat(64)}}},async({host,click})=>{
  await click('读取备份导出回执');assert.deepEqual(calls,[{action:'status'}]);assert.match(host.textContent,/123/);assert.match(host.textContent,/encrypted.nfzbkp/);
 });
});
test('unknown export blocks every further export until its matching closed receipt is read; empty is not failure proof',async()=>{
 let exports=0,status=0;const backup={id:'3'.repeat(32),package_path:'/private/package.nfzbkp'};
 await fixture({androidFiles:true,request:async op=>op.action==='backup'?{backup}:{recovery_code:'synthetic-material'},fileRequest:async op=>{
  if(op.action==='export'){exports++;throw Error('lost reply')}
  return ++status<=2?{status:'empty'}:{status:'cancelled',backupId:backup.id};
 }},async({host,button,click})=>{
  await click('创建加密备份');await click('读取备份导出回执');await act(async()=>host.querySelector('input[type=checkbox]').click());await click('保存加密备份文件');
  assert.equal(exports,1);assert.equal(button('保存加密备份文件').disabled,true);
  await click('读取备份导出回执');assert.equal(button('保存加密备份文件').disabled,true);assert.equal(exports,1);
  await click('读取备份导出回执');assert.equal(button('保存加密备份文件').disabled,false);
 });
});
test('existing package export after restart uses a catalog id and external-material acknowledgement without revealing a code',async()=>{
 const row={id:'4'.repeat(32),package_path:'/private/original.nfzbkp',bytes:123,sha256:'a'.repeat(64)},calls=[];
 await fixture({androidFiles:true,request:async op=>{assert.equal(op.action,'backup_packages');return {backup_packages:[row]}},fileRequest:async op=>{calls.push(op);return {status:'cancelled',backupId:row.id}}},async({host,button,click})=>{
  await click('列出已有金融备份包');assert.equal(button('保存该加密备份文件').disabled,true);await click('读取备份导出回执');calls.length=0;
  await act(async()=>host.querySelector('input[type=checkbox]').click());await click('保存该加密备份文件');
  assert.deepEqual(calls,[{action:'export',backup_id:row.id,materials_saved:true}]);
 });
});
