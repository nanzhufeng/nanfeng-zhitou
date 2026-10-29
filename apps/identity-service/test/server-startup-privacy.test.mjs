import {test} from 'node:test';
import assert from 'node:assert/strict';
import {spawn} from 'node:child_process';
import {createServer} from 'node:net';
import {mkdirSync,writeFileSync,readFileSync,existsSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {fileURLToPath} from 'node:url';
import {randomBytes,randomUUID,createHash} from 'node:crypto';
import {setTimeout as pause} from 'node:timers/promises';
import {createIdentityService} from '../src/service.mjs';

const baseDir=resolve(fileURLToPath(new URL('../../../.runtime/',import.meta.url)));
const round=process.env.NANFENG_STARTUP_TEST_ROUND;
assert.match(round??'',/^(red|native|packaged)\d{2}$/);
const parent=join(baseDir,`g16-service-startup-fixtures-${round}`);
mkdirSync(parent,{recursive:false});
const serverPath=process.env.NANFENG_STARTUP_TEST_SERVER??fileURLToPath(new URL('../src/server.mjs',import.meta.url));
const record={round,serverPath,syntheticFixtures:true,calls:[],processes:[],fullFinancialIpcVerified:false,productionRustPanicVerified:false};
const secrets=[];
const hash=b=>createHash('sha256').update(b).digest('hex');
const save=()=>writeFileSync(join(baseDir,`g16-service-startup-${round}.json`),JSON.stringify(record,null,2));
async function freePort(){const s=createServer();await new Promise(r=>s.listen(0,'127.0.0.1',r));const port=s.address().port;await new Promise(r=>s.close(r));assert.notEqual(port,17365);return port;}
function child(root,port,candidate){
  const env={...process.env,NANFENG_IDENTITY_MANAGED:'1',NANFENG_IDENTITY_SERVICE_ROOT:root,NANFENG_IDENTITY_PROBE_PORT:String(port)};
  delete env.NANFENG_IDENTITY_RUNTIME_PORT;delete env.NANFENG_IDENTITY_CANDIDATE_INSTANCE;
  if(candidate){env.NANFENG_IDENTITY_RUNTIME_PORT=String(port);env.NANFENG_IDENTITY_CANDIDATE_INSTANCE=candidate;}
  const p=spawn(process.execPath,['--max-old-space-size=2048',serverPath],{env,windowsHide:true,stdio:['pipe','pipe','pipe']});
  const r={pid:p.pid,stdout:'',stderr:'',exit:null,signal:null};record.processes.push(r);
  p.stdout.on('data',b=>r.stdout+=b);p.stderr.on('data',b=>r.stderr+=b);
  const done=new Promise((resolve,reject)=>{p.once('error',reject);p.once('close',(code,signal)=>{r.exit=code;r.signal=signal;resolve(r);});});
  return {p,r,done};
}
async function exitWithin(c){let timer;try{return await Promise.race([c.done,new Promise((_,reject)=>{timer=setTimeout(()=>{c.p.kill();reject(new Error('Service child did not exit within bound'));},10000);})]);}finally{clearTimeout(timer);}}
async function stop(c){if(c.r.exit!==null)return;c.p.stdin.end();await exitWithin(c);}
async function call(port,path,body,token){
  const headers={Origin:`http://127.0.0.1:${port}`,'x-nanfeng-native':'1','Content-Type':'application/json'};
  if(token)headers.Authorization='Bearer '+token;
  const r=await fetch(`http://127.0.0.1:${port}${path}`,{method:body===undefined?'GET':'POST',headers,body:body===undefined?undefined:JSON.stringify(body),signal:AbortSignal.timeout(2000)});
  const value=await r.json();record.calls.push({path,status:r.status,value: value.token?{...value,token:'[synthetic token omitted]'}:value});
  if(value.token)secrets.push(value.token);
  return {status:r.status,value};
}
async function ready(c,port){for(let i=0;i<80;i++){assert.equal(c.r.exit,null,'Service exited before readiness');try{const h=await call(port,'/health');if(h.status===200)return h;}catch{}await pause(100);}assert.fail('Service readiness did not complete');}
function cleanLogs(){for(const p of record.processes){for(const secret of secrets)assert.equal((p.stdout+p.stderr).includes(secret),false,'Synthetic credential leaked to service logs');assert.equal((p.stdout+p.stderr).includes('synthetic-private-worker'),false,'Private root leaked to service logs');}}

test('real service child authenticates, isolates, revokes, restarts and rejects private startup failures safely',{timeout:45000},async()=>{
  const root=join(parent,'normal','identity-service-v1');const port=await freePort();
  const seed=await createIdentityService(root,`http://127.0.0.1:${port}`);
  let a,b;try{a=await seed.issueInvite('startup_alice@example.test','startup_alice');b=await seed.issueInvite('startup_bob@example.test','startup_bob');}finally{await seed.close();}
  const password=randomBytes(24).toString('base64url');secrets.push(password,a,b);
  const secretBefore=hash(readFileSync(join(root,'service-secret')));
  let c=child(root,port);
  try{
    assert.deepEqual((await ready(c,port)).value,{service:'nanfeng-local-identity',protocol:1});
    assert.deepEqual((await call(port,'/activate',{invite:a,password})).value,{activated:true});
    assert.deepEqual((await call(port,'/activate',{invite:b,password})).value,{activated:true});
    assert.equal((await call(port,'/activate',{invite:a,password})).value.code,'INVITE_INVALID');
    const alice=(await call(port,'/login',{identifier:'startup_alice',password,device_label:'synthetic-private-worker-device'})).value;
    const bob=(await call(port,'/login',{identifier:'startup_bob',password,device_label:'synthetic-private-worker-device'})).value;
    assert.ok(alice.token && bob.token);assert.notEqual(alice.user_id,bob.user_id);
    assert.equal((await call(port,'/session',{},alice.token)).value.user_id,alice.user_id);
    assert.equal((await call(port,'/revoke',{device_id:alice.device_id},bob.token)).value.code,'DEVICE_NOT_FOUND');
    assert.equal((await call(port,'/login',{identifier:'startup_alice',password:'invalid-synthetic-password',device_label:'synthetic-private-worker-device'})).value.code,'INVALID_CREDENTIALS');
    assert.equal((await call(port,'/session',{},alice.token)).status,200);
    await stop(c);assert.equal(c.r.exit,0);c=child(root,port);await ready(c,port);
    const reopened=(await call(port,'/session',{},alice.token)).value;
    for(const key of ['authority','user_id','username','email','device_id','device_label','expires_ms'])assert.equal(reopened[key],alice[key]);
    assert.deepEqual((await call(port,'/revoke',{device_id:bob.device_id},bob.token)).value,{revoked:true});
    assert.equal((await call(port,'/session',{},bob.token)).value.code,'DEVICE_REVOKED');
    assert.deepEqual((await call(port,'/logout',{},alice.token)).value,{signed_out:true});
    assert.equal((await call(port,'/session',{},alice.token)).value.code,'SESSION_INVALID');
  }finally{await stop(c);save();}
  assert.equal(c.r.exit,0);assert.equal(hash(readFileSync(join(root,'service-secret'))),secretBefore);
  cleanLogs();record.normalAuthenticatedServiceChainPassed=true;save();

  const privateParent=join(parent,'synthetic-private-worker-C-private-token-account');mkdirSync(privateParent);
  const badRoot=join(privateParent,'identity-service-v1');const original=Buffer.from('synthetic-private-worker-token-account-original');writeFileSync(badRoot,original,{flag:'wx'});
  const failed=child(badRoot,await freePort());await exitWithin(failed);
  assert.notEqual(failed.r.exit,0);assert.deepEqual(readFileSync(badRoot),original);
  record.badRootOriginalPreserved=true;save();

  const listener=createServer();await new Promise(r=>listener.listen(0,'127.0.0.1',r));
  const occupiedPort=listener.address().port;const candidateParent=join(privateParent,'candidate');mkdirSync(candidateParent);
  const candidateRoot=join(candidateParent,'identity-service-v1');
  const marker=Buffer.from(JSON.stringify({schema:1,profile:'ordinary-candidate',port:occupiedPort,root:candidateParent}));
  writeFileSync(join(candidateParent,'candidate-runtime-v1.json'),marker,{flag:'wx'});
  let rejected;
  try{rejected=child(candidateRoot,occupiedPort,randomUUID());await exitWithin(rejected);assert.notEqual(rejected.r.exit,0);assert.equal(existsSync(candidateRoot),false);assert.deepEqual(readFileSync(join(candidateParent,'candidate-runtime-v1.json')),marker);}
  finally{await new Promise(r=>listener.close(r));save();}
  record.bindRaceHasNoIdentityDirectory=true;
  c=child(root,port);try{await ready(c,port);assert.equal((await call(port,'/login',{identifier:'startup_alice',password,device_label:'synthetic-private-worker-recovery'})).status,200);}finally{await stop(c);save();}
  assert.equal(c.r.exit,0);assert.equal(hash(readFileSync(join(root,'service-secret'))),secretBefore);
  record.normalRecoveryAfterFailuresPassed=true;save();
  for(const failure of [failed,rejected]){assert.equal(failure.r.stderr.trim(),'IDENTITY_SERVICE_STARTUP_FAILED');assert.equal(failure.r.stdout,'');}
  cleanLogs();record.startupPrivacyPassed=true;record.allChildrenExited=record.processes.every(r=>r.exit!==null);save();
});
