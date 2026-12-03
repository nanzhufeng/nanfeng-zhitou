import assert from 'node:assert/strict';
import {createServer} from 'vite';
import {readFileSync,writeFileSync,mkdirSync} from 'node:fs';
import {fileURLToPath} from 'node:url';
const {chromium}=await import(process.env.NANFENG_PLAYWRIGHT_MODULE??'playwright');
const root=fileURLToPath(new URL('../../../',import.meta.url)).replace(/\/$/,''),out=process.env.NANFENG_OPENING_OUTPUT??root+'/.runtime/account-opening';mkdirSync(out,{recursive:true});
const frozen=JSON.parse(readFileSync(root+'/apps/desktop-mobile/src/testFixtures/fund-native61-replay.json','utf8'));
const plugin={name:'opening-local-entry',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(!req.url?.startsWith('/opening-local'))return next();res.setHeader('Content-Type','text/html;charset=utf-8');res.end(await s.transformIndexHtml(req.url,'<!doctype html><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/@opening-entry.tsx"></script>'));})},resolveId(id){if(['/@opening-entry.tsx','/@opening-frozen'].includes(id))return id;},load(id){if(id==='/@opening-entry.tsx')return readFileSync(root+'/apps/desktop-mobile/src/testFixtures/account-opening-production-entry.mjs','utf8');if(id==='/@opening-frozen')return 'export default '+JSON.stringify(frozen).replaceAll('<','\\u003c');}};
const server=await createServer({root:root+'/apps/desktop-mobile',logLevel:'error',server:{host:'127.0.0.1',port:0,watch:null,hmr:false},plugins:[plugin]});let browser,page;const checks=[],errors=[];
try{
 await server.listen();browser=await chromium.launch({channel:'chrome',headless:true});page=await browser.newPage({viewport:{width:413,height:900}});page.setDefaultTimeout(8000);page.on('pageerror',e=>errors.push(e.message));
 await page.route('**/*',r=>new URL(r.request().url()).hostname==='127.0.0.1'?r.continue():r.abort());
 await page.addInitScript(()=>{Date.now=()=>1767657600001;localStorage.setItem('nanfeng.workspace-navigation.v1:account:账户期初局部浏览器:opening-local',JSON.stringify({version:1,view:'portfolio'}));});
 async function setup(fault=null){
  await page.goto('http://127.0.0.1:'+server.httpServer.address().port+'/opening-local');
  await page.getByRole('button',{name:'更多',exact:true}).click();await page.getByRole('button',{name:'账户与录入管理',exact:true}).click();await page.getByRole('button',{name:'新建账户',exact:true}).click();
  const form=page.getByRole('region',{name:'账户与事件录入',exact:true});
  await form.getByLabel('账户名称',{exact:true}).fill('合成港币账户');await form.getByLabel('账户原币',{exact:true}).selectOption('HKD');await form.getByLabel('明确期初现金 · HKD',{exact:true}).fill('125.00');await form.getByLabel('期初时点',{exact:true}).fill('2026-01-01T00:00');await form.getByLabel('来源依据（人工说明）',{exact:true}).fill('local synthetic opening statement');
  await page.evaluate(value=>window.openingFault=value,fault);await form.getByRole('button',{name:'生成预览',exact:true}).click();await page.waitForTimeout(150);return form;
 }
 const faults=process.env.NANFENG_OPENING_RED==='1'?['currency']:['currency','label','opening','time','evidence','allocation','existing'];
 for(const fault of faults){
  const form=await setup(fault);
  assert.equal(await page.getByRole('region',{name:'确认预览',exact:true}).count(),0,'new-account '+fault+' mismatch must not enter confirmation');
  assert.match(await page.locator('.ledger-error').innerText(),/账务预览回包.*不一致/);
  assert.equal(await form.getByLabel('账户名称',{exact:true}).inputValue(),'合成港币账户');assert.equal(await form.getByLabel('账户原币',{exact:true}).inputValue(),'HKD');assert.equal(await form.getByLabel('明确期初现金 · HKD',{exact:true}).inputValue(),'125.00');assert.equal(await page.evaluate(()=>window.openingCommits),0);
  checks.push(fault+' mismatch preserves original opening draft without confirmation or write');
  await page.evaluate(()=>window.openingFault=null);await form.getByRole('button',{name:'生成预览',exact:true}).click();await page.getByRole('region',{name:'确认预览',exact:true}).waitFor();assert.equal(await page.evaluate(()=>window.openingOps.filter(o=>o.action==='preview').length),2);checks.push(fault+' draft explicitly retries once to matching preview');
 }
 await setup();const preview=page.getByRole('region',{name:'确认预览',exact:true});await preview.waitFor();
 await preview.getByRole('checkbox').check();await page.evaluate(()=>window.openingConfirmLost=true);await preview.getByRole('button',{name:'确认写入',exact:true}).click();await preview.getByRole('heading',{name:'确认结果待核对',exact:true}).waitFor();
 assert.equal(await preview.count(),1);assert.equal(await page.evaluate(()=>window.openingCommits),1);checks.push('lost opening confirmation preserves original token and pending state');
 await page.getByRole('button',{name:'读取上次确认回执',exact:true}).click();await preview.waitFor({state:'detached'});assert.equal(await page.evaluate(()=>window.openingCommits),1);assert.equal(await page.evaluate(()=>window.openingOps.filter(o=>o.action==='confirm').length),1);checks.push('original receipt restores one confirmed opening without another financial request');
 assert.deepEqual(errors,[]);writeFileSync(out+'/results.json',JSON.stringify({passed:true,checks,errors,scope:'production Identity → InvestmentWorkspace → Ledger account-entry navigation; local synthetic financial DTOs, original Native61 engineering summary only; no devices/private finance/services'},null,2));console.log('PASS '+checks.length+' account opening browser checks');
}catch(e){writeFileSync(out+'/failure.json',JSON.stringify({error:String(e),checks,errors,buttons:page?await page.getByRole('button').allTextContents():[],diagnostic:page?await page.evaluate(()=>({ops:window.openingOps,commits:window.openingCommits,lost:window.openingConfirmLost,headings:[...document.querySelectorAll('h1,h2,h3')].map(e=>e.textContent),alerts:[...document.querySelectorAll('[role=alert]')].map(e=>e.textContent)})):null},null,2));throw e;}finally{await browser?.close();await server.close();}
