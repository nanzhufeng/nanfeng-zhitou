import {test} from 'node:test';
import assert from 'node:assert/strict';
import {spawn,spawnSync} from 'node:child_process';
import {mkdirSync,mkdtempSync,existsSync,readdirSync,readFileSync,statSync,writeFileSync} from 'node:fs';
import {join,dirname,resolve} from 'node:path';
import {createHash} from 'node:crypto';
import {createServer} from 'node:net';
import {createMultistateUi} from './ordinary-multistate-ui.mjs';
import {createOrdinaryResearchContext,runOrdinaryResearch,verifyOrdinaryResearchReopened} from './ordinary-research-journey.mjs';
import {runOrdinaryJournal,verifyOrdinaryJournalReopened} from './ordinary-journal-journey.mjs';
import {runOrdinaryValuation,verifyOrdinaryValuationReopened} from './ordinary-valuation-journey.mjs';
import {runOrdinaryOpportunity,verifyOrdinaryOpportunityReopened} from './ordinary-opportunity-journey.mjs';
import {runOrdinaryMarket,verifyOrdinaryMarketReopened} from './ordinary-market-journey.mjs';
import {runOrdinaryDraft,verifyOrdinaryDraftReopened} from './ordinary-draft-journey.mjs';
import {runOrdinarySourceDraft,verifyOrdinarySourceDraftReopened} from './ordinary-source-draft-journey.mjs';
import {runOrdinaryJournalDraft,verifyOrdinaryJournalDraftReopened} from './ordinary-journal-draft-journey.mjs';
import {runOrdinaryFinancialDraft,verifyOrdinaryFinancialDraftReopened} from './ordinary-financial-draft-journey.mjs';
import {runOrdinaryMeetingDraft,verifyOrdinaryMeetingDraftReopened} from './ordinary-meeting-draft-journey.mjs';
import {runOrdinaryMarketDraftGap,verifyOrdinaryMarketDraftGapReopened} from './ordinary-market-draft-gap.mjs';
import {runOrdinaryMarketDraftFixed,verifyOrdinaryMarketDraftFixedReopened} from './ordinary-market-draft-fixed.mjs';

const sleep=ms=>new Promise(resolve=>setTimeout(resolve,ms));
const ps=script=>{
  const result=spawnSync('C:/Program Files/PowerShell/7/pwsh.exe',['-NoProfile','-NonInteractive','-Command',`[Console]::OutputEncoding=[Text.UTF8Encoding]::new(); ${script}`],{windowsHide:true,encoding:'utf8',timeout:15000});
  assert.equal(result.status,0,result.stderr);return result.stdout.trim()?JSON.parse(result.stdout):null;
};
async function freePort(){const server=createServer();await new Promise(resolve=>server.listen(0,'127.0.0.1',resolve));const port=server.address().port;await new Promise(resolve=>server.close(resolve));return port;}
async function health(port){try{const response=await fetch(`http://127.0.0.1:${port}/health`,{signal:AbortSignal.timeout(500)});return response.ok?await response.json():null;}catch{return null;}}
function snapshot(defaultRoot){
  const rows=[];
  const walk=dir=>{if(!existsSync(dir))return;for(const entry of readdirSync(dir,{withFileTypes:true})){const path=join(dir,entry.name);assert.equal(entry.isSymbolicLink(),false);if(entry.isDirectory())walk(path);else{const stat=statSync(path);rows.push([path,stat.size,stat.mtimeMs]);}}};
  for(const name of ['identity-client-v1','identity-finance-v1','identity-service-v1','diagnostics-v1','isolated-ledger-v1'])walk(join(defaultRoot,name));
  return {count:rows.length,digest:createHash('sha256').update(JSON.stringify(rows.sort())).digest('hex')};
}
async function connectPage(port,child){
  let target;
  for(let attempt=0;attempt<100;attempt++){
    assert.equal(child.exitCode,null,'candidate exited before WebView readiness');
    try{const response=await fetch(`http://127.0.0.1:${port}/json/list`,{signal:AbortSignal.timeout(400)});target=(await response.json()).find(x=>x.type==='page'&&x.webSocketDebuggerUrl);if(target)break;}catch{}
    await sleep(100);
  }
  assert.ok(target,'candidate WebView page must exist');
  const socket=new WebSocket(target.webSocketDebuggerUrl);await new Promise((resolve,reject)=>{socket.addEventListener('open',resolve,{once:true});socket.addEventListener('error',reject,{once:true});});
  let sequence=0;
  const command=(method,params)=>new Promise((resolve,reject)=>{
    const id=++sequence;
    const timer=setTimeout(()=>{socket.removeEventListener('message',onMessage);reject(new Error('candidate page evaluation timed out'));},10000);
    const onMessage=event=>{const message=JSON.parse(event.data);if(message.id!==id)return;clearTimeout(timer);socket.removeEventListener('message',onMessage);if(message.error||message.result?.exceptionDetails)reject(new Error('candidate public page evaluation failed: '+(message.result?.exceptionDetails?.exception?.description??message.result?.exceptionDetails?.text??message.error?.message??'unknown').split('\n')[0]));else resolve(message.result?.result?.value);};
    socket.addEventListener('message',onMessage);socket.send(JSON.stringify({id,method,params}));
  });
  return {close:()=>socket.close(),evaluate:expression=>command('Runtime.evaluate',{expression,returnByValue:true,awaitPromise:true}),key:async key=>{
    assert.ok(['Tab','Enter'].includes(key));const code=key==='Tab'?9:13;
    await command('Input.dispatchKeyEvent',{type:'rawKeyDown',key,code:key,windowsVirtualKeyCode:code});
    // Chromium's native summary activation uses keypress; rawKeyDown alone
    // supplies no Enter character. Tab remains a non-character key.
    if(key==='Enter')await command('Input.dispatchKeyEvent',{type:'char',key,code:key,windowsVirtualKeyCode:code,text:'\r',unmodifiedText:'\r'});
    await command('Input.dispatchKeyEvent',{type:'keyUp',key,code:key,windowsVirtualKeyCode:code});
  }};
}
async function waitFor(page,expression){for(let attempt=0;attempt<120;attempt++){if(await page.evaluate(expression))return;await sleep(100);}const state=await page.evaluate(`({guest:!!document.querySelector('.is-guest'),alert:document.querySelector('[role="alert"]')?.textContent,ready:document.querySelector('.identity-service-status strong')?.textContent})`);throw new Error(`candidate UI readiness failed: ${expression}; ${JSON.stringify(state)}`);}
async function fill(page,selector,value){assert.equal(await page.evaluate(`(()=>{const input=document.querySelector(${JSON.stringify(selector)});if(!input)return false;Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(input,${JSON.stringify(value)});input.dispatchEvent(new Event('input',{bubbles:true}));return true;})()`),true);}
async function closeNormally(child,page){
  page?.close();ps(`$p=Get-Process -Id ${child.pid}; if(-not $p.CloseMainWindow()){throw 'candidate close failed'}; $true | ConvertTo-Json`);
  for(let i=0;i<100&&child.exitCode===null;i++)await sleep(100);assert.equal(child.exitCode,0);
}

