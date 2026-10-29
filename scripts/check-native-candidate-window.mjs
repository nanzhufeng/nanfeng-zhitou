import assert from 'node:assert/strict';
const port=Number(process.argv[2]);assert.ok(port>=1024&&port<=65535);
let target;
for(let i=0;i<100;i++){
  try{const response=await fetch(`http://127.0.0.1:${port}/json/list`,{signal:AbortSignal.timeout(300)});target=(await response.json()).find(x=>x.type==='page'&&x.webSocketDebuggerUrl);if(target)break;}catch{}
  await new Promise(resolve=>setTimeout(resolve,100));
}
assert.ok(target,'native candidate WebView not ready');
const socket=new WebSocket(target.webSocketDebuggerUrl);
await new Promise((resolve,reject)=>{socket.addEventListener('open',resolve,{once:true});socket.addEventListener('error',reject,{once:true});});
let sequence=0;
function evaluate(expression){return new Promise((resolve,reject)=>{
  const id=++sequence;const timer=setTimeout(()=>{socket.removeEventListener('message',listener);reject(new Error('native candidate page timeout'));},5000);
  const listener=event=>{const message=JSON.parse(event.data);if(message.id!==id)return;clearTimeout(timer);socket.removeEventListener('message',listener);if(message.error||message.result?.exceptionDetails)reject(new Error('native page error'));else resolve(message.result.result.value);};
  socket.addEventListener('message',listener);socket.send(JSON.stringify({id,method:'Runtime.evaluate',params:{expression,returnByValue:true,awaitPromise:true}}));
});}
try{
  let ready=false;
  for(let i=0;i<100;i++){
    ready=await evaluate(`!!document.querySelector('.investment-workspace.is-guest') && !!document.querySelector('button[aria-label="设置"]')`);if(ready)break;await new Promise(resolve=>setTimeout(resolve,100));
  }
  assert.ok(ready,'ordinary guest workspace not ready');
  const labels=await evaluate(`Array.from(new Set([...document.querySelectorAll('.investment-nav button,button[aria-label="设置"]')].map(x=>x.getAttribute('aria-label')||x.textContent.trim())))`);
  assert.deepEqual(labels,['首页','投资终端','基金中心','组合','市场观察台','公司研究','估值','机会观察','投资日志与会议','提醒中心','设置']);
  const capabilities=await evaluate(`window.__TAURI_INTERNALS__.invoke('build_capabilities')`);assert.equal(capabilities.foundationProbe,false);
  const shell=await evaluate(`({background:getComputedStyle(document.querySelector('.investment-workspace')).backgroundColor,active:[...document.querySelectorAll('.investment-nav button')].filter(x=>x.getAttribute('aria-current')==='page'||x.classList.contains('is-active')).map(x=>({label:x.textContent.trim(),background:getComputedStyle(x).backgroundColor,color:getComputedStyle(x).color}))})`);
  // Keep JSON lossless across Windows native stdout code pages.
  console.log(JSON.stringify({labels,capabilities,shell,guest:true}).replace(/[^\x00-\x7F]/g,char=>'\\u'+char.charCodeAt(0).toString(16).padStart(4,'0')));
}finally{socket.close();}
