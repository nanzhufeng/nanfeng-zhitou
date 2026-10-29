import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const window=new Window({url:'http://synthetic-checkpoint.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {useEconomicPendingCheckpoint}=await server.ssrLoadModule('/src/EconomicPendingCheckpoint.ts');
after(async()=>{await server.close();await window.happyDOM.close()});
for(const [kind,source_type,boundary] of [['fee','Other Fees','internal'],['payment_in_lieu','Payment In Lieu Of Dividends','internal'],['interest','Broker Interest Received','internal'],['capital_flow','Deposits/Withdrawals','external'],['transfer','Internal Transfers','internal']]){
 test(kind+' encrypted pending cold restore preserves original token and blocks other kinds',async()=>{
  const owner='1'.repeat(32),source='2'.repeat(64);
  const record={stable_id:'3'.repeat(64),account:'U_SYN',external_id:'SYN',identity_basis:'external_id',occurrence:1,source_type,date_time_text:'20260909;120000',money:{amount:'-1.25',currency:'USD'},conid:kind==='payment_in_lieu'?'123':null,symbol:kind==='payment_in_lieu'?'SYN':null,description:'synthetic'};
  const pending={owner,source,preview:{token:'4'.repeat(32),before_cash:'1000',projected_cash:'998.75',provenance:{raw_id:'5'.repeat(64),raw_sha256:'6'.repeat(64),parser_version:'test',kind,record,mapping:{account:'7'.repeat(32),offset_minutes:0,boundary,security:kind==='payment_in_lieu'?{symbol:'SYN',currency:'USD'}:null,evidence:'explicit synthetic source and boundary'},effective_ms:1788955200000}}};
  let response={owner,revision:3,pending};const calls=[],client={scope:'synthetic',economicRequest:async op=>{calls.push(op);return response}};
  let api;function Host(){api=useEconomicPendingCheckpoint(client,owner,true);return h('p',null,api.ready?'ready':api.notice)}
  const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
  try{
   await act(async()=>{root.render(h(Host));await new Promise(r=>setTimeout(r,0))});
   assert.equal(api.ready,true,'supported pending must be ready for read-only recovery');
   assert.deepEqual(api.pending,pending);
   const other={...pending,preview:{...pending.preview,token:'8'.repeat(32),provenance:{...pending.preview.provenance,kind:kind==='fee'?'interest':'fee'}}};
   await act(async()=>{await assert.rejects(api.write(other,pending),/不能覆盖/)});assert.equal(calls.filter(x=>x.action==='save_economic_pending').length,0);
   await act(async()=>{await api.reload()});assert.deepEqual(api.pending,pending);assert.equal(api.ready,true);
   if(['interest','capital_flow','transfer'].includes(kind)){
    const changes=[p=>({...p,owner:'9'.repeat(32)}),p=>({...p,source:'invalid'}),p=>({...p,preview:{...p.preview,extra:true}}),p=>({...p,preview:{...p.preview,provenance:{...p.preview.provenance,record:{...record,source_type:'Other Fees'}}}}),p=>({...p,preview:{...p.preview,provenance:{...p.preview.provenance,mapping:{...p.preview.provenance.mapping,account:''}}}}),p=>({...p,preview:{...p.preview,provenance:{...p.preview.provenance,record:{...record,money:{...record.money,currency:''}}}}}),p=>({...p,preview:{...p.preview,provenance:{...p.preview.provenance,mapping:{...p.preview.provenance.mapping,boundary:'uncertain'}}}})];
    for(const change of changes){response={owner,revision:3,pending:change(pending)};await act(async()=>{await assert.rejects(api.reload())});assert.deepEqual(api.pending,pending)}
   }
  }finally{await act(async()=>root.unmount());c.remove()}
 });
}
