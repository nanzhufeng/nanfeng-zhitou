import { isAbsolute, resolve, dirname, basename } from 'node:path';
import { readFileSync, lstatSync } from 'node:fs';

// Native is the sole owner; a managed candidate never falls back to defaults.
export function resolveLaunchContext(env=process.env) {
  const raw=env.NANFENG_IDENTITY_RUNTIME_PORT;
  const instance=env.NANFENG_IDENTITY_CANDIDATE_INSTANCE;
  if(raw!==undefined || instance!==undefined) {
    if(env.NANFENG_IDENTITY_MANAGED!=='1' || !/^\d+$/.test(raw??'') || !/^[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}$/.test(instance??'')) throw new Error('Invalid managed candidate context');
    const port=Number(raw),root=env.NANFENG_IDENTITY_SERVICE_ROOT;
    if(!Number.isInteger(port)||port<1024||port>65535||port===17365||!root||!isAbsolute(root)||basename(root)!=='identity-service-v1') throw new Error('Invalid candidate root or port');
    const parent=dirname(resolve(root));
    const file=resolve(parent,'candidate-runtime-v1.json');
    const stat=lstatSync(file);if(!stat.isFile()||stat.isSymbolicLink()||stat.size>4096)throw new Error('Invalid candidate marker');
    const marker=JSON.parse(readFileSync(file,'utf8'));
    const normalized=path=>resolve(path).replace(/^\\\\\?\\/,'').toLowerCase();
    if(marker.schema!==1||marker.profile!=='ordinary-candidate'||marker.port!==port||normalized(marker.root)!==normalized(parent))throw new Error('Candidate ownership mismatch');
    return {port,instance};
  }
  const probePort=Number(env.NANFENG_IDENTITY_PROBE_PORT);
  return {port:Number.isInteger(probePort)&&probePort>=1024&&probePort<=65535?probePort:17365,instance:null};
}
