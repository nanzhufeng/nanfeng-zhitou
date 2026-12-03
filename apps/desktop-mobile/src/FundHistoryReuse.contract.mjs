import assert from 'node:assert/strict';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
try{
 const {readFundSnapshots,sha256,snapshotLabel}=await server.ssrLoadModule('/src/fundSnapshotStore.ts');
 let owner='owner-one',originalReads=0,disabled=false,omit=false,tamper=false;
 const originals=[];
 async function append(i){const snapshot={version:'fund-assets-screenshot-v1',channel:'合成历史渠道',asOf:'2026-10-10',unchanged:true,total:'100.00',sources:[{name:'synthetic-only',sha256:'a'.repeat(64)}],rows:[{code:'000001',name:'合成基金',amount:'100.00',navDate:'2026-10-10'}]};const raw=new TextEncoder().encode(JSON.stringify(snapshot));originals.push({id:'original-'+i,scope:{account_reference:'account',owner:'owner-one'},document:Array.from(raw),document_sha256:await sha256(raw),collected_ms:i});}
 for(let i=0;i<140;i++)await append(i);
 const request=async op=>{
  if(op.action==='fund_view')return{fund_view:{accounts:[{account:{id:'account',label:'合成历史渠道',owner},profile:{id:'profile',enabled:!disabled}}]}};
  if(op.action==='fund_originals'){const rows=(omit?originals.slice(1):originals).slice(op.offset,op.offset+50);return{fund_originals:{rows:rows.map(r=>({id:r.id,sha256:tamper&&r.id==='original-0'?'f'.repeat(64):r.document_sha256,label:snapshotLabel+'合成历史渠道',collected_ms:r.collected_ms})),next_offset:op.offset+50<(omit?originals.length-1:originals.length)?op.offset+50:null}};}
  if(op.action==='fund_original_candidate'){originalReads++;return{fund_account_original:originals.find(r=>r.id===op.original_id)}};
  throw Error('unexpected '+op.action);
 };
 let all=await readFundSnapshots(request);assert.equal(all.length,140,'full history exceeds native bootstrap count and remains complete');assert.equal(originalReads,140);
 originalReads=0;all=await readFundSnapshots(request,all);assert.equal(all.length,140);assert.equal(originalReads,0,'unchanged cryptographically verified immutable originals must not cross IPC again');
 await append(140);originalReads=0;all=await readFundSnapshots(request,all);assert.equal(all.length,141);assert.equal(originalReads,1,'only the new original requires full readback');
 all[0].snapshot.rows[0].amount='99.00';originalReads=0;all=await readFundSnapshots(request,all);assert.equal(all[0].snapshot.rows[0].amount,'100.00');assert.equal(originalReads,1,'mutated prior data is not trusted');
 originalReads=0;const copied=structuredClone(all);await readFundSnapshots(request,copied);assert.equal(originalReads,141,'unverified copies cannot seed the verified-original reuse');
 omit=true;await assert.rejects(()=>readFundSnapshots(request,all),/未完整读取/);omit=false;
 tamper=true;await assert.rejects(()=>readFundSnapshots(request,all),/不一致/);tamper=false;
 owner='another-owner';originalReads=0;await assert.rejects(()=>readFundSnapshots(request,all),/账户或指纹不一致/);assert.equal(originalReads,1,'a changed account owner must revalidate the source');owner='owner-one';
 disabled=true;assert.deepEqual(await readFundSnapshots(request,all),[],'explicitly disabled accounts are removed');
 console.log('PASS complete 140+ original history, unchanged/new/mutated/unverified data, missing/hash/owner/disabled boundaries');
}finally{await server.close()}
