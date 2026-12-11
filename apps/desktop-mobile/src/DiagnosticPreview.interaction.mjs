import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

process.env.TZ='Asia/Shanghai';
const window = new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {AboutPanel}=await server.ssrLoadModule('/src/AboutPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});

async function about(info,verify){
 const container=document.createElement('div');document.body.append(container);
 const root=createRoot(container);let returns=0;
 try{
  await act(async()=>root.render(h(AboutPanel,{buildInfo:info,onBack:()=>returns++})));
  const rows=new Map([...container.querySelectorAll('.workspace-record-fields > div')]
   .map(row=>[row.querySelector('dt').textContent,row.querySelector('dd')]));
  await verify(container,rows);
  await act(async()=>container.querySelector('button').click());
  assert.equal(returns,1);
 }finally{await act(async()=>root.unmount());container.remove()}
}

test('About shows the installed Android build number, local build time and project repository without a diagnostic preview',async()=>{
 const info={platform:'android',appVersion:'0.1.2',buildNumber:1002,gitCommit:'b'.repeat(40),
  sourceState:'dirty',buildEpochSeconds:String(Date.UTC(2026,11,9,18,13)/1000)};
 await about(info,(container,rows)=>{
  assert.equal(rows.get('构建号')?.textContent,'1002');
  assert.equal(rows.get('构建时间')?.textContent,'2026-12-10 02:13');
  assert.equal(rows.get('构建基准')?.textContent,'b'.repeat(40));
  assert.equal(rows.get('源码与更新')?.querySelector('a')?.getAttribute('href'),'https://github.com/nanzhufeng/nanfeng-zhitou');
  assert.equal(rows.has('源码状态'),false);
  assert.equal(container.querySelector('details, textarea'),null);
  assert.doesNotMatch(container.textContent,/诊断预览|运行本地自检/);
 });
});

test('About rejects malformed metadata and does not show an Android build number on Windows',async()=>{
 const invalid='synthetic-private-value';
 for(const platform of ['android','windows'])await about({platform,appVersion:invalid,buildNumber:platform==='android'?1.5:1002,gitCommit:invalid,buildEpochSeconds:invalid},(container,rows)=>{
  assert.equal(rows.get('版本')?.textContent,`${platform==='android'?'Android':'Windows'} · 不可用`);
  assert.equal(rows.get('构建时间')?.textContent,'未嵌入');
  assert.equal(rows.get('构建基准')?.textContent,'未嵌入');
  assert.equal(rows.get('构建号')?.textContent,platform==='android'?'不可用':undefined);
  assert.doesNotMatch(container.textContent,/synthetic-private-value/);
 });
});
