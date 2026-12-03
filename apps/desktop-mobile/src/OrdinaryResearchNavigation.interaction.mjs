import assert from 'node:assert/strict';
import {after, test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

const window = new Window({url:'http://navigation.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for (const name of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','Event','Node']) globalThis[name] = name === 'window' ? window : window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT = true;
globalThis.isTauri = true;
const {createElement:h, act} = await import('react');
const {createRoot} = await import('react-dom/client');
const server = await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {OrdinaryResearch} = await server.ssrLoadModule('/src/OrdinaryResearch.tsx');
after(async()=>{delete globalThis.isTauri;await server.close();await window.happyDOM.close();});

for (const mode of ['valuation','opportunities','journal']) {
  test(`${mode} replaces its loading navigation with one ready navigation`, async()=>{
    const host=document.createElement('div');document.body.append(host);
    const root=createRoot(host), calls=[];
    let resolveRead;
    window.__TAURI_INTERNALS__={invoke:async(command,args)=>{
      calls.push({command,action:args.request.operation.action});
      assert.equal(command,'ordinary_research_action');
      assert.equal(args.request.operation.action,'accounts');
      return new Promise(resolve=>{resolveRead=resolve;});
    }};
    const navigation=()=>[...host.querySelectorAll('nav[aria-label="研究分类"]')].filter(element=>!element.closest('[hidden]'));
    try {
      await act(async()=>root.render(h(OrdinaryResearch,{embedded:true,mode,namespace:'navigation-ready',entries:[],onDraftChange(){},onWatchlist(){},onWorkspaceNavigate(){}})));
      assert.equal(navigation().length,1);
      await act(async()=>resolveRead({ordinary_securities:[]}));
      assert.equal(navigation().length,1,'ready content owns exactly one copy of the same navigation');
      assert.ok(![...host.querySelectorAll('[role="status"]')].some(element=>element.textContent.includes('正在读取普通研究证券范围')),'catalog loading has ended');
      assert.equal(host.querySelector('[role="alert"]'),null);
      assert.deepEqual(calls,[{command:'ordinary_research_action',action:'accounts'}]);
    } finally {await act(async()=>root.unmount());host.remove();delete window.__TAURI_INTERNALS__;}
  });

  test(`${mode} keeps research navigation available during native catalog loading and failure`, async()=>{
    const host=document.createElement('div');document.body.append(host);
    const root=createRoot(host), calls=[], destinations=[];
    let rejectRead;
    window.__TAURI_INTERNALS__={invoke:async(command,args)=>{
      calls.push({command,action:args.request.operation.action});
      assert.equal(command,'ordinary_research_action');
      assert.equal(args.request.operation.action,'accounts');
      return calls.length===1 ? new Promise((_,reject)=>{rejectRead=reject;}) : {ordinary_securities:[]};
    }};
    const inspect=async()=>{
      const navigation=host.querySelectorAll('nav[aria-label="研究分类"]');
      assert.equal(navigation.length,1,'loading/failure must not remove or duplicate the shared navigation');
      const buttons=[...navigation[0].querySelectorAll('button')];
      assert.deepEqual(buttons.map(button=>button.textContent),['公司研究','估值','机会观察','日志与会议']);
      assert.equal(buttons.filter(button=>button.getAttribute('aria-current')==='page').length,1);
      for(const button of buttons){assert.equal(button.disabled,false);await act(async()=>button.click());}
    };
    try {
      await act(async()=>root.render(h(OrdinaryResearch,{embedded:true,mode,namespace:'navigation-failure',entries:[],onDraftChange(){},onWatchlist(){},onWorkspaceNavigate:view=>destinations.push(view)})));
      assert.equal(typeof rejectRead,'function');
      await inspect();
      await act(async()=>rejectRead(Error('合成原生目录读取失败')));
      assert.match(host.querySelector('[role="alert"]').textContent,/合成原生目录读取失败/);
      await inspect();
      assert.deepEqual(destinations,['research','valuation','opportunities','journal','research','valuation','opportunities','journal']);
      assert.deepEqual(calls,[{command:'ordinary_research_action',action:'accounts'}],'navigation never requests private data or writes');
      const retry=[...host.querySelectorAll('button')].find(button=>button.textContent==='重新读取研究目录');
      assert.ok(retry,'a failed catalog read must have an explicit read-only retry');
      await act(async()=>retry.click());
      assert.equal(host.querySelector('[role="alert"]'),null,'successful retry clears the original read failure');
      assert.equal([...host.querySelectorAll('nav[aria-label="研究分类"]')].filter(element=>!element.closest('[hidden]')).length,1);
      assert.ok(![...host.querySelectorAll('button')].some(button=>button.textContent==='重新读取研究目录'),'retry is contextual, not a permanent entry');
      assert.deepEqual(calls,[{command:'ordinary_research_action',action:'accounts'},{command:'ordinary_research_action',action:'accounts'}]);
    } finally {await act(async()=>root.unmount());host.remove();delete window.__TAURI_INTERNALS__;}
  });
}
