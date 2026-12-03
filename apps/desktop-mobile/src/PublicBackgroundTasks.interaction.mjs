import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const browser=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','Event','Node'])globalThis[name]=name==='window'?browser:browser[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {PublicBackgroundTasks,readBackgroundReceipt}=await server.ssrLoadModule('/src/PublicBackgroundTasks.tsx');
after(async()=>{await server.close();await browser.happyDOM.close()});
const receipt=(enabled=false)=>({platform:'android',enabled,scheduled:enabled,running:false,intervalMs:900000,sources:['vix','vxn','csi300','sse','sp500','ndx'].map(id=>({id,name:id,checkedMs:1000,fetchedMs:900,sourceTime:'2026-11-06',value:'25.64',error:''}))});
async function fixture(request){const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const render=active=>act(async()=>root.render(h(PublicBackgroundTasks,{active,available:true,request})));
 await render(true);
 const button=text=>[...host.querySelectorAll('button')].find(x=>x.textContent===text);
 return {host,render,button,click:text=>act(async()=>{assert.ok(button(text),text);button(text).click()}),close:async()=>{await act(async()=>root.unmount());host.remove()}};
}
test('reading never enables; explicit enable/disable follows native receipt and retains source dates',async()=>{
 let enabled=false;const calls=[];const f=await fixture(async action=>{calls.push(action);if(action!=='state')enabled=action==='enable';return receipt(enabled)});
 try{assert.deepEqual(calls,[]);await f.click('读取后台状态');assert.deepEqual(calls,['state']);await f.click('开启公开行情更新');assert.equal(enabled,true);assert.match(f.host.textContent,/2026-11-06/);await f.click('停止公开行情更新');assert.equal(enabled,false);assert.match(f.host.textContent,/已关闭/);assert.equal(f.host.querySelectorAll('article').length,6)}finally{await f.close()}
});
test('lost stop response removes claimed state and rereads without automatic enable or repeat mutation',async()=>{
 let enabled=true,loss=true;const calls=[];const f=await fixture(async action=>{calls.push(action);if(action==='disable'){enabled=false;if(loss)throw Error('连接中断')}return receipt(enabled)});
 try{await f.click('读取后台状态');await f.click('停止公开行情更新');assert.match(f.host.textContent,/连接中断/);assert.equal(f.button('开启公开行情更新'),undefined);loss=false;await f.click('读取后台状态');assert.ok(f.button('开启公开行情更新'));assert.deepEqual(calls,['state','disable','state'])}finally{await f.close()}
});
test('inactive page discards late receipt; rapid clicks create one operation',async()=>{
 let resolve,calls=0;const f=await fixture(()=>{calls++;return new Promise(r=>resolve=r)});
 try{await f.click('读取后台状态');await f.click('读取后台状态');assert.equal(calls,1);await f.render(false);await act(async()=>resolve(receipt(true)));assert.doesNotMatch(f.host.textContent,/系统已接收周期任务/)}finally{await f.close()}
});
test('missing/duplicate sources, wrong platform and invalid values cannot become success',()=>{
 for(const mutate of [r=>r.platform='windows',r=>r.sources.pop(),r=>r.sources[0].id='vxn',r=>r.sources[0].value='NaN',r=>r.sources[0].fetchedMs=-1,r=>r.sources[0].sourceTime='']){const r=receipt();mutate(r);assert.throws(()=>readBackgroundReceipt(r))}
});
test('false stop acknowledgement and accepted-but-not-scheduled start stay unconfirmed',async()=>{
 let next=receipt(true);const f=await fixture(async()=>next);
 try{await f.click('读取后台状态');await f.click('停止公开行情更新');assert.match(f.host.textContent,/停止结果尚未核实/);next=receipt(false);await f.click('读取后台状态');next={...receipt(true),scheduled:false};await f.click('开启公开行情更新');assert.match(f.host.textContent,/系统尚未接受/)}finally{await f.close()}
});
