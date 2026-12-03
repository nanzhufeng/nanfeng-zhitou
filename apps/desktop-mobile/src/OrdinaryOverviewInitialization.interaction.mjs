import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
// Explicit synthetic Native boundary: no real account, database, market or private assets.
const browser=new Window({url:'http://research-workspace.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','HTMLInputElement','HTMLTextAreaElement','HTMLSelectElement','HTMLDialogElement','Event','Node','ResizeObserver','MutationObserver'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.innerWidth=browser.innerWidth;globalThis.innerHeight=browser.innerHeight;globalThis.getComputedStyle=browser.getComputedStyle.bind(browser);globalThis.requestAnimationFrame=callback=>browser.requestAnimationFrame(callback);globalThis.IS_REACT_ACT_ENVIRONMENT=true;
browser.HTMLElement.prototype.scrollIntoView=function(){};
const{createElement:h,act}=await import('react');const{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const{useOrdinaryOverview}=await server.ssrLoadModule('/src/useOrdinaryOverview.ts');
after(async()=>{await server.close();await browser.happyDOM.close()});
const entry={id:'US:MSFT:USD:stock',symbol:'MSFT',name:'微软',venue:'US',currency:'USD',kind:'stock'};
const scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)};
const raw={securities:[{...entry,catalog:scope.catalog,instrument:scope.entity,listing:'',timezone:'',from_ms:0,revision:1,editable:false}],research_view:{scope,facts:[],questions:[],report:{publications:[],decisions:[]}},cash_view:{scope,checked_ms:1000,snapshots:[]},financial_view:{version:1,scope,checked_ms:1000,supplements:[]},cash_capture_allowed:true,financial_capture_allowed:true};
function Harness(){const data=useOrdinaryOverview('guest',entry,true,0);return h('output',null,JSON.stringify({symbol:data.security?.symbol,cash:data.cash?.snapshots,researchError:data.researchError,allowed:data.cashCaptureAllowed}));}
test('first supported SEC company explicitly prepares the missing store; subsequent recovery reads remain readonly',async()=>{
 globalThis.isTauri=true;let prepared=false;const calls=[];
 browser.__TAURI_INTERNALS__={invoke:async(command,args)=>{calls.push({command,args});if(command==='ordinary_security_overview'){if(args.initializeMissing===true)prepared=true;if(!prepared)throw Error('unable to open database file');return structuredClone(raw);}throw Error('Synthetic offline SEC transport');}};
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{await act(async()=>{root.render(h(Harness));await new Promise(r=>setTimeout(r,40))});const data=JSON.parse(host.textContent);assert.equal(data.symbol,'MSFT');assert.equal(data.researchError,'');assert.deepEqual(data.cash,[]);assert.equal(data.allowed,true);assert.equal(calls[0].args.initializeMissing,true);assert.equal(calls.filter(c=>c.command==='public_market_request').length,1,'one offline attempt, no paid fallback');assert.ok(calls.slice(1).filter(c=>c.command==='ordinary_security_overview').every(c=>c.args.initializeMissing!==true),'partial-save recovery remains readonly');}
 finally{await act(async()=>root.unmount());host.remove();delete browser.__TAURI_INTERNALS__;delete globalThis.isTauri;}
});
