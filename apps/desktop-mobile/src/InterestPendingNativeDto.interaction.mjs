import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {readFileSync} from 'node:fs';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const dto=JSON.parse(readFileSync(process.env.NF_INTEREST_NATIVE_DTO,'utf8'));
assert.match(dto.source_layer,/actual public Runtime wire/);
const window=new Window({url:'http://synthetic-checkpoint.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','Event','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {useEconomicPendingCheckpoint}=await server.ssrLoadModule('/src/EconomicPendingCheckpoint.ts');
after(async()=>{await server.close();await window.happyDOM.close()});
test('original shared reader accepts both historical actual Native Interest pending DTOs for read-only recovery',async()=>{
 assert.equal(dto.cases.length,2);
 for(const value of dto.cases){
  const receipt=value.pending_checkpoint,owner=receipt.owner,calls=[];
  const client={scope:'actual-interest-dto',economicRequest:async op=>{calls.push(op);assert.equal(op.action,'read_economic_pending');return receipt}};
  let api;function Host(){api=useEconomicPendingCheckpoint(client,owner,true);return h('p',null,api.ready?'ready':api.notice)}
  const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
  try{await act(async()=>{root.render(h(Host));await new Promise(r=>setTimeout(r,0))});assert.equal(api.ready,true);assert.deepEqual(api.pending,receipt.pending);assert.equal(api.pending.preview.provenance.kind,'interest');assert.equal(api.pending.preview.provenance.mapping.boundary,'internal');assert.deepEqual(calls,[{action:'read_economic_pending'}]);}
  finally{await act(async()=>root.unmount());c.remove()}
 }
});
