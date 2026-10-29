import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
import {createElement} from 'react';
import {renderToStaticMarkup} from 'react-dom/server';
import {createServer} from 'vite';
import {Window} from 'happy-dom';

const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
try {
 const {MarketToolRegistry,MARKET_TOOLS,openRegisteredMarketTool}=await server.ssrLoadModule('/src/MarketToolRegistry.tsx');
 assert.equal(MARKET_TOOLS.length,6);
 const capability=JSON.parse(readFileSync('src-tauri/capabilities/default.json','utf8'));
 assert.deepEqual(capability.permissions.find(p=>p.identifier==='opener:allow-open-url').allow.map(p=>p.url),MARKET_TOOLS.map(t=>t.url));
 const opened=[];
 for(const tool of MARKET_TOOLS)await openRegisteredMarketTool(tool.url,async url=>{opened.push(url)});
 assert.deepEqual(opened,MARKET_TOOLS.map(tool=>tool.url),'all registered native entrances must invoke the opener');
 for(const url of ['javascript:alert(1)','file:///C:/private.txt','https://unregistered.invalid','http://127.0.0.1']){
  await assert.rejects(()=>openRegisteredMarketTool(url,async value=>{opened.push(value)}));
 }
 assert.equal(opened.length,6,'unregistered URLs must never reach the native opener');
 assert.deepEqual(MARKET_TOOLS.map(tool=>tool.url),[
  'https://multi-asset-comparison.pages.dev/',
  'https://tech-analysis.pages.dev/',
  'https://earnings-image.pages.dev/',
  'https://dca-lab1.pages.dev/web/',
  'https://us-valuation-monitor.pages.dev/apps/web/',
  'https://13f-632.pages.dev/',
 ]);
 const html=renderToStaticMarkup(createElement(MarketToolRegistry));
 for(const tool of MARKET_TOOLS){
  assert.match(html,new RegExp(tool.name));
  assert.match(html,new RegExp(`href="${tool.url.replaceAll('/','\\/')}"`));
 }
 assert.equal((html.match(/健康状态<\/dt><dd>未验证 · 从未检查/g)??[]).length,6,'site health must not be invented');
 assert.match(html,/外部网站/);
 assert.match(html,/不会自动读取网页内容/);
 assert.doesNotMatch(html,/已连接|运行正常|实时同步/);

 const window=new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
 for(const name of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
 globalThis.IS_REACT_ACT_ENVIRONMENT=true;
 const {act}=await import('react');
 const {createRoot}=await import('react-dom/client');
 let saved=[],loseReceipt=false,wrongReceipt=null;
 const request=async operation=>{
  if(operation.action==='market_tool_notes')return {market_tool_notes:saved};
  assert.equal(operation.action,'market_tool_save');
  const draft=operation.draft;
  assert.equal(draft.expected_revision,saved[0]?.revision??0);
  saved=[{...draft,owner:'fixture-owner',revision:draft.expected_revision+1,updated_ms:1000,last_health_check_ms:null}];
  if(loseReceipt)throw Error('synthetic lost receipt');
  if(wrongReceipt==='status')return {market_tool_notes:[{...saved[0],status:'unknown'}]};
  if(wrongReceipt==='owner')return {market_tool_notes:[{...saved[0],owner:'another-owner'}]};
  return {market_tool_notes:saved};
 };
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const set=async(input,value,eventType='input')=>act(async()=>{const proto=input.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype;Object.getOwnPropertyDescriptor(proto,'value').set.call(input,value);input.dispatchEvent(new Event(eventType,{bubbles:true}))});
 await act(async()=>root.render(createElement(MarketToolRegistry,{request})));
 await act(async()=>host.querySelector('.market-tool-card button').click());
 await set(host.querySelector('.market-tool-editor input'),'2026-09');
 await set(host.querySelector('.market-tool-editor select'),'user_reported_available','change');
 await act(async()=>host.querySelector('.market-tool-editor').dispatchEvent(new Event('submit',{bubbles:true,cancelable:true})));
 assert.equal(saved[0].version,'2026-09');
 assert.match(host.textContent,/本人标记可打开 · 未在线核验/);
 await act(async()=>root.unmount());host.remove();
 const reopened=document.createElement('div');document.body.append(reopened);const root2=createRoot(reopened);
 await act(async()=>root2.render(createElement(MarketToolRegistry,{request})));
 assert.match(reopened.textContent,/2026-09/);
 loseReceipt=true;
 await act(async()=>reopened.querySelector('.market-tool-card button').click());
 await set(reopened.querySelector('.market-tool-editor select'),'user_reported_unavailable','change');
 await act(async()=>reopened.querySelector('.market-tool-editor').dispatchEvent(new Event('submit',{bubbles:true,cancelable:true})));
 assert.match(reopened.textContent,/保存结果待核对/);
 assert.equal(reopened.querySelector('.market-tool-editor button[type="submit"]').disabled,true);
 loseReceipt=false;
 await act(async()=>reopened.querySelector('.market-tool-feedback button').click());
 assert.match(reopened.textContent,/本人标记不可用 · 未在线核验/);
 wrongReceipt='status';
 await act(async()=>reopened.querySelector('.market-tool-card button').click());
 await set(reopened.querySelector('.market-tool-editor select'),'user_reported_available','change');
 await act(async()=>reopened.querySelector('.market-tool-editor').dispatchEvent(new Event('submit',{bubbles:true,cancelable:true})));
 assert.match(reopened.textContent,/保存结果待核对/,'same-revision reply with a different saved status must not be accepted');
 assert.equal(reopened.querySelector('.market-tool-editor button[type="submit"]').disabled,true);
 wrongReceipt=null;
 await act(async()=>reopened.querySelector('.market-tool-feedback button').click());
 assert.match(reopened.textContent,/本人标记可打开 · 未在线核验/);
 wrongReceipt='owner';
 await act(async()=>reopened.querySelector('.market-tool-card button').click());
 await set(reopened.querySelector('.market-tool-editor select'),'user_reported_unavailable','change');
 await act(async()=>reopened.querySelector('.market-tool-editor').dispatchEvent(new Event('submit',{bubbles:true,cancelable:true})));
 assert.match(reopened.textContent,/保存结果待核对/,'same-revision reply from another owner must not be accepted');
 wrongReceipt=null;
 await act(async()=>reopened.querySelector('.market-tool-feedback button').click());
 assert.match(reopened.textContent,/本人标记不可用 · 未在线核验/);
 globalThis.isTauri=true;
 const nativeAttempts=[];
 window.__TAURI_INTERNALS__={invoke:async(command,args)=>{nativeAttempts.push({command,args});throw Error('isolated native opener failure');}};
 try{
  await act(async()=>reopened.querySelector('.market-tool-card a').click());
  assert.equal(nativeAttempts.length,1);assert.equal(nativeAttempts[0].command,'plugin:opener|open_url');
  assert.equal(nativeAttempts[0].args.url,MARKET_TOOLS[0].url);
  assert.match(reopened.querySelector('[role="alert"]').textContent,/无法打开房价与多资产对比，请检查系统浏览器或网络/);
  assert.match(reopened.textContent,/本人标记不可用 · 未在线核验/,'opener failure must not rewrite saved tool notes');
 }finally{delete window.__TAURI_INTERNALS__;delete globalThis.isTauri;}
 await act(async()=>root2.unmount());reopened.remove();await window.happyDOM.close();
 console.log(JSON.stringify({ok:true,registeredUrls:6,unregisteredRejected:4,saveReadbackProtection:true,nativeOpenerFailureFeedback:true,scope:'isolated mocked opener and note transport; not OS browser or website health'}));
} finally { await server.close(); }
