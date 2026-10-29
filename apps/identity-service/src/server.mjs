import { createServer } from 'node:http';
import { createIdentityService } from './service.mjs';
import { preparePrivateRoot } from './runtime.mjs';
import { resolveLaunchContext } from './launch-context.mjs';
async function start(){
const {port,instance}=resolveLaunchContext();
const base=`http://127.0.0.1:${port}`;
let service;
if(!instance)service=await createIdentityService(preparePrivateRoot(),base);
const server=createServer(async(req,res)=>{
  if(req.headers.host!==`127.0.0.1:${port}`){res.writeHead(403);res.end();return;}
  if(!service){res.writeHead(503);res.end();return;}
  if(instance && req.method==='GET' && req.url==='/health'){
    res.writeHead(200,{'Content-Type':'application/json'});
    res.end(JSON.stringify({service:'nanfeng-local-identity',protocol:1,candidateInstance:instance,pid:process.pid}));return;
  }
  try {
    let size=0;const chunks=[];
    for await(const chunk of req){size+=chunk.length;if(size>8192){res.writeHead(413);res.end();return;}chunks.push(chunk);}
    const response=await service.handle(new Request(base+req.url,{method:req.method,headers:req.headers,
      body:['GET','HEAD'].includes(req.method)?undefined:Buffer.concat(chunks)}));
    res.writeHead(response.status,Object.fromEntries(response.headers));res.end(Buffer.from(await response.arrayBuffer()));
  }catch{res.writeHead(503,{'Content-Type':'application/json'});res.end('{"code":"SERVICE_FAILURE"}');}
});
server.requestTimeout=10000;server.headersTimeout=10000;
if(instance){
  // Bind before mkdir/ACL/database side effects; a race fails without adopting a service.
  await new Promise((resolve,reject)=>{server.once('error',reject);server.listen(port,'127.0.0.1',resolve);});
  try{service=await createIdentityService(preparePrivateRoot(),base);}catch(error){server.close();throw error;}
}else {
  try{await new Promise((resolve,reject)=>{server.once('error',reject);server.listen(port,'127.0.0.1',resolve);});}
  catch(error){await service.close();throw error;}
  console.log(`Local identity service ready on loopback port ${port}; no public deployment.`);
}
let shuttingDown=false;
function shutdown(){
  if(shuttingDown)return;
  shuttingDown=true;
  server.close(async()=>{await service.close();process.exit(0);});
}
for(const signal of ['SIGINT','SIGTERM'])process.on(signal,shutdown);
if(process.env.NANFENG_IDENTITY_MANAGED==='1'){
  process.stdin.on('end',shutdown);
  process.stdin.resume();
}
}
start().catch(()=>{
  process.stderr.write('IDENTITY_SERVICE_STARTUP_FAILED\n');
  process.exitCode=1;
});