test('ordinary non-probe candidate owns independent data/WebView/service and normal invited identity survives close and login',async()=>{
  const exe=resolve(process.env.NANFENG_NATIVE_EXE??'');assert.ok(process.env.NANFENG_NATIVE_EXE&&existsSync(exe));
  // CWD is explicitly supplied by the project test command; do not infer URL Unicode paths.
  const releaseReceipt=process.env.NANFENG_RELEASE_RECEIPT?JSON.parse(readFileSync(resolve(process.env.NANFENG_RELEASE_RECEIPT),'utf8').replace(/^\uFEFF/,'')):null;
  const packageReceipt=process.env.NANFENG_PACKAGE_RECEIPT?JSON.parse(readFileSync(resolve(process.env.NANFENG_PACKAGE_RECEIPT),'utf8').replace(/^\uFEFF/,'')):null;
  if(releaseReceipt){
    assert.equal(releaseReceipt.schema,2);
    if(packageReceipt){
      assert.equal(packageReceipt.kind,'unsigned-local-windows-nsis');assert.equal(packageReceipt.source_sha256,releaseReceipt.sha256);assert.equal(packageReceipt.resources_sha256,releaseReceipt.resources_sha256);
      assert.equal(packageReceipt.sha256.toLowerCase(),createHash('sha256').update(readFileSync(packageReceipt.installer)).digest('hex'));
      assert.equal(exe,join(dirname(dirname(dirname(packageReceipt.installer))),'nanfeng-zhitou-app.exe'));
    }else{assert.equal(resolve(releaseReceipt.executable),exe);assert.equal(releaseReceipt.sha256.toLowerCase(),createHash('sha256').update(readFileSync(exe)).digest('hex'));}
    assert.ok(exe.endsWith('release\\nanfeng-zhitou-app.exe')||exe.endsWith('release/nanfeng-zhitou-app.exe'));
  }
  const resourceRoot=packageReceipt?join(dirname(exe),'runtime-resources'):releaseReceipt?releaseReceipt.resources:join(dirname(exe),'runtime-resources');
  const evidence=resolve(process.env.NANFENG_NATIVE_RECEIPT??'.runtime/g06-ordinary-candidate-native-receipt.json');
  const resumeRoot=process.env.NANFENG_NATIVE_SESSION_ROOT;
  if(resumeRoot)assert.ok(resolve(resumeRoot).startsWith(resolve('.runtime/g06-candidate-native-'))&&resolve(resumeRoot).endsWith('data'),'resume only an explicit controlled synthetic candidate');
  const parent=resumeRoot?dirname(resolve(resumeRoot)):mkdtempSync(resolve('.runtime/g06-candidate-native-'));const root=join(parent,'data');
  const port=resumeRoot?JSON.parse(readFileSync(join(root,'candidate-runtime-v1.json'),'utf8')).port:await freePort(),debugPort=await freePort();
  const formal=ps(`[Environment]::GetFolderPath('LocalApplicationData') | ConvertTo-Json`);
  const defaultRoot=join(formal,'com.nanzhufeng.zhitou.poc');const before=snapshot(defaultRoot);
  const protectedBefore=ps(`$p=Get-Process -Id 129372 -ErrorAction SilentlyContinue; $listener=Get-NetTCPConnection -LocalPort 17365 -State Listen -ErrorAction SilentlyContinue; & {if($p){@{id=$p.Id; title=$p.MainWindowTitle; responding=$p.Responding; sha=(Get-FileHash -LiteralPath $p.Path).Hash; listener=$listener.OwningProcess}}else{@{id=$null; listener=$listener.OwningProcess; observedAbsent=$true}}} | ConvertTo-Json -Compress`);
  if(protectedBefore.id!==null){assert.equal(protectedBefore.listener,2244);assert.equal(protectedBefore.responding,true)}else assert.equal(protectedBefore.listener,null);
  const env={...process.env,NODE_OPTIONS:'--max-old-space-size=2048',WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:`--remote-debugging-port=${debugPort}`};
  for(const key of ['NANFENG_FOUNDATION_PROBE_ROOT','NANFENG_IDENTITY_PROBE_PORT','WEBVIEW2_USER_DATA_FOLDER','NANFENG_IDENTITY_RUNTIME_PORT','NANFENG_IDENTITY_CANDIDATE_INSTANCE'])delete env[key];
  let child,page,firstProfile,capabilities,nodePid,moduleLabels,sessionJourney=null,readSessionModel,multistateUi,researchJourney=null,journalJourney=null,valuationJourney=null,opportunityJourney=null,marketJourney=null;
  let draftJourney=null;
  let sourceDraftJourney=null;
  let journalDraftJourney=null;
  let financialDraftJourney=null;
  let meetingDraftJourney=null;
  let marketDraftGap=null;
  let marketDraftFixed=null;
  const windows=[];
  const rejected=[];
  const rejectLaunch=(args,label)=>{
    const result=spawnSync(exe,args,{cwd:dirname(exe),env,windowsHide:true,stdio:'ignore',timeout:10000});
    assert.equal(result.status,2,`unsafe candidate must exit before window: ${label}`);rejected.push(label);
  };
  const launch=()=>spawn(exe,['--candidate-root',root,'--candidate-port',String(port)],{cwd:dirname(exe),env,stdio:'ignore',windowsHide:true});
  const openSettings=async()=>{
    await waitFor(page,`!!document.querySelector('button[aria-label="设置"]')`);
    await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
    await waitFor(page,`!!document.querySelector('input[placeholder="name@example.com"]')&&!document.querySelector('.identity-auth-main fieldset')?.disabled`);
  };
  const syntheticPasswordPath=join(root,'identity-service-v1','g03-synthetic-password.txt');
  let loginPassword=process.env.NANFENG_NATIVE_SYNTHETIC_PASSWORD??(resumeRoot&&existsSync(syntheticPasswordPath)?readFileSync(syntheticPasswordPath,'utf8'):'SyntheticCandidatePass-2026!');
  const login=async(identifier='ordinary-candidate@example.test',password=loginPassword)=>{
    await fill(page,'input[placeholder="name@example.com"]',identifier);await fill(page,'input[placeholder="输入密码"]',password);
    await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
    await waitFor(page,`!!document.querySelector('.investment-workspace:not(.is-guest)')`);
    return page.evaluate(`window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'boot'}}).then(x=>x.profile)`);
  };
  try{
    rejectLaunch(['--candidate-root','relative','--candidate-port',String(port)],'relative-root');
    rejectLaunch(['--candidate-root',root,'--candidate-port','17365'],'formal-port');
    const unknown=join(parent,`unowned-${debugPort}`);mkdirSync(unknown);
    rejectLaunch(['--candidate-root',unknown,'--candidate-port',String(port)],'existing-unowned-root');assert.deepEqual(readdirSync(unknown),[]);
    rejectLaunch(['--candidate-root',join(defaultRoot,'candidate-rejected'),'--candidate-port',String(port)],'formal-root-overlap');assert.equal(existsSync(join(defaultRoot,'candidate-rejected')),false);
    child=launch();page=await connectPage(debugPort,child);
    await waitFor(page,`typeof window.__TAURI_INTERNALS__?.invoke === 'function' && !!document.querySelector('.investment-workspace')`);
    capabilities=await page.evaluate(`window.__TAURI_INTERNALS__.invoke('build_capabilities')`);
    assert.equal(capabilities.foundationProbe,false);assert.equal(capabilities.identity,true);assert.equal(capabilities.ledger,true);
    const head=spawnSync('git',['rev-parse','HEAD'],{cwd:resolve('.'),windowsHide:true,encoding:'utf8'});assert.equal(head.status,0);assert.equal(capabilities.gitCommit,head.stdout.trim());assert.equal(capabilities.sourceState,'dirty');
    await waitFor(page,`!!document.querySelector('.investment-workspace.is-guest')`);
    moduleLabels=await page.evaluate(`Array.from(new Set([...document.querySelectorAll('.investment-nav button,button[aria-label="设置"]')].map(x=>x.getAttribute('aria-label')||x.textContent.trim())))`);
    assert.deepEqual(moduleLabels,['首页','投资终端','基金中心','组合','市场观察台','公司研究','估值','机会观察','投资日志与会议','提醒中心','设置']);
    rejectLaunch(['--candidate-root',root,'--candidate-port',String(port)],'duplicate-root-owner');
    if(env.NANFENG_NATIVE_MULTISTATE_UI==='1'){
      assert.ok(resumeRoot,'multistate UI reuses the existing synthetic owner');
      multistateUi=createMultistateUi({page,pid:child.pid,ps,wait:expression=>waitFor(page,expression),fill:(selector,value)=>fill(page,selector,value)});
      await multistateUi.guest();
    }
    await openSettings();
    const service=await health(port);assert.equal(service.service,'nanfeng-local-identity');assert.ok(service.candidateInstance);nodePid=service.pid;
    const process=ps(`$p=Get-Process -Id ${child.pid}; $n=Get-Process -Id ${nodePid}; $c=Get-CimInstance Win32_Process -Filter "ProcessId=${nodePid}"; @{title=$p.MainWindowTitle; responding=$p.Responding; nodeWindow=$n.MainWindowHandle.ToInt64(); parent=$c.ParentProcessId; listener=(Get-NetTCPConnection -LocalPort ${port} -State Listen).OwningProcess} | ConvertTo-Json -Compress`);
    assert.equal(process.title,'南枫智投 · 普通候选');assert.equal(process.responding,true);assert.equal(process.nodeWindow,0);assert.equal(process.parent,child.pid);assert.equal(process.listener,nodePid);
    const nodePath=ps(`(Get-Process -Id ${nodePid}).Path | ConvertTo-Json`);assert.equal(nodePath.toLowerCase(),join(resourceRoot,'identity-service','node.exe').toLowerCase());process.executable=exe;process.identityExecutable=nodePath;windows.push(process);
    const webviews=ps(`@(Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" | Where-Object {$_.CommandLine -like '*g06-candidate-native-*'} | Select-Object ProcessId,ParentProcessId,CommandLine) | ConvertTo-Json -Compress`);
    const browser=(Array.isArray(webviews)?webviews:[webviews]).find(x=>x?.ParentProcessId===child.pid&&x.CommandLine.includes('--user-data-dir='));
    assert.ok(browser&&browser.CommandLine.includes(join(root,'webview')),'actual WebView process must use explicit candidate data directory');
    assert.ok(existsSync(join(root,'webview')));assert.ok(existsSync(join(root,'identity-client-v1','sessions')));assert.ok(existsSync(join(root,'identity-finance-v1')));
    const invite=spawnSync(join(resourceRoot,'identity-service','node.exe'),['--max-old-space-size=2048',join(resourceRoot,'identity-service','src','invite.mjs'),'ordinary-candidate@example.test','ordinary_candidate'],{windowsHide:true,stdio:'ignore',env:{...env,NANFENG_IDENTITY_SERVICE_ROOT:join(root,'identity-service-v1')},timeout:15000});assert.equal(invite.status,0);
    const invitationFile=readdirSync(join(root,'identity-service-v1')).find(x=>/^invite-[0-9a-f]+\.txt$/.test(x));assert.ok(invitationFile);
    const invitation=readFileSync(join(root,'identity-service-v1',invitationFile),'utf8').trim();
    if(!resumeRoot){
    await page.evaluate(`[...document.querySelectorAll('button')].find(x=>x.textContent.includes('我有邀请'))?.click()`);
    await waitFor(page,`!!document.querySelector('input[placeholder="输入一次性邀请码"]')`);
    await fill(page,'input[placeholder="输入一次性邀请码"]',invitation);await fill(page,'input[placeholder="12–128 位密码"]','SyntheticCandidatePass-2026!');
    await page.evaluate(`document.querySelector('.identity-auth-main form')?.requestSubmit()`);
    await waitFor(page,`document.body.innerText.includes('邀请已激活，请用邮箱或用户名登录。')`);
    await page.evaluate(`[...document.querySelectorAll('button')].find(x=>x.textContent.includes('返回登录'))?.click()`);await openSettings();
    }
    firstProfile=await login();assert.ok(firstProfile);assert.equal(firstProfile.username,'ordinary_candidate');
    if(env.NANFENG_NATIVE_MULTISTATE_UI==='1'||env.NANFENG_NATIVE_SESSION_JOURNEY==='1'||env.NANFENG_NATIVE_RESET_JOURNEY==='1'||env.NANFENG_NATIVE_SWITCH_JOURNEY==='1'||env.NANFENG_NATIVE_SERVER_REVOKE_JOURNEY==='1'){
      if(!resumeRoot){
      await page.evaluate(`document.querySelector('button[aria-label="投资终端"]').click()`);
      await waitFor(page,`!![...document.querySelectorAll('button')].find(x=>x.textContent==='首次使用：明确创建身份账本'&&!x.disabled)`);
      await page.evaluate(`[...document.querySelectorAll('button')].find(x=>x.textContent==='首次使用：明确创建身份账本').click()`);
      await waitFor(page,`!![...document.querySelectorAll('button')].find(x=>x.textContent==='新建账户'&&!x.disabled)`);
      await page.evaluate(`[...document.querySelectorAll('button')].find(x=>x.textContent==='新建账户').click()`);
      await waitFor(page,`!!document.querySelector('.ledger-form input[maxlength="40"]')&&!document.querySelector('.ledger-form')?.closest('fieldset').disabled`);
      await fill(page,'.ledger-form input[maxlength="40"]','G03 synthetic owned account');
      await fill(page,'.ledger-form input[inputmode="decimal"]','1234.56');
      await fill(page,'.ledger-form input[type="datetime-local"]','2026-09-01T12:00');
      await fill(page,'.ledger-form input[maxlength="100"]','G03 synthetic opening source');
      await page.evaluate(`document.querySelector('.ledger-form').closest('form').requestSubmit()`);
      await waitFor(page,`!!document.querySelector('.ledger-preview .review-check input')`);
      await page.evaluate(`document.querySelector('.ledger-preview .review-check input').click()`);
      await waitFor(page,`!![...document.querySelectorAll('.ledger-preview button')].find(x=>x.textContent==='确认写入'&&!x.disabled)`);
      await page.evaluate(`[...document.querySelectorAll('.ledger-preview button')].find(x=>x.textContent==='确认写入').click()`);
      await waitFor(page,`!document.querySelector('.ledger-preview') && document.body.innerText.includes('G03 synthetic owned account')`);
      }
      const readOwnModel=async()=>{
        const state=await page.evaluate(`window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'boot'}})`);
        assert.equal(state.profile.user_id,firstProfile.user_id);assert.ok(state.access_id);
        const ownerKey=firstProfile.authority+'-'+firstProfile.user_id;
        const inventory=await page.evaluate(`window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'finance',key:${JSON.stringify(ownerKey)},access_id:${JSON.stringify(state.access_id)},operation:{action:'accounts'}}})`);
        assert.equal(inventory.error,null);assert.equal(inventory.finance.accounts.length,1);
        const account=inventory.finance.accounts[0];assert.equal(account.label,'G03 synthetic owned account');
        const read=await page.evaluate(`window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'finance',key:${JSON.stringify(ownerKey)},access_id:${JSON.stringify(state.access_id)},operation:{action:'read',account:${JSON.stringify(account.id)}}}})`);
        assert.equal(read.error,null);assert.ok(read.finance.unlocked);assert.equal(read.profile.user_id,firstProfile.user_id);
        assert.equal(read.finance.snapshot.account.opening,'1234.56');assert.equal(read.finance.snapshot.account.evidence,'G03 synthetic opening source');assert.equal(read.finance.snapshot.view.cash,'1234.56');
        // Only the projection's observation time follows the wall clock. All
        // persisted account/source/event and computed financial fields stay exact.
        const {as_of_ms,...snapshot}=read.finance.snapshot;assert.ok(Number.isSafeInteger(as_of_ms));
        const model={location:read.finance.location,accounts:read.finance.accounts,securities:read.finance.securities,files:read.finance.files,snapshot};
        return {owner:state.profile.user_id,grant:state.access_id,mode:state.mode,model};
      };
      readSessionModel=readOwnModel;
      const initial=await readOwnModel();assert.equal(initial.mode,'online');
      if(env.NANFENG_NATIVE_MULTISTATE_UI==='1'){
        const ui=await multistateUi.signedIn();await openSettings();await login();
        const recovered=await readOwnModel();assert.deepEqual(recovered.model,initial.model);
        await page.evaluate(`document.querySelector('button[aria-label="投资终端"]').click()`);
        await waitFor(page,`document.body.innerText.includes('G03 synthetic owned account')`);
        assert.equal(await page.evaluate(`[...document.querySelectorAll('input')].some(x=>x.value.includes('G07 ordinary multistate unsaved draft'))`),false);
        sessionJourney={multistateUi:ui,sameOwnerModel:true,draftClearedOnRelogin:true,modelSha256:createHash('sha256').update(JSON.stringify(initial.model)).digest('hex'),owner:firstProfile.user_id,location:initial.model.location};
      }else if(env.NANFENG_NATIVE_SERVER_REVOKE_JOURNEY==='1'){
        assert.ok(resumeRoot,'server revoke journey must reuse the existing synthetic owner ledger');
        await page.evaluate(`document.querySelector('button[aria-label="投资终端"]').click()`);
        await waitFor(page,`!![...document.querySelectorAll('button')].find(x=>x.textContent==='新建账户'&&!x.disabled)`);
        await page.evaluate(`[...document.querySelectorAll('button')].find(x=>x.textContent==='新建账户').click()`);
        await waitFor(page,`!!document.querySelector('.ledger-form input[maxlength="40"]')`);
        const draftMarker='G03 server revoked private draft';
        await fill(page,'.ledger-form input[maxlength="40"]',draftMarker);
        await fill(page,'.ledger-form input[maxlength="100"]',draftMarker+' source');
        await page.evaluate(`document.querySelector('button[aria-label="设置"]').click()`);
        await waitFor(page,`!![...document.querySelectorAll('button')].find(x=>x.textContent==='检查在线会话'&&!x.disabled)`);
        const call=async(path,body,token)=>fetch(`http://127.0.0.1:${port}${path}`,{method:'POST',headers:{'Content-Type':'application/json',Origin:`http://127.0.0.1:${port}`,'x-nanfeng-native':'1',...(token?{Authorization:'Bearer '+token}:{})},body:JSON.stringify(body),signal:AbortSignal.timeout(10000)});
        const independentLogin=await call('/login',{identifier:firstProfile.email,password:loginPassword,device_label:'G03 independent server revoke session'});
        assert.equal(independentLogin.status,200);const independent=await independentLogin.json();assert.equal(independent.user_id,firstProfile.user_id);assert.notEqual(independent.device_id,firstProfile.device_id);
        const live=await call('/session',{},independent.token);assert.equal(live.status,200);
        const revoked=await call('/revoke',{device_id:firstProfile.device_id},independent.token);assert.equal(revoked.status,200);
        await page.evaluate(`[...document.querySelectorAll('button')].find(x=>x.textContent==='检查在线会话').click()`);
        await waitFor(page,`!!document.querySelector('.investment-workspace.is-guest')`);
        assert.equal(await page.evaluate(`!!document.querySelector('.workspace-ledger')`),false);
        const locked=await page.evaluate(`window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'boot'}})`);
        assert.equal(locked.profile,null);assert.equal(locked.access_id,'');assert.equal(locked.finance,null);
        const saved=locked.profiles.find(x=>x.profile.user_id===firstProfile.user_id);assert.ok(saved);assert.equal(saved.offline_allowed,false);
        const denied=await page.evaluate(`window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'finance',key:${JSON.stringify(firstProfile.authority+'-'+firstProfile.user_id)},access_id:${JSON.stringify(initial.grant)},operation:{action:'accounts'}}})`);
        assert.equal(denied.error,'IDENTITY_MISMATCH');assert.equal(denied.finance,null);
        await openSettings();
        const firstRow=await page.evaluate(`Array.from(document.querySelectorAll('.identity-profile-row')).find(x=>x.querySelector('strong')?.textContent===${JSON.stringify(firstProfile.username)})?.querySelector('button')?.disabled`);
        assert.equal(firstRow,true);
        await login();const restored=await readOwnModel();assert.notEqual(restored.grant,initial.grant);assert.deepEqual(restored.model,initial.model);
        await page.evaluate(`document.querySelector('button[aria-label="投资终端"]').click()`);
        await waitFor(page,`document.body.innerText.includes('G03 synthetic owned account')`);
        const inputValues=await page.evaluate(`Array.from(document.querySelectorAll('input')).map(x=>x.value)`);assert.ok(inputValues.every(x=>!x.includes(draftMarker)));
        assert.equal(await page.evaluate(`document.body.innerText.includes(${JSON.stringify(draftMarker)})`),false);
        const independentLogout=await call('/logout',{},independent.token);assert.equal(independentLogout.status,200);
        sessionJourney={serverRevokeThroughIndependentPublicSession:true,independentSessionDifferentDevice:true,normalGuiOnlineCheck:true,nativeLocked:true,privateViewUnloaded:true,knownOwnerOfflineDenied:true,staleFinanceGrantDenied:true,draftAbsentOnRecovery:true,newPasswordFixtureReadback:true,normalLoginRecovery:true,renewedGrant:true,sameOwnerModel:true,modelSha256:createHash('sha256').update(JSON.stringify(initial.model)).digest('hex'),owner:firstProfile.user_id,location:initial.model.location};
      }else if(env.NANFENG_NATIVE_SWITCH_JOURNEY==='1'){
        assert.ok(resumeRoot,'switch journey must reuse the existing synthetic owner ledger');
        const secondEmail='ordinary-second@example.test',secondUsername='ordinary_second';
        const secondPassword='SyntheticSecondCandidate-2026!';
        const secondMarker=join(root,'identity-service-v1','g03-second-synthetic-identity.json');
        const secondLabel='G03 second owned account',secondSource='G03 second opening source';
        const firstDraft='G03 first private unsaved draft',secondDraft='G03 second private unsaved draft';
        const logout=async(draft)=>{
          await page.evaluate(`document.querySelector('button[aria-label="设置"]').click()`);
          await waitFor(page,`!![...document.querySelectorAll('button')].find(x=>x.textContent==='注销当前身份'&&!x.disabled)`);
          await page.evaluate(`[...document.querySelectorAll('button')].find(x=>x.textContent==='注销当前身份').click()`);
          if(draft){
            await waitFor(page,`!!document.querySelector('.workspace-logout-confirm')`);
            await page.evaluate(`[...document.querySelectorAll('.workspace-logout-confirm button')].find(x=>x.textContent==='仍要注销并丢弃未保存输入').click()`);
          }
          await waitFor(page,`!!document.querySelector('.investment-workspace.is-guest')`);
          assert.equal(await page.evaluate(`!!document.querySelector('.workspace-ledger')`),false);
          const locked=await page.evaluate(`window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'boot'}})`);
          assert.equal(locked.profile,null);assert.equal(locked.access_id,'');assert.equal(locked.finance,null);
          await openSettings();
        };
        const deniedGrant=async(profile,grant)=>{
          const rejected=await page.evaluate(`window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'finance',key:${JSON.stringify(profile.authority+'-'+profile.user_id)},access_id:${JSON.stringify(grant)},operation:{action:'accounts'}}})`);
          assert.equal(rejected.error,'IDENTITY_MISMATCH');assert.equal(rejected.finance,null);
        };
        const draft=async(marker)=>{
          await page.evaluate(`document.querySelector('button[aria-label="投资终端"]').click()`);
          await waitFor(page,`!![...document.querySelectorAll('button')].find(x=>x.textContent==='新建账户'&&!x.disabled)`);
          await page.evaluate(`[...document.querySelectorAll('button')].find(x=>x.textContent==='新建账户').click()`);
          await waitFor(page,`!!document.querySelector('.ledger-form input[maxlength="40"]')`);
          await fill(page,'.ledger-form input[maxlength="40"]',marker);
          await fill(page,'.ledger-form input[maxlength="100"]',marker+' source');
          await page.evaluate(`document.querySelector('button[aria-label="市场观察台"]').click()`);
          await page.evaluate(`document.querySelector('button[aria-label="投资终端"]').click()`);
          await waitFor(page,`document.querySelector('.ledger-form input[maxlength="40"]')?.value===${JSON.stringify(marker)}`);
        };
        const absentDraft=async(marker)=>{
          const values=await page.evaluate(`Array.from(document.querySelectorAll('input')).map(x=>x.value)`);
          assert.ok(values.every(x=>!x.includes(marker)),'another owner or logout must not restore the prior draft');
          assert.equal(await page.evaluate(`document.body.innerText.includes(${JSON.stringify(marker)})`),false);
        };
        await draft(firstDraft);await logout(true);await absentDraft(firstDraft);await deniedGrant(firstProfile,initial.grant);
        const secondWasExisting=existsSync(secondMarker);
        if(!secondWasExisting){
          const serviceRoot=join(root,'identity-service-v1');const beforeInvites=new Set(readdirSync(serviceRoot));
          const secondInvite=spawnSync(join(resourceRoot,'identity-service','node.exe'),['--max-old-space-size=2048',join(resourceRoot,'identity-service','src','invite.mjs'),secondEmail,secondUsername],{windowsHide:true,stdio:'ignore',env:{...env,NANFENG_IDENTITY_SERVICE_ROOT:serviceRoot},timeout:15000});assert.equal(secondInvite.status,0);
          const inviteFiles=readdirSync(serviceRoot).filter(x=>/^invite-[0-9a-f]+\.txt$/.test(x)&&!beforeInvites.has(x));assert.equal(inviteFiles.length,1);
          const token=readFileSync(join(serviceRoot,inviteFiles[0]),'utf8').trim();
          await page.evaluate(`[...document.querySelectorAll('button')].find(x=>x.textContent.includes('我有邀请')).click()`);
          await waitFor(page,`!!document.querySelector('input[placeholder="输入一次性邀请码"]')`);
          await fill(page,'input[placeholder="输入一次性邀请码"]',token);await fill(page,'input[placeholder="12–128 位密码"]',secondPassword);
          await page.evaluate(`document.querySelector('.identity-auth-main form').requestSubmit()`);
          await waitFor(page,`document.body.innerText.includes('邀请已激活，请用邮箱或用户名登录。')`);
          writeFileSync(secondMarker,JSON.stringify({email:secondEmail,username:secondUsername}),{mode:0o600,flag:'wx'});
          await page.evaluate(`[...document.querySelectorAll('button')].find(x=>x.textContent.includes('返回登录')).click()`);await openSettings();
        }
        const second=await login(secondEmail,secondPassword);assert.equal(second.username,secondUsername);assert.notEqual(second.user_id,firstProfile.user_id);
        await absentDraft(firstDraft);
        await page.evaluate(`document.querySelector('button[aria-label="投资终端"]').click()`);
        await waitFor(page,`!!document.querySelector('.workspace-ledger')`);
        const secondState=await page.evaluate(`window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'boot'}})`);
        const secondKey=second.authority+'-'+second.user_id;
        const finance=async(operation)=>page.evaluate(`window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'finance',key:${JSON.stringify(secondKey)},access_id:${JSON.stringify(secondState.access_id)},operation:${JSON.stringify(operation)}}})`);
        const inventory=await finance({action:'accounts'});assert.equal(inventory.error,null);
        assert.ok(inventory.finance.accounts.every(x=>x.label!=='G03 synthetic owned account'));
        if(inventory.finance.accounts.length===0){
          const create=await page.evaluate(`!![...document.querySelectorAll('button')].find(x=>x.textContent==='首次使用：明确创建身份账本'&&!x.disabled)`);
          if(create){await page.evaluate(`[...document.querySelectorAll('button')].find(x=>x.textContent==='首次使用：明确创建身份账本').click()`);}
          await waitFor(page,`!![...document.querySelectorAll('button')].find(x=>x.textContent==='新建账户'&&!x.disabled)`);
          await page.evaluate(`[...document.querySelectorAll('button')].find(x=>x.textContent==='新建账户').click()`);
          await waitFor(page,`!!document.querySelector('.ledger-form input[maxlength="40"]')`);
          await fill(page,'.ledger-form input[maxlength="40"]',secondLabel);await fill(page,'.ledger-form input[inputmode="decimal"]','987.65');
          await fill(page,'.ledger-form input[type="datetime-local"]','2026-09-02T12:00');await fill(page,'.ledger-form input[maxlength="100"]',secondSource);
          await page.evaluate(`document.querySelector('.ledger-form').closest('form').requestSubmit()`);
          await waitFor(page,`!!document.querySelector('.ledger-preview .review-check input')`);
          await page.evaluate(`document.querySelector('.ledger-preview .review-check input').click()`);
          await waitFor(page,`!![...document.querySelectorAll('.ledger-preview button')].find(x=>x.textContent==='确认写入'&&!x.disabled)`);
          await page.evaluate(`[...document.querySelectorAll('.ledger-preview button')].find(x=>x.textContent==='确认写入').click()`);
          await waitFor(page,`!document.querySelector('.ledger-preview')&&document.body.innerText.includes(${JSON.stringify(secondLabel)})`);
        }
        const secondInventory=await finance({action:'accounts'});assert.equal(secondInventory.error,null);assert.equal(secondInventory.finance.accounts.length,1);
        const account=secondInventory.finance.accounts[0];assert.equal(account.label,secondLabel);assert.notEqual(account.id,initial.model.accounts[0].id);
        const read=await finance({action:'read',account:account.id});assert.equal(read.error,null);assert.equal(read.profile.user_id,second.user_id);
        assert.equal(read.finance.snapshot.account.opening,'987.65');assert.equal(read.finance.snapshot.account.evidence,secondSource);assert.equal(read.finance.snapshot.view.cash,'987.65');
        assert.notEqual(read.finance.location,initial.model.location);
        const {as_of_ms,...secondSnapshot}=read.finance.snapshot;assert.ok(Number.isSafeInteger(as_of_ms));
        const secondModel={location:read.finance.location,accounts:read.finance.accounts,securities:read.finance.securities,files:read.finance.files,snapshot:secondSnapshot};
        assert.equal(await page.evaluate(`document.body.innerText.includes('G03 synthetic owned account')||document.body.innerText.includes('G03 synthetic opening source')`),false);
        await draft(secondDraft);await logout(true);await absentDraft(secondDraft);await deniedGrant(second,secondState.access_id);
        await login();const returned=await readOwnModel();assert.notEqual(returned.grant,initial.grant);assert.deepEqual(returned.model,initial.model);
        await page.evaluate(`document.querySelector('button[aria-label="投资终端"]').click()`);
        await waitFor(page,`document.body.innerText.includes('G03 synthetic owned account')`);
        await absentDraft(firstDraft);await absentDraft(secondDraft);
        assert.equal(await page.evaluate(`document.body.innerText.includes(${JSON.stringify(secondLabel)})||document.body.innerText.includes(${JSON.stringify(secondSource)})`),false);
        sessionJourney={normalGuiDifferentIdentity:true,firstOwner:firstProfile.user_id,secondOwner:second.user_id,secondActivation:!secondWasExisting,secondExistingIdentityReused:secondWasExisting,secondModelSha256:createHash('sha256').update(JSON.stringify(secondModel)).digest('hex'),secondLocation:secondModel.location,firstDraftNavigationPreserved:true,secondDraftNavigationPreserved:true,explicitDraftDiscard:true,oldGrantsDenied:true,distinctOwnerAccountAndLocation:true,ledgerViewCacheIsolated:true,bothDraftsAbsentOnReturn:true,sameOwnerModel:true,modelSha256:createHash('sha256').update(JSON.stringify(initial.model)).digest('hex'),owner:firstProfile.user_id,location:initial.model.location};
      }else if(env.NANFENG_NATIVE_RESET_JOURNEY==='1'){
        // A second normal public login supplies an independently live old session.
        // No session rows, credentials or finance files are injected or edited.
        const call=async(path,body,token)=>fetch(`http://127.0.0.1:${port}${path}`,{method:'POST',headers:{'Content-Type':'application/json',Origin:`http://127.0.0.1:${port}`,'x-nanfeng-native':'1',...(token?{Authorization:'Bearer '+token}:{})},body:JSON.stringify(body),signal:AbortSignal.timeout(10000)});
        const oldLogin=await call('/login',{identifier:firstProfile.email,password:loginPassword,device_label:'G03 reset independent old session'});
        assert.equal(oldLogin.status,200);const oldSession=await oldLogin.json();assert.equal(oldSession.user_id,firstProfile.user_id);
        assert.equal((await call('/session',{},oldSession.token)).status,200);
        await page.evaluate(`document.querySelector('button[aria-label="设置"]').click()`);
        await waitFor(page,`!![...document.querySelectorAll('button')].find(x=>x.textContent==='注销当前身份'&&!x.disabled)`);
        await page.evaluate(`[...document.querySelectorAll('button')].find(x=>x.textContent==='注销当前身份').click()`);
        await waitFor(page,`!!document.querySelector('.investment-workspace.is-guest')`);
        await openSettings();
        const locked=await page.evaluate(`window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'boot'}})`);
        assert.equal(locked.profile,null);assert.equal(locked.access_id,'');assert.equal(locked.finance,null);
        assert.ok(locked.profiles.every(x=>!x.offline_allowed));
        const serviceRoot=join(root,'identity-service-v1');const priorMaterials=new Set(readdirSync(serviceRoot));
        await page.evaluate(`[...document.querySelectorAll('.identity-details')].find(x=>x.querySelector('summary')?.textContent.includes('密码恢复')).open=true`);
        await fill(page,'.identity-details-body input[type="email"]',firstProfile.email);
        await waitFor(page,`!![...document.querySelectorAll('button')].find(x=>x.textContent==='请求恢复材料'&&!x.disabled)`);
        await page.evaluate(`[...document.querySelectorAll('button')].find(x=>x.textContent==='请求恢复材料').click()`);
        await waitFor(page,`document.querySelector('.identity-live-status')?.textContent.includes('恢复材料已投递')`);
        const materialFiles=readdirSync(serviceRoot).filter(x=>/^reset-[0-9a-f]+\.json$/.test(x)&&!priorMaterials.has(x));assert.equal(materialFiles.length,1);
        const material=JSON.parse(readFileSync(join(serviceRoot,materialFiles[0]),'utf8'));assert.equal(material.email,firstProfile.email);
        const replacement='SyntheticReset-'+Date.now()+'!';
        const submitReset=async()=>{
          await fill(page,'.identity-details-body input[autocomplete="off"]',material.token);
          await fill(page,'.identity-details-body input[autocomplete="new-password"]',replacement);
          await page.evaluate(`document.querySelector('.identity-details-body input[autocomplete="new-password"]').closest('form').requestSubmit()`);
        };
        await submitReset();
        await waitFor(page,`document.querySelector('.identity-live-status')?.textContent.includes('密码已重置')`);
        // Retain the updated synthetic fixture immediately, including failed
        // later assertions, so a rerun never re-creates or resets this ledger.
        writeFileSync(join(serviceRoot,'g03-synthetic-password.txt'),replacement,{mode:0o600});
        assert.equal(await page.evaluate(`document.querySelector('.identity-details-body input[autocomplete="off"]').value`),'');
        assert.equal(await page.evaluate(`document.querySelector('.identity-details-body input[autocomplete="new-password"]').value`),'');
        const revoked=await call('/session',{},oldSession.token);assert.equal(revoked.status,401);assert.equal((await revoked.json()).code,'SESSION_INVALID');
        const stale=await page.evaluate(`window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'finance',key:${JSON.stringify(firstProfile.authority+'-'+firstProfile.user_id)},access_id:${JSON.stringify(initial.grant)},operation:{action:'accounts'}}})`);
        assert.ok(stale.error);assert.equal(stale.profile,null);assert.equal(stale.finance,null);
        await submitReset();await waitFor(page,`document.querySelector('.identity-error')?.textContent.includes('恢复材料无效')`);
        await fill(page,'input[placeholder="name@example.com"]',firstProfile.email);await fill(page,'input[placeholder="输入密码"]',loginPassword);
        await page.evaluate(`document.querySelector('.identity-auth-main form').requestSubmit()`);
        await waitFor(page,`document.querySelector('.identity-error')?.textContent.includes('密码不正确')`);
        assert.equal(await page.evaluate(`!!document.querySelector('.investment-workspace.is-guest')`),true);
        loginPassword=replacement;
        await login();const recovered=await readOwnModel();assert.notEqual(recovered.grant,initial.grant);assert.deepEqual(recovered.model,initial.model);
        sessionJourney={normalGuiPasswordReset:true,protectedLocalMaterial:true,resetInputsCleared:true,independentOldSessionInvalid:true,staleFinanceGrantDenied:true,resetMaterialReplayDenied:true,oldPasswordDenied:true,logoutOfflineDenied:true,newPasswordNormalLogin:true,renewedGrant:true,sameOwnerModel:true,modelSha256:createHash('sha256').update(JSON.stringify(initial.model)).digest('hex'),owner:firstProfile.user_id,location:initial.model.location};
      }else{
      await page.evaluate(`document.querySelector('button[aria-label="设置"]').click()`);
      await waitFor(page,`!![...document.querySelectorAll('button')].find(x=>x.textContent==='检查在线会话'&&!x.disabled)`);
      await sleep(300);
      // Establish the settings page before failing its owned child; navigation
      // itself performs protected reads and would exercise a different pathway.
      ps(`$c=Get-CimInstance Win32_Process -Filter "ProcessId=${nodePid}"; if($c.ParentProcessId -ne ${child.pid}){throw 'not owned'}; Stop-Process -Id ${nodePid}; $true | ConvertTo-Json`);
      await page.evaluate(`[...document.querySelectorAll('button')].find(x=>x.textContent==='检查在线会话').click()`);
      await waitFor(page,`!!document.querySelector('.investment-workspace.is-guest')`);
      await page.evaluate(`document.querySelector('button[aria-label="设置"]').click()`);
      await waitFor(page,`!!document.querySelector('.identity-profile-row button:not(:disabled)')`);
      const locked=await page.evaluate(`window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'boot'}})`);
      assert.equal(locked.profile,null);assert.equal(locked.access_id,'');assert.equal(locked.finance,null);
      assert.equal(await page.evaluate(`!!document.querySelector('.workspace-ledger')`),false);
      await page.evaluate(`document.querySelector('.identity-profile-row button:not(:disabled)').click()`);
      await waitFor(page,`document.querySelector('[aria-label="当前身份状态"]')?.textContent.includes('离线进入')`);
      const offline=await readOwnModel();assert.equal(offline.mode,'offline');assert.notEqual(offline.grant,initial.grant);assert.deepEqual(offline.model,initial.model);
      for(let i=0;i<100&&!await health(port);i++)await sleep(100);
      assert.ok(await health(port),'owned service must be reachable before requesting online recovery');
      await page.evaluate(`[...document.querySelectorAll('button')].find(x=>x.textContent==='重新验证在线会话').click()`);
      await waitFor(page,`document.querySelector('[aria-label="当前身份状态"]')?.textContent.includes('在线会话 · 已验证')`);
      const renewed=await readOwnModel();assert.equal(renewed.mode,'online');assert.deepEqual(renewed.model,initial.model);
      await page.evaluate(`document.querySelector('button[aria-label="设置"]').click()`);
      await waitFor(page,`!![...document.querySelectorAll('button')].find(x=>x.textContent==='读取设备列表'&&!x.disabled)`);
      await page.evaluate(`[...document.querySelectorAll('button')].find(x=>x.textContent==='读取设备列表').click()`);
      await waitFor(page,`!![...document.querySelectorAll('.device-list>div')].find(x=>x.textContent.includes('当前设备'))?.querySelector('button')`);
      await page.evaluate(`[...document.querySelectorAll('.device-list>div')].find(x=>x.textContent.includes('当前设备')).querySelector('button').click()`);
      await waitFor(page,`!!document.querySelector('.investment-workspace.is-guest')`);
      await page.evaluate(`document.querySelector('button[aria-label="设置"]').click()`);
      const revoked=await page.evaluate(`window.__TAURI_INTERNALS__.invoke('identity_action',{request:{action:'boot'}})`);
      assert.equal(revoked.profile,null);assert.equal(revoked.access_id,'');assert.ok(revoked.profiles.every(x=>!x.offline_allowed));
      assert.equal(await page.evaluate(`!!document.querySelector('.identity-profile-row button:not(:disabled)')`),false);
      await openSettings();await login();const recovered=await readOwnModel();assert.deepEqual(recovered.model,initial.model);
      sessionJourney={realOwnedServiceFailure:true,nativeLock:true,privateViewUnloaded:true,explicitOffline:true,renewedOfflineGrant:true,sameOwnerModel:true,onlineReverified:true,currentDeviceRevoked:true,revokedOfflineDenied:true,passwordLoginRecovery:true,modelSha256:createHash('sha256').update(JSON.stringify(initial.model)).digest('hex'),owner:firstProfile.user_id,location:initial.model.location};
      }
    }
    if(env.NANFENG_NATIVE_RESEARCH_JOURNEY==='1'){
      assert.ok(resumeRoot,'research journey reuses the existing synthetic owner');
      assert.equal(env.NANFENG_NATIVE_G11_PDF_SAMPLE,'cjk');assert.equal(env.NANFENG_NATIVE_G11_PDF_EVIDENCE_PROBE,'1');
      researchJourney=await runOrdinaryResearch(createOrdinaryResearchContext(page,expression=>waitFor(page,expression)));
      writeFileSync(evidence.replace(/\.json$/,'.research-before-close.json'),JSON.stringify(researchJourney,null,2));
    }
    if(env.NANFENG_NATIVE_JOURNAL_JOURNEY==='1'){
      assert.ok(resumeRoot,'journal journey reuses the existing synthetic owner');
      journalJourney=await runOrdinaryJournal(createOrdinaryResearchContext(page,expression=>waitFor(page,expression)));
      writeFileSync(evidence.replace(/\.json$/,'.journal-before-close.json'),JSON.stringify(journalJourney,null,2));
    }
    if(env.NANFENG_NATIVE_VALUATION_JOURNEY==='1'){
      assert.ok(resumeRoot,'valuation journey reuses the existing synthetic owner');
      valuationJourney=await runOrdinaryValuation(createOrdinaryResearchContext(page,expression=>waitFor(page,expression)));
      writeFileSync(evidence.replace(/\.json$/,'.valuation-before-close.json'),JSON.stringify(valuationJourney,null,2));
    }
    if(env.NANFENG_NATIVE_OPPORTUNITY_JOURNEY==='1'){
      assert.ok(resumeRoot,'opportunity journey reuses the existing synthetic owner');
      opportunityJourney=await runOrdinaryOpportunity(createOrdinaryResearchContext(page,expression=>waitFor(page,expression)));
      writeFileSync(evidence.replace(/\.json$/,'.opportunity-before-close.json'),JSON.stringify(opportunityJourney,null,2));
    }
    if(env.NANFENG_NATIVE_MARKET_JOURNEY==='1'){
      assert.ok(resumeRoot,'market journey reuses the existing synthetic owner');
      marketJourney=await runOrdinaryMarket(createOrdinaryResearchContext(page,expression=>waitFor(page,expression)));
      writeFileSync(evidence.replace(/\.json$/,'.market-before-close.json'),JSON.stringify(marketJourney,null,2));
    }
    if(env.NANFENG_NATIVE_DRAFT_JOURNEY==='1'){
      assert.ok(resumeRoot,'draft journey reuses the existing synthetic owner');
      draftJourney=await runOrdinaryDraft(createOrdinaryResearchContext(page,expression=>waitFor(page,expression)),async()=>ps(`$p=Get-Process -Id ${child.pid}; if(-not $p.CloseMainWindow()){throw 'draft close request failed'}; $true|ConvertTo-Json`));
      writeFileSync(evidence.replace(/\.json$/,'.draft-before-close.json'),JSON.stringify(draftJourney,null,2));
      await openSettings();await login();
    }
    if(env.NANFENG_NATIVE_SOURCE_DRAFT_JOURNEY==='1'){
      assert.ok(resumeRoot,'source draft journey reuses the existing synthetic owner');
      sourceDraftJourney=await runOrdinarySourceDraft(createOrdinaryResearchContext(page,expression=>waitFor(page,expression)),async()=>ps(`$p=Get-Process -Id ${child.pid}; if(-not $p.CloseMainWindow()){throw 'source draft close request failed'}; $true|ConvertTo-Json`));
      writeFileSync(evidence.replace(/\.json$/,'.source-draft-before-close.json'),JSON.stringify(sourceDraftJourney,null,2));
    }
    if(env.NANFENG_NATIVE_JOURNAL_DRAFT_JOURNEY==='1'){
      assert.ok(resumeRoot,'journal drafts reuse the existing synthetic owner');
      journalDraftJourney=await runOrdinaryJournalDraft(createOrdinaryResearchContext(page,expression=>waitFor(page,expression)),async()=>ps(`$p=Get-Process -Id ${child.pid}; if(-not $p.CloseMainWindow()){throw 'journal draft close request failed'}; $true|ConvertTo-Json`));
      writeFileSync(evidence.replace(/\.json$/,'.journal-draft-before-close.json'),JSON.stringify(journalDraftJourney,null,2));
    }
    if(env.NANFENG_NATIVE_FINANCIAL_DRAFT_JOURNEY==='1'){
      assert.ok(resumeRoot,'financial drafts reuse the existing synthetic owner');
      financialDraftJourney=await runOrdinaryFinancialDraft(createOrdinaryResearchContext(page,expression=>waitFor(page,expression)),async()=>ps(`$p=Get-Process -Id ${child.pid}; if(-not $p.CloseMainWindow()){throw 'financial draft close request failed'}; $true|ConvertTo-Json`));
      writeFileSync(evidence.replace(/\.json$/,'.financial-draft-before-close.json'),JSON.stringify(financialDraftJourney,null,2));
    }
    if(env.NANFENG_NATIVE_MEETING_DRAFT_JOURNEY==='1'){
      assert.ok(resumeRoot,'meeting drafts reuse the existing synthetic owner');
      meetingDraftJourney=await runOrdinaryMeetingDraft(createOrdinaryResearchContext(page,expression=>waitFor(page,expression)),async()=>ps(`$p=Get-Process -Id ${child.pid}; if(-not $p.CloseMainWindow()){throw 'meeting draft close request failed'}; $true|ConvertTo-Json`));
      writeFileSync(evidence.replace(/\.json$/,'.meeting-draft-before-close.json'),JSON.stringify(meetingDraftJourney,null,2));
    }
    if(env.NANFENG_NATIVE_MARKET_DRAFT_FIXED==='1'){
      assert.ok(resumeRoot,'market drafts reuse the existing synthetic owner');
      marketDraftFixed=await runOrdinaryMarketDraftFixed(createOrdinaryResearchContext(page,expression=>waitFor(page,expression)),async()=>ps(`$p=Get-Process -Id ${child.pid}; if(-not $p.CloseMainWindow()){throw 'market draft close request failed'}; $true|ConvertTo-Json`));
    }
    if(env.NANFENG_NATIVE_MARKET_DRAFT_GAP==='1'){
      assert.ok(resumeRoot,'market draft diagnostic reuses the existing synthetic owner');
      marketDraftGap=await runOrdinaryMarketDraftGap(createOrdinaryResearchContext(page,expression=>waitFor(page,expression)));
    }
    if(!sourceDraftJourney&&!journalDraftJourney&&!financialDraftJourney&&!meetingDraftJourney){
    await page.evaluate(`document.querySelector('button[aria-label="设置"]')?.click()`);
    await waitFor(page,`!![...document.querySelectorAll('button')].find(x=>x.textContent.trim()==='关于')`);
    await page.evaluate(`[...document.querySelectorAll('button')].find(x=>x.textContent.trim()==='关于')?.click()`);
    await waitFor(page,`!!document.querySelector('[aria-label="关于南枫智投"]')`);
    const about=await page.evaluate(`document.querySelector('[aria-label="关于南枫智投"]').innerText`);
    const expectedCommit=/^[0-9a-f]{40}$/i.test(capabilities.gitCommit)?capabilities.gitCommit.slice(0,12):'未嵌入';
    assert.ok(about.includes(`Git Commit：${expectedCommit}`),'about must display the actual compiled source metadata');
    assert.ok(about.includes('含未提交改动；不能仅凭该提交重建本构建。'));
    const diagnostic=await page.evaluate(`window.__TAURI_INTERNALS__.invoke('local_diagnostic_check')`);assert.equal(diagnostic.report.identityService,'ready');assert.equal(diagnostic.report.bundledResources,'present');assert.equal(diagnostic.directory.replace(/^\\\\\?\\/,''),join(root,'diagnostics-v1'));assert.ok(existsSync(join(root,'diagnostics-v1')));
    await closeNormally(child,page);page=null;child=null;
    }else{
      page.close();page=null;
      for(let i=0;i<100&&child.exitCode===null;i++)await sleep(100);
      assert.equal(child.exitCode,0,'explicit dirty draft discard must normally exit');child=null;
    }
    for(let i=0;i<40&&await health(port);i++)await sleep(100);assert.equal(await health(port),null,'owned service must stop on normal close');
    assert.equal(snapshot(defaultRoot).digest,before.digest,'default data must remain unchanged after first close');
    if(financialDraftJourney){financialDraftJourney.reopenPacingMs=45000;await sleep(financialDraftJourney.reopenPacingMs);}
    if(meetingDraftJourney){meetingDraftJourney.reopenPacingMs=45000;await sleep(meetingDraftJourney.reopenPacingMs);}
    child=launch();page=await connectPage(debugPort,child);await openSettings();const secondProfile=await login();
    assert.equal(secondProfile.user_id,firstProfile.user_id);assert.equal(secondProfile.username,firstProfile.username);assert.equal(secondProfile.email,firstProfile.email);
    if(sessionJourney){const reopened=await readSessionModel();assert.equal(createHash('sha256').update(JSON.stringify(reopened.model)).digest('hex'),sessionJourney.modelSha256);sessionJourney.exactModelOnReopen=true;}
    if(researchJourney)await verifyOrdinaryResearchReopened(createOrdinaryResearchContext(page,expression=>waitFor(page,expression)),researchJourney);
    if(journalJourney)await verifyOrdinaryJournalReopened(createOrdinaryResearchContext(page,expression=>waitFor(page,expression)),journalJourney);
    if(valuationJourney)await verifyOrdinaryValuationReopened(createOrdinaryResearchContext(page,expression=>waitFor(page,expression)),valuationJourney);
    if(opportunityJourney)await verifyOrdinaryOpportunityReopened(createOrdinaryResearchContext(page,expression=>waitFor(page,expression)),opportunityJourney);
    if(marketJourney)await verifyOrdinaryMarketReopened(createOrdinaryResearchContext(page,expression=>waitFor(page,expression)),marketJourney);
    if(draftJourney)await verifyOrdinaryDraftReopened(createOrdinaryResearchContext(page,expression=>waitFor(page,expression)),draftJourney);
    if(sourceDraftJourney)await verifyOrdinarySourceDraftReopened(createOrdinaryResearchContext(page,expression=>waitFor(page,expression)),sourceDraftJourney);
    if(journalDraftJourney)await verifyOrdinaryJournalDraftReopened(createOrdinaryResearchContext(page,expression=>waitFor(page,expression)),journalDraftJourney);
    if(financialDraftJourney)await verifyOrdinaryFinancialDraftReopened(createOrdinaryResearchContext(page,expression=>waitFor(page,expression)),financialDraftJourney);
    if(meetingDraftJourney)await verifyOrdinaryMeetingDraftReopened(createOrdinaryResearchContext(page,expression=>waitFor(page,expression)),meetingDraftJourney);
    if(marketDraftFixed)await verifyOrdinaryMarketDraftFixedReopened(createOrdinaryResearchContext(page,expression=>waitFor(page,expression)),marketDraftFixed);
    if(marketDraftGap)await verifyOrdinaryMarketDraftGapReopened(createOrdinaryResearchContext(page,expression=>waitFor(page,expression)),marketDraftGap);
    const secondHealth=await health(port);assert.notEqual(secondHealth.candidateInstance,service.candidateInstance);
    const reopenedWindow=ps(`$p=Get-Process -Id ${child.pid}; $n=Get-Process -Id ${secondHealth.pid}; @{title=$p.MainWindowTitle; responding=$p.Responding; nodeWindow=$n.MainWindowHandle.ToInt64(); listener=(Get-NetTCPConnection -LocalPort ${port} -State Listen).OwningProcess} | ConvertTo-Json -Compress`);assert.equal(reopenedWindow.responding,true);assert.equal(reopenedWindow.title,'南枫智投 · 普通候选');assert.equal(reopenedWindow.nodeWindow,0);assert.equal(reopenedWindow.listener,secondHealth.pid);windows.push(reopenedWindow);
    await closeNormally(child,page);page=null;child=null;
    for(let i=0;i<40&&await health(port);i++)await sleep(100);assert.equal(await health(port),null);
    const after=snapshot(defaultRoot);assert.deepEqual(after,before);
    if(sessionJourney)writeFileSync(evidence.replace(/\.json$/,'.session.json'),JSON.stringify(sessionJourney,null,2));
    if(researchJourney)writeFileSync(evidence.replace(/\.json$/,'.research.json'),JSON.stringify(researchJourney,null,2));
    if(journalJourney)writeFileSync(evidence.replace(/\.json$/,'.journal.json'),JSON.stringify(journalJourney,null,2));
    if(valuationJourney)writeFileSync(evidence.replace(/\.json$/,'.valuation.json'),JSON.stringify(valuationJourney,null,2));
    if(opportunityJourney)writeFileSync(evidence.replace(/\.json$/,'.opportunity.json'),JSON.stringify(opportunityJourney,null,2));
    if(marketJourney)writeFileSync(evidence.replace(/\.json$/,'.market.json'),JSON.stringify(marketJourney,null,2));
    if(draftJourney)writeFileSync(evidence.replace(/\.json$/,'.draft.json'),JSON.stringify(draftJourney,null,2));
    if(sourceDraftJourney)writeFileSync(evidence.replace(/\.json$/,'.source-draft.json'),JSON.stringify(sourceDraftJourney,null,2));
    if(journalDraftJourney)writeFileSync(evidence.replace(/\.json$/,'.journal-draft.json'),JSON.stringify(journalDraftJourney,null,2));
    if(financialDraftJourney)writeFileSync(evidence.replace(/\.json$/,'.financial-draft.json'),JSON.stringify(financialDraftJourney,null,2));
    if(meetingDraftJourney)writeFileSync(evidence.replace(/\.json$/,'.meeting-draft.json'),JSON.stringify(meetingDraftJourney,null,2));
    const protectedAfter=ps(`$p=Get-Process -Id 129372 -ErrorAction SilentlyContinue; $listener=Get-NetTCPConnection -LocalPort 17365 -State Listen -ErrorAction SilentlyContinue; & {if($p){@{id=$p.Id; title=$p.MainWindowTitle; responding=$p.Responding; sha=(Get-FileHash -LiteralPath $p.Path).Hash; listener=$listener.OwningProcess}}else{@{id=$null; listener=$listener.OwningProcess; observedAbsent=$true}}} | ConvertTo-Json -Compress`);assert.deepEqual(protectedAfter,protectedBefore);
    writeFileSync(evidence,JSON.stringify({root,port,debugPort,exe,sha:createHash('sha256').update(readFileSync(exe)).digest('hex'),resourcesSha256:releaseReceipt?.resources_sha256,package:packageReceipt?{installer:packageReceipt.installer,sha:packageReceipt.sha256,sourceSha:packageReceipt.source_sha256,scope:'nsis-build-staged-executable-not-installed'}:null,capabilities,moduleLabels,rejected,windows,webview:{explicitDirectory:join(root,'webview'),verifiedProcess:browser.ProcessId},normalActivation:!resumeRoot,syntheticExistingIdentityReused:Boolean(resumeRoot),normalLogin:true,sameIdentityOnReopen:true,sessionJourney,defaultSnapshot:after,protectedRelease:protectedAfter,serviceStopped:true,probe:false},null,2));
  }finally{
    page?.close();if(child&&child.exitCode===null){try{ps(`$p=Get-Process -Id ${child.pid}; $p.CloseMainWindow() | ConvertTo-Json`);for(let i=0;i<50&&child.exitCode===null;i++)await sleep(100);}finally{if(child.exitCode===null)child.kill();}}
    // Preserve the controlled candidate runtime and its receipt; never clean unknown data.
  }
});
