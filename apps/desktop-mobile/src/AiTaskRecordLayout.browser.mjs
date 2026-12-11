import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {fileURLToPath} from 'node:url';
import {writeFileSync} from 'node:fs';
import {createServer} from 'vite';
import {original} from './AiTaskRecord.fixture.mjs';

const require=createRequire(process.env.NANFENG_TEST_PLAYWRIGHT??import.meta.url);
const {chromium}=require('playwright');
const entry=`
import React from 'react';
import {createRoot} from 'react-dom/client';
import {Identity} from '/src/Identity.tsx';
import '/src/styles.css';
import '/src/compact-navigation.css';
const records=${JSON.stringify(original)};
const owner=records.tasks[0].task.scope.owner;
const originalRecords=JSON.stringify(records);
window.recordsUnchanged=()=>JSON.stringify(records)===originalRecords;
const profile={authority:'local-fixture',user_id:owner,username:'隔离测试',email:'owner@local.invalid',device_id:'fixture',verified_ms:1000,expires_ms:Date.now()+60000};
const reference={owner,provider:'OpenRouter',id:'22222222222222222222222222222222',version:1};
const rotatedReference={owner,provider:'DeepSeek',id:'33333333333333333333333333333333',version:1};
const rotatedKey='SYNTHETIC_KEY_FOR_SAVE_REOPEN';
const readonly=new URLSearchParams(location.search).has('readonly');
const enabled=!new URLSearchParams(location.search).has('off');
const originalSettings={revision:3,services:[{role:'preliminary',display_model:'DeepSeek V4 Pro 0813',provider:{provider:'OpenRouter',endpoint:'https://openrouter.ai/api/v1/chat/completions',model_id:'deepseek/deepseek-v4-pro-0813',verification:'configured'},credential:reference}]};
let modelSettings=JSON.parse(sessionStorage.getItem('settings-fixture-receipt')||'null')??originalSettings;
const scopeMatches=args=>args.key==='local-fixture-'+owner&&args.accessId==='fixture-access';
const finance={unlocked:true,readonly,location:'fixture-only-vault',accounts:[],securities:[],files:[],receipt:null,snapshot:null,holding_reports:[],cash_reports:[],recovery_workspaces:[]};
const result={mode:'online',profile,profiles:[],preferences:{revision:1,feature_review:{},hide_financial_data:false,report_currency:null,ai_execution_enabled:enabled},devices:[],access_id:'fixture-access',finance,sample:null,message:'',error:null};
window.holdSettingsRead=new URLSearchParams(location.search).has('slow')&&!sessionStorage.getItem('slow-first-read');
window.checks={reveals:0,reads:0,taskReads:0,providerRequests:0};
const bridge={isAvailable:()=>true,invoke:async(command,args)=>{
 if(command==='build_capabilities')return {identity:true,foundationProbe:false,platform:'windows'};
 if(command==='identity_service_status')return 'ready';
 if(command==='identity_ai_service_settings'){
  if(!scopeMatches(args))throw Error('unexpected settings scope');
  if(args.save===null){
   window.checks.reads++;
   if(window.holdSettingsRead){
    window.holdSettingsRead=false;
    await new Promise(resolve=>window.finishSettingsRead=()=>{window.finishSettingsRead=null;resolve()});
    sessionStorage.setItem('slow-first-read','complete');
   }
   return structuredClone(modelSettings);
  }
  const next=args.save.services.at(-1);
  if(!enabled||readonly||args.save.revision!==modelSettings.revision||!window.savedSyntheticKey
     ||args.save.services.length!==1||next.role!=='preliminary'||next.provider.provider!=='DeepSeek'
     ||JSON.stringify(next.credential)!==JSON.stringify(rotatedReference)
     ||JSON.stringify(args.save).includes(rotatedKey))throw Error('unexpected settings save');
  modelSettings={revision:modelSettings.revision+1,services:structuredClone(args.save.services),provider_keys:[
   {endpoint:originalSettings.services[0].provider.endpoint,credential:reference},
   {endpoint:next.provider.endpoint,credential:rotatedReference},
  ]};
  sessionStorage.setItem('settings-fixture-receipt',JSON.stringify(modelSettings));
  return structuredClone(modelSettings);
 }
 if(command==='identity_provider_key_save'){
  if(!enabled||readonly||!scopeMatches(args)||args.provider!=='DeepSeek'||args.secret!==rotatedKey)throw Error('unexpected fixture key');
  window.savedSyntheticKey=true;
  return rotatedReference;
 }
 if(command==='identity_provider_key_reveal'){
  if(!enabled||readonly||!scopeMatches(args)||args.revision!==modelSettings.revision
     ||!(modelSettings.provider_keys??modelSettings.services).some(binding=>JSON.stringify(binding.credential)===JSON.stringify(args.reference)))throw Error('unexpected reveal scope');
  window.checks.reveals++;
  if(window.holdReveal)return new Promise(resolve=>window.finishReveal=()=>resolve('SYNTHETIC_STORED_KEY'));
  return args.reference.id===rotatedReference.id?rotatedKey:'SYNTHETIC_STORED_KEY';
 }
 if(command==='identity_ai_connection_test'){if(args.test!==null){
  if(!window.mockConnectionTest)throw Error('unexpected synthetic connection test');
  window.checks.providerRequests++;window.lastTest=args.test;
 };return [];}
 if(command==='identity_action'){
  const r=args.request;
  if(r.action==='boot'||r.action==='check')return result;
  if(r.action==='configuration_backup')throw Error('optional metadata unavailable');
  if(r.action==='finance'){
   if(r.operation.action==='ai_view'){
    window.checks.taskReads++;
    const view=structuredClone(records);
    if(window.foreignNext){window.foreignNext=false;view.tasks[0].task.scope.owner='foreign-owner';}
    return {...result,finance:{...finance,ai_view:view}};
   }
   return result;
  }
 }
 throw Error('unsupported fixture command '+command);
}};
createRoot(document.getElementById('root')).render(React.createElement(Identity,{bridge}));
`;
const entryUrl='/verify-ai-key.tsx';
const plugin={name:'verify-ai-key',configureServer(server){server.middlewares.use(async(req,res,next)=>{
 if(!req.url.startsWith('/verify-ai-settings'))return next();
 res.setHeader('Content-Type','text/html; charset=utf-8');
 res.end(await server.transformIndexHtml(req.url,'<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="'+entryUrl+'"></script>'));
});},resolveId(id){if(id===entryUrl)return '\0verify-ai-key-entry.tsx'},load(id){if(id==='\0verify-ai-key-entry.tsx')return entry}};
const server=await createServer({root:fileURLToPath(new URL('../',import.meta.url)),plugins:[plugin],server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});
const report=[];
let browser;
try{
 await server.listen();
 browser=await chromium.launch({executablePath:process.env.NANFENG_CHROME,headless:true});
 const url='http://127.0.0.1:'+server.httpServer.address().port+'/verify-ai-settings';
 for(const [width,height,mode,skin] of [[320,720,'enabled'],[413,947,'enabled'],[814,898,'enabled'],[413,947,'off'],[413,947,'readonly'],[360,780,'enabled','dark']]){
  const page=await browser.newPage({viewport:{width,height}});
  if(skin==='dark')await page.addInitScript(()=>localStorage.setItem('nanfeng.display.v1',JSON.stringify({theme:'orange',up:'red',density:'comfortable',skin:'dark'})));
  page.setDefaultTimeout(8000);
  const pageErrors=[];
  page.on('pageerror',error=>pageErrors.push(error.message));
  await page.route('**/*',route=>route.request().url().startsWith('http://127.0.0.1:')?route.continue():route.abort());
  await page.goto(url+(mode==='enabled'?(width===320?'?slow':''):'?'+mode));
  async function openSettings(){
   await page.locator('.investment-workspace').waitFor();
   if(await page.locator('#ai-provider-key').isVisible())return;
   const settingsGroup=page.getByRole('button',{name:'AI与服务',exact:true});
   if(!await settingsGroup.isVisible()){
    const avatar=page.getByRole('button',{name:'打开个人中心',exact:true});
    if(!await avatar.isVisible())await page.getByRole('button',{name:'资产',exact:true}).click();
    await avatar.click();
    await page.getByRole('button',{name:'设置',exact:true}).last().click();
   }
   await settingsGroup.click();
  }
  await openSettings();
  let loadingHeight;
  if(width===320&&mode==='enabled'){
   await page.waitForFunction(()=>!!window.finishSettingsRead);
   const loading=page.getByRole('region',{name:'模型服务设置'});
   assert.deepEqual(await loading.getByRole('tab').allTextContents(),['OpenRouter','DeepSeek']);
   assert.equal(await loading.getByRole('radiogroup',{name:'设置模型'}).getByRole('radio').count(),5);
   const loadingKey=loading.getByLabel('API Key',{exact:true});
   assert.ok(await loadingKey.isVisible(),'Key input must be visible before the first settings result');
   assert.equal(await loadingKey.inputValue(),'');
   assert.equal(await loadingKey.isDisabled(),true);
   assert.equal(await loading.locator('fieldset').isDisabled(),false);
   const preliminary=loading.getByRole('radio',{name:/初步分析/});
   const core=loading.getByRole('radio',{name:/核心判断/});
   await core.click();
   assert.equal(await core.getAttribute('aria-checked'),'true');
   await preliminary.click();
   assert.equal(await preliminary.getAttribute('aria-checked'),'true');
   assert.ok(await loading.getByRole('button',{name:'测试连接'}).isVisible());
   assert.ok(await loading.getByRole('button',{name:'保存',exact:true}).isDisabled());
   loadingHeight=(await loading.locator('.ai-provider-browser').boundingBox()).height;
   await page.evaluate(()=>window.finishSettingsRead());
  }
  const editor=page.getByRole('region',{name:'模型服务设置'});
  const permission=page.getByRole('region',{name:'AI使用许可'});
  assert.equal((await permission.innerText()).trim(),'AI 服务');
  const field=editor.locator('input[aria-label="API Key"]');
  const expectMasked=async()=>{assert.equal(await field.getAttribute('type'),'password');assert.match(await field.inputValue(),/^•{32}$/);};
  await field.waitFor();
  const modelBrowser=editor.locator('.ai-provider-browser');
  const models=editor.getByRole('radiogroup',{name:'设置模型'});
  const browserHeight=(await modelBrowser.boundingBox()).height;
  assert.equal(browserHeight,256);
  if(loadingHeight!==undefined)assert.equal(browserHeight,loadingHeight);
  assert.deepEqual(await editor.getByRole('tab').allTextContents(),['OpenRouter','DeepSeek']);
  assert.deepEqual(await models.locator('strong').allTextContents(),
   ['DeepSeek V4.1 Flash 1017','DeepSeek V4 Pro 0813','GPT-6.2 Sol','Claude Opus 5.5','Claude Fable 5.2']);
  assert.ok(await models.evaluate(list=>list.lastElementChild.getBoundingClientRect().bottom<=list.getBoundingClientRect().bottom),
   'every model should fit in the longest list');
  await expectMasked();
  assert.equal(await page.getByText('当前身份历史任务',{exact:true}).count(),0);
  assert.equal(await page.getByText('AI 分析任务',{exact:true}).count(),0);
  assert.equal(await editor.getByRole('alert').count(),0);
  assert.equal(await page.evaluate(()=>window.checks.reveals),0);
  const keySurface=editor.locator('.ai-key-field');
  const surfaceStyle=element=>{
   const style=getComputedStyle(element);
   return {background:style.backgroundColor,border:style.borderLeftWidth,radius:style.borderRadius,
    shadow:style.boxShadow,outline:style.outlineStyle,width:element.getBoundingClientRect().width,inner:element.scrollWidth};
  };
  const bounds=await keySurface.evaluate(surfaceStyle);
  assert.equal(bounds.border,'0px');
  assert.equal(bounds.shadow,'none');
  assert.equal(bounds.radius,'999px');
  assert.ok(bounds.inner<=Math.ceil(bounds.width));
  if(skin==='dark')assert.equal(await page.locator('.investment-workspace').getAttribute('data-skin'),'dark');
  if(mode==='enabled'){
   await field.focus();
   assert.equal(await field.evaluate(input=>getComputedStyle(input).backgroundColor),'rgba(0, 0, 0, 0)');
   const focused=await keySurface.evaluate(surfaceStyle);
   assert.equal(focused.border,'0px');
   assert.equal(focused.shadow,'none');
   assert.equal(focused.outline,'none');
   assert.notEqual(focused.background,bounds.background);
   await field.blur();
  }
  const eye=editor.getByRole('button',{name:'显示 API Key',exact:true});
  if(mode!=='enabled'){
   assert.equal(await eye.isDisabled(),true);
  }else{
   await eye.click();await page.waitForFunction(()=>document.querySelector('#ai-provider-key').value==='SYNTHETIC_STORED_KEY');
   await editor.getByRole('button',{name:'隐藏 API Key',exact:true}).click();
   await expectMasked();
   await eye.click();await page.waitForFunction(()=>document.querySelector('#ai-provider-key').type==='text');
   await page.evaluate(()=>window.dispatchEvent(new Event('blur')));
   await expectMasked();
   await page.evaluate(()=>window.holdReveal=true);
   await eye.click();
   await page.waitForFunction(()=>!!window.finishReveal);
   await editor.getByRole('tab',{name:'DeepSeek',exact:true}).click();
   assert.equal((await modelBrowser.boundingBox()).height,browserHeight);
   assert.equal(await models.getByRole('radio').count(),2);
   await page.evaluate(()=>window.finishReveal());
   assert.equal(await field.inputValue(),'');
   assert.equal(await field.getAttribute('type'),'password');
   await editor.getByRole('tab',{name:'OpenRouter',exact:true}).click();
   await page.evaluate(()=>window.holdReveal=false);
   await eye.click();await page.waitForFunction(()=>document.querySelector('#ai-provider-key').type==='text');
   await page.evaluate(()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true})));
   await editor.waitFor({state:'detached'});
   if(width===320)await page.evaluate(()=>window.holdSettingsRead=true);
   await page.getByRole('button',{name:'AI与服务',exact:true}).click();
   if(width===320){
    await page.waitForFunction(()=>!!window.finishSettingsRead);
    await expectMasked();
    assert.equal(await eye.isDisabled(),false,'a delayed refresh does not disable the confirmed settings');
    await page.evaluate(()=>window.finishSettingsRead());
   }
   await field.waitFor();await expectMasked();
   await page.reload();
   await openSettings();
   await field.waitFor();await expectMasked();
   if(width===413){
    await page.evaluate(()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true})));
    await page.evaluate(()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true})));
    await page.getByRole('button',{name:'研究',exact:true}).click();
    await page.getByRole('button',{name:'研究更多',exact:true}).click();
    await page.getByRole('dialog',{name:'研究更多',exact:true}).getByRole('button',{name:'私人公司研究',exact:true}).click();
    const taskArea=page.getByRole('region',{name:'私人 AI 分析'});
    await taskArea.getByText('AI 分析任务',{exact:true}).click();
    await taskArea.getByText('分析模式与模型',{exact:true}).click();
    const modes=taskArea.getByRole('combobox',{name:'AI任务模式'});
    assert.equal(await modes.locator('option').count(),7);
    assert.equal(await modes.locator('option[value="realtime_sentiment"]').count(),0);
    await taskArea.getByText('AI 分析任务',{exact:true}).click();
    await taskArea.getByText('当前身份历史任务',{exact:true}).click();
    assert.equal(await page.evaluate(()=>window.checks.taskReads),0);
    const section=taskArea.locator('.ai-task-records');
    const read=section.getByRole('button',{name:'读取当前身份任务',exact:true});
    await read.click();
    const row=section.locator('.ai-task-record-list > button');
    await row.waitFor();
    await row.evaluate(element=>element.dataset.originalNode='same');
    await row.click();
    const detail=section.getByRole('region',{name:'当前身份AI任务详情',exact:true});
    await detail.getByText('已审阅候选，未正式发布',{exact:true}).waitFor();
    const candidate=detail.locator('details[aria-label="阶段候选"]');
    const summary=candidate.locator(':scope > summary');
    await summary.click();
    await candidate.getByText('合成分析候选',{exact:true}).waitFor();
    assert.equal(await candidate.locator('script,img,iframe').count(),0);
    await page.evaluate(()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true})));
    assert.equal(await candidate.evaluate(element=>element.open),false);
    assert.equal(await summary.evaluate(element=>document.activeElement===element),true);
    await detail.getByRole('button',{name:'返回历史任务',exact:true}).click();
    await page.waitForFunction(()=>document.activeElement?.dataset.originalNode==='same');
    await page.evaluate(()=>window.foreignNext=true);
    await read.click();
    await section.getByRole('alert').filter({hasText:'身份或记录字段无法核实'}).waitFor();
    assert.equal(await row.count(),1);
    assert.equal(await page.evaluate(()=>window.recordsUnchanged()),true);
    assert.equal(await page.evaluate(()=>window.checks.taskReads),2);
    await taskArea.getByText('AI 分析任务',{exact:true}).click();
    await taskArea.getByRole('combobox',{name:'AI输入证券',exact:true}).waitFor();
   }
  }
  if(mode==='enabled'&&width===320){
   await page.evaluate(()=>window.mockConnectionTest=true);
   await editor.getByRole('radio',{name:/核心判断/}).click();
   await editor.getByRole('button',{name:'测试连接',exact:true}).click();
   await page.waitForFunction(()=>window.checks.providerRequests===1);
   assert.equal(await page.getByRole('dialog',{name:'确认连接测试'}).count(),0);
   assert.deepEqual(await page.evaluate(()=>[window.lastTest.confirmed,window.lastTest.service.provider.model_id]),[true,'openai/gpt-6.2-sol']);
   assert.ok(await field.isVisible());
   await editor.getByRole('tab',{name:'DeepSeek',exact:true}).click();
   await field.fill('SYNTHETIC_KEY_FOR_SAVE_REOPEN');
   await editor.getByRole('button',{name:'保存',exact:true}).click();
   await editor.getByText('已保存',{exact:true}).waitFor();
   await expectMasked();
   await page.reload();
   await openSettings();
   await field.waitFor();
   await expectMasked();
   assert.equal(await editor.getByRole('tab',{name:'DeepSeek',exact:true}).getAttribute('aria-selected'),'true');
   assert.equal(await editor.getByRole('radio',{name:/初步分析/}).getAttribute('aria-checked'),'true');
   await eye.click();
   await page.waitForFunction(()=>document.querySelector('#ai-provider-key').value==='SYNTHETIC_KEY_FOR_SAVE_REOPEN');
   await editor.getByRole('button',{name:'隐藏 API Key',exact:true}).click();
   await expectMasked();
   await editor.getByRole('tab',{name:'OpenRouter',exact:true}).click();
   await expectMasked();
   await eye.click();
   await page.waitForFunction(()=>document.querySelector('#ai-provider-key').value==='SYNTHETIC_STORED_KEY');
   await editor.getByRole('button',{name:'隐藏 API Key',exact:true}).click();
   await expectMasked();
  }
  assert.equal(await page.evaluate(()=>window.checks.providerRequests),0);
  assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);
  assert.deepEqual(pageErrors,[]);
  report.push({width,height,mode,capsule:true,tonalFocus:true,skin:skin??'classic',browserHeight,removedCustomAndGrok:true,maskedOnLoad:true,explicitReveal:mode==='enabled',researchEntry:mode==='enabled'&&width===413,saveAndColdReopen:mode==='enabled'&&width===320});
  await page.close();
 }
 const result=JSON.stringify(report,null,2)+'\n';
 if(process.env.NANFENG_AI_BROWSER_REPORT)writeFileSync(process.env.NANFENG_AI_BROWSER_REPORT,result);
 else process.stdout.write(result);
}finally{await browser?.close();await server.close();}
