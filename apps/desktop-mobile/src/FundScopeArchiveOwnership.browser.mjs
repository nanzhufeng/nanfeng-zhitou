const {chromium}=await import(process.env.NANFENG_PLAYWRIGHT_MODULE??'playwright');
import {createServer} from 'vite';
import {fileURLToPath} from 'node:url';
import {readFileSync,writeFileSync,mkdirSync} from 'node:fs';
import assert from 'node:assert/strict';
import {settlementAccount as account,settlementDraft as draft,settlementPreview as expected} from './testFixtures/fund-settlement-local.mjs';
const root=fileURLToPath(new URL('../../../',import.meta.url)).replace(/\/$/,''),out=process.env.NANFENG_SETTLEMENT_OUTPUT??root+'/.runtime/fund-settlement-entry',images=process.env.NANFENG_SETTLEMENT_IMAGES??out+'/screenshots';mkdirSync(out,{recursive:true});mkdirSync(images,{recursive:true});
const frozen=JSON.parse(readFileSync(root+'/apps/desktop-mobile/src/testFixtures/fund-native61-replay.json','utf8'));
const plugin={name:'settlement-local-entry',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(!req.url?.startsWith('/settlement-local'))return next();res.setHeader('Content-Type','text/html;charset=utf-8');res.end(await s.transformIndexHtml(req.url,'<!doctype html><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/@settlement-entry.tsx"></script>'));})},resolveId(id){if(id==='/@settlement-entry.tsx'||id==='/@settlement-frozen')return id},load(id){if(id==='/@settlement-entry.tsx')return readFileSync(root+'/apps/desktop-mobile/src/testFixtures/fund-scope-archive-production-entry.mjs','utf8');if(id==='/@settlement-frozen')return 'export default '+JSON.stringify(frozen).replaceAll('<','\\u003c')}};
const server=await createServer({root:root+'/apps/desktop-mobile',logLevel:'error',server:{host:'127.0.0.1',port:0,watch:null,hmr:false},plugins:[plugin]});let browser;const results=[];
try{await server.listen();browser=await chromium.launch({channel:'chrome',headless:true});
 const page=await browser.newPage({viewport:{width:413,height:900}}),errors=[];page.on('pageerror',e=>errors.push(e.message));await page.route('**/*',r=>new URL(r.request().url()).hostname==='127.0.0.1'?r.continue():r.abort());page.setDefaultTimeout(8000);
 await page.addInitScript(()=>{Date.now=()=>1767657600001;localStorage.setItem('nanfeng.workspace-navigation.v1:account:基金结算局部浏览器:settlement-local',JSON.stringify({version:1,view:'portfolio'}))});
 const scope=page.getByLabel('统计范围映射',{exact:true});
 async function setupScope(){
 await page.goto('http://127.0.0.1:'+server.httpServer.address().port+'/settlement-local');
 await page.getByRole('button',{name:'更多',exact:true}).click();await page.getByRole('button',{name:'身份多币种汇总与历史审阅',exact:true}).click();
 if(!await scope.evaluate(e=>e.open))await scope.locator(':scope > summary').click();
 await scope.getByRole('button',{name:'读取全部可选账户与持仓',exact:true}).click();
 await scope.getByLabel('统计范围名称',{exact:true}).fill('跨入口范围');await scope.getByLabel('统计范围核对理由',{exact:true}).fill('局部合成账户核对');await scope.getByLabel('范围现金 '+account.id,{exact:true}).check();await scope.getByRole('button',{name:'预览所选统计范围',exact:true}).click();await scope.getByLabel('统计范围确认预览',{exact:true}).waitFor();
}
 async function openArchive(){
 await page.getByRole('button',{name:'返回更多',exact:true}).click();await page.getByRole('button',{name:'返回资产',exact:true}).click();await page.getByRole('button',{name:'资产平台',exact:true}).click();await page.getByRole('option',{name:'基金',exact:true}).click();await page.getByRole('button',{name:'更多',exact:true}).click();await page.getByRole('button',{name:'交易确认',exact:true}).click();
 const panel=page.getByLabel('基金结算与现金衔接',{exact:true});await panel.locator(':scope > summary').click();await panel.getByRole('button',{name:'读取基金结算与现金',exact:true}).click();
 const select=panel.getByLabel('结算订单',{exact:true});await select.evaluate(e=>{for(let p=e.parentElement;p;p=p.parentElement)if(p.tagName==='DETAILS')p.open=true});await select.selectOption('e'.repeat(32));await panel.getByLabel('独立结算文件',{exact:true}).setInputFiles({name:'delayed-archive-102.json',mimeType:'application/json',buffer:Buffer.from('{}')});await panel.getByRole('checkbox',{name:'确认具有结算原文的本地存储和展示权限',exact:true}).check();
 await page.evaluate(()=>{window.originalArrayBuffer=File.prototype.arrayBuffer;File.prototype.arrayBuffer=function(){window.fileReadStarted=true;return new Promise(resolve=>{window.releaseFileRead=()=>resolve(new TextEncoder().encode('{}').buffer)})}});
 await panel.getByRole('button',{name:'归档基金结算文件',exact:true}).click();await page.waitForFunction(()=>window.fileReadStarted);return panel;
 }
 await setupScope();const panel=await openArchive();assert.equal(await page.evaluate(()=>window.settlementOps.filter(o=>o.action==='fund_settlement_archive').length),0);await page.evaluate(()=>window.releaseFileRead());await page.waitForTimeout(150);
 assert.equal(await page.evaluate(()=>window.settlementOps.filter(o=>o.action==='fund_settlement_archive').length),0,'已有范围预览不得被异步文件读取抢占并送桥归档');assert.equal(await page.evaluate(()=>window.nativePending),'scope');results.push('existing scope survives competing archive File.arrayBuffer completion');
 await panel.getByRole('button',{name:'核对结算原文归档',exact:true}).waitFor();
 // Return to the original scope without reloading mounted controllers.
 await page.getByRole('button',{name:'返回基金资产',exact:true}).click();await page.getByRole('button',{name:'资产平台',exact:true}).click();await page.getByRole('option',{name:'盈透',exact:true}).click();await page.getByRole('button',{name:'更多',exact:true}).click();await page.getByRole('button',{name:'身份多币种汇总与历史审阅',exact:true}).click();
 await scope.getByLabel('统计范围确认预览',{exact:true}).waitFor();await scope.getByRole('button',{name:'取消范围预览',exact:true}).click();await scope.getByLabel('统计范围确认预览',{exact:true}).waitFor({state:'detached'});assert.equal(await page.evaluate(()=>window.settlementOps.filter(o=>o.action==='summary_scope_finish').length),1);results.push('original scope owner can cancel while competing archive is unresolved');
 await page.getByRole('button',{name:'返回更多',exact:true}).click();await page.getByRole('button',{name:'返回资产',exact:true}).click();await page.getByRole('button',{name:'资产平台',exact:true}).click();await page.getByRole('option',{name:'基金',exact:true}).click();await page.getByRole('button',{name:'更多',exact:true}).click();await page.getByRole('button',{name:'交易确认',exact:true}).click();
 await panel.getByRole('button',{name:'核对结算原文归档',exact:true}).click();await panel.getByRole('button',{name:'核对结算原文归档',exact:true}).waitFor({state:'detached'});assert.equal(await panel.getByRole('button',{name:'归档基金结算文件',exact:true}).isEnabled(),true);results.push('authoritative empty archive history releases competing form and retains selected file');
 await page.evaluate(()=>{File.prototype.arrayBuffer=window.originalArrayBuffer});await panel.getByRole('button',{name:'归档基金结算文件',exact:true}).click();await page.waitForTimeout(150);assert.equal(await page.evaluate(()=>window.settlementOps.filter(o=>o.action==='fund_settlement_archive').length),1);await panel.getByRole('button',{name:'核对结算原文归档',exact:true}).waitFor({state:'detached'});assert.equal(await panel.getByRole('button',{name:'归档基金结算文件',exact:true}).isDisabled(),true);assert.deepEqual(await page.evaluate(()=>window.settlementOps.filter(o=>o.action==='fund_settlement_archive').map(o=>({name:o.name,raw:o.raw}))),[{name:'delayed-archive-102.json',raw:[123,125]}]);results.push('explicit archive retry succeeds exactly once after original owner releases');


 assert.deepEqual(errors,[]);writeFileSync(out+'/archive-owner-results.json',JSON.stringify({passed:true,checks:results,errors,scope:'production Identity/Ledger/CurrencySummary/FundAssetWorkspace;local synthetic scope/order/settlement DTOs;only Native61 summary replay;no devices/services/private transactions'},null,2));console.log('PASS '+results.length+' scope cross-workflow checks');
}finally{await browser?.close();await server.close()}
