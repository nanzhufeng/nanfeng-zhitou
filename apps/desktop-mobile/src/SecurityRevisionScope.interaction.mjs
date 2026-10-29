import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://security-scope.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'}),{SecurityRevisionPanel}=await server.ssrLoadModule('/src/SecurityRevisionPanel.tsx');
after(async()=>{await server.close();await window.happyDOM.close()});
const original={listing:'listing',editable:true,symbol:'OLD',venue:'XNAS',currency:'USD',timezone:'America/New_York',from_ms:0,revision:1,name:'synthetic',instrument:'instrument',catalog:'catalog',kind:'stock'};
async function mount(request){const host=document.createElement('div');document.body.append(host);const root=createRoot(host);const render=securities=>act(async()=>root.render(h(SecurityRevisionPanel,{owner:'owner',securities,readonly:false,request})));await render([original]);return {host,render,close:async()=>{await act(async()=>root.unmount());host.remove()}};}
async function change(host,label,value){await act(async()=>{const e=host.querySelector(`[aria-label="${label}"]`);assert.ok(e,label);if(e instanceof window.HTMLSelectElement){e.value=value;e.dispatchEvent(new Event('change',{bubbles:true}));}else{Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(e,value);e.dispatchEvent(new Event('input',{bubbles:true}));}});}
async function click(host,label){await act(async()=>{const e=[...host.querySelectorAll('button')].find(e=>e.textContent===label);assert.ok(e,label);e.click();await Promise.resolve()});}
async function draft(host){await act(async()=>host.querySelector('summary').click());await change(host,'当前证券身份','listing');await change(host,'新代码','NEW');await change(host,'变更依据','original evidence');await change(host,'证券变更审阅理由','reviewed original identity');}

test('a refreshed identity revision cannot silently rebase the existing draft; explicit discard and selection uses the new revision',async()=>{
 const requests=[],app=await mount(async o=>{requests.push(o);return {}});
 try{await draft(app.host);await app.render([{...original,revision:2,symbol:'REMOTE',venue:'XNYS'}]);await click(app.host,'生成身份变更预览');assert.equal(requests.length,0,'known-stale source must not send the old fields against a freshly observed revision');assert.equal(app.host.querySelector('[aria-label="新代码"]').value,'NEW');assert.equal(app.host.querySelector('[aria-label="新市场代码 MIC"]').value,'XNAS');assert.match(app.host.textContent,/版本.*变化/);
  await change(app.host,'当前证券身份','');await click(app.host,'继续编辑当前证券草稿');assert.equal(app.host.querySelector('[aria-label="变更依据"]').value,'original evidence');await change(app.host,'当前证券身份','');await click(app.host,'丢弃证券草稿并更换身份');await change(app.host,'当前证券身份','listing');assert.equal(app.host.querySelector('[aria-label="新市场代码 MIC"]').value,'XNYS');await change(app.host,'新代码','FINAL');await change(app.host,'变更依据','new reviewed evidence');await change(app.host,'证券变更审阅理由','reviewed current identity');await click(app.host,'生成身份变更预览');assert.equal(requests.length,1);assert.equal(requests[0].action,'security_revision_prepare');assert.equal(requests[0].draft.expected_revision,2);assert.equal(requests[0].draft.venue,'XNYS');assert.equal(requests[0].draft.symbol,'FINAL');
 }finally{await app.close()}
});

test('a preview whose source revision changed remains visible and cancellable but cannot publish',async()=>{
 const requests=[],preview={owner:'owner',proof:'proof',publication_fingerprint:'fingerprint',token:'token',prepared_ms:100,change:'symbol',before:original,after:{...original,symbol:'NEW',revision:2,from_ms:101}};
 const app=await mount(async o=>{requests.push(o);return o.action==='security_revision_prepare'?{security_revision_preview:preview}:{}});
 try{await draft(app.host);await click(app.host,'生成身份变更预览');await act(async()=>app.host.querySelector('[aria-label="证券身份变更确认预览"] input[type=checkbox]').click());await app.render([{...original,revision:2,symbol:'REMOTE',venue:'XNYS'}]);await click(app.host,'确认发布身份版本');assert.equal(requests.filter(o=>o.action==='security_revision_finish'&&o.publish).length,0,'stale preview must not be published');assert.ok(app.host.querySelector('[aria-label="证券身份变更确认预览"]'),'preserve the frozen preview until an explicit cancellation');await click(app.host,'取消预览');assert.deepEqual(requests.at(-1),{action:'security_revision_finish',token:'token',publish:false,confirmed:false});assert.equal(app.host.querySelector('[aria-label="变更依据"]').value,'original evidence');
 }finally{await app.close()}
});
