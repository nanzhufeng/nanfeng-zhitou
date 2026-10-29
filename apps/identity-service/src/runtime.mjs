import { mkdirSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { isAbsolute, resolve } from 'node:path';
export const serviceRoot=fileURLToPath(new URL('../../../.runtime/identity-service-v1/',import.meta.url));
export function resolvePrivateRoot(env=process.env) {
  const configured=env.NANFENG_IDENTITY_SERVICE_ROOT;
  if(configured===undefined)return serviceRoot;
  if(typeof configured!=='string'||!isAbsolute(configured))throw new Error('Identity service root must be an absolute path');
  return resolve(configured);
}
export function preparePrivateRoot() {
  const root=resolvePrivateRoot();
  mkdirSync(root,{recursive:true,mode:0o700});
  if(process.platform==='win32') {
    const output=execFileSync('whoami',['/user','/fo','csv','/nh'],{encoding:'utf8',windowsHide:true});
    const sid=output.match(/S-1-5-[0-9-]+/)?.[0];if(!sid)throw new Error('Cannot resolve local account');
    execFileSync('icacls',[root,'/inheritance:r','/grant:r',`*${sid}:(OI)(CI)F`,'*S-1-5-18:(OI)(CI)F'],{stdio:'ignore',windowsHide:true});
  }
  return root;
}
