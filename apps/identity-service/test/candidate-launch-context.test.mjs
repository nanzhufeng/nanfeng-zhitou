import {test} from 'node:test';
import assert from 'node:assert/strict';
import {mkdtempSync,mkdirSync,writeFileSync,existsSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {resolveLaunchContext} from '../src/launch-context.mjs';
import {createServer} from 'node:net';
import {spawn} from 'node:child_process';
import {fileURLToPath} from 'node:url';
test('ordinary defaults are preserved and malformed candidates never fall back or create directories',()=>{
  assert.deepEqual(resolveLaunchContext({}),{port:17365,instance:null});
  const parent=mkdtempSync(join(tmpdir(),'nanfeng-candidate-node-contract-'));
  const root=join(parent,'identity-service-v1');
  const env={NANFENG_IDENTITY_MANAGED:'1',NANFENG_IDENTITY_SERVICE_ROOT:root,NANFENG_IDENTITY_RUNTIME_PORT:'17366',NANFENG_IDENTITY_CANDIDATE_INSTANCE:'01234567-89ab-cdef-0123-456789abcdef'};
  for(const bad of [{NANFENG_IDENTITY_RUNTIME_PORT:'17365'},{NANFENG_IDENTITY_RUNTIME_PORT:'invalid'},{NANFENG_IDENTITY_CANDIDATE_INSTANCE:'bad'},{NANFENG_IDENTITY_MANAGED:'0'},{NANFENG_IDENTITY_SERVICE_ROOT:'relative'}])assert.throws(()=>resolveLaunchContext({...env,...bad}));
  assert.throws(()=>resolveLaunchContext(env));assert.equal(existsSync(root),false);
  writeFileSync(join(parent,'candidate-runtime-v1.json'),JSON.stringify({schema:1,profile:'ordinary-candidate',port:17366,root:parent}));
  assert.deepEqual(resolveLaunchContext(env),{port:17366,instance:env.NANFENG_IDENTITY_CANDIDATE_INSTANCE});
  assert.equal(existsSync(root),false);
});
test('a candidate losing the loopback bind race exits before service directory or database creation',async()=>{
  const listener=createServer();await new Promise(resolve=>listener.listen(0,'127.0.0.1',resolve));
  const port=listener.address().port;
  const parent=mkdtempSync(join(tmpdir(),'nanfeng-candidate-bind-contract-'));
  const root=join(parent,'identity-service-v1');
  writeFileSync(join(parent,'candidate-runtime-v1.json'),JSON.stringify({schema:1,profile:'ordinary-candidate',port,root:parent}));
  try {
    const child=spawn(process.execPath,['--max-old-space-size=2048',fileURLToPath(new URL('../src/server.mjs',import.meta.url))],{windowsHide:true,stdio:'ignore',env:{...process.env,NANFENG_IDENTITY_MANAGED:'1',NANFENG_IDENTITY_SERVICE_ROOT:root,NANFENG_IDENTITY_RUNTIME_PORT:String(port),NANFENG_IDENTITY_CANDIDATE_INSTANCE:'01234567-89ab-cdef-0123-456789abcdef'}});
    const exit=await new Promise((resolve,reject)=>{const timeout=setTimeout(()=>{child.kill();reject(new Error('candidate bind rejection timed out'));},10000);child.once('error',reject);child.once('exit',code=>{clearTimeout(timeout);resolve(code);});});
    assert.notEqual(exit,0);assert.equal(existsSync(root),false);
  }finally{await new Promise(resolve=>listener.close(resolve));}
});
