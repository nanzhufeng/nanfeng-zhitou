import assert from 'node:assert/strict';
import fs from 'node:fs';
import { test, after } from 'node:test';
import { Window } from 'happy-dom';
import { createServer } from 'vite';
const window=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const key of ['window','document','navigator','HTMLElement','HTMLInputElement','HTMLTextAreaElement','Event','MouseEvent'])Object.defineProperty(globalThis,key,{value:key==='window'?window:window[key],configurable:true});
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const vite=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {createRoot}=await import('react-dom/client');
const {createElement:h,act}=await import('react');
const {LocalDiagnosticsPanel}=await vite.ssrLoadModule('/src/LocalDiagnosticsPanel.tsx');
after(async()=>{await vite.close();await window.happyDOM.close();});
test('actual complete ordinary PDF IPC report remains reviewable and export requires human approval',async()=>{
 const actual=JSON.parse(fs.readFileSync(new URL('../../../.runtime/g16-pdf-ipc-native01.json',import.meta.url),'utf8'));
 const check=actual.cases.at(-1).check;
 assert.equal(check.report.entries.filter(e=>e.event==='pdf_extraction').length,5);
 const container=document.createElement('div');const root=createRoot(container);const calls=[];
 const bridge={available:()=>true,invoke:async(name)=>{calls.push(name);if(name==='local_diagnostic_check')return check;if(name==='local_diagnostic_export')return actual.export;throw new Error('unexpected command');}};
 try{
  await act(async()=>root.render(h(LocalDiagnosticsPanel,{bridge})));
  await act(async()=>container.querySelector('button').click());
  assert.match(container.textContent,/本地自检已完成/);
  const preview=container.querySelector('textarea');assert.ok(preview);assert.equal(preview.readOnly,true);
  assert.deepEqual(JSON.parse(preview.value),check.report);
  assert.ok(!preview.value.includes('synthetic-private'));assert.ok(!preview.value.includes('中文研究报告'));
  const button=Array.from(container.querySelectorAll('button')).find(b=>b.textContent==='导出本地诊断文件');
  assert.ok(button.disabled);assert.deepEqual(calls,['local_diagnostic_check']);
  await act(async()=>container.querySelector('input[type=checkbox]').click());
  assert.equal(button.disabled,false);await act(async()=>button.click());
  assert.match(container.textContent,/诊断文件已保存/);assert.ok(container.textContent.includes(actual.export.fileName));
  assert.deepEqual(calls,['local_diagnostic_check','local_diagnostic_export']);assert.equal(button.disabled,true);
 }finally{await act(async()=>root.unmount());}
});
