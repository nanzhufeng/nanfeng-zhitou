import assert from 'node:assert/strict';
import {createRequire} from 'node:module';
import {readFileSync,writeFileSync,mkdirSync,existsSync} from 'node:fs';
import {basename,resolve} from 'node:path';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const out='../../.runtime/section-spacing/';mkdirSync(out,{recursive:true});
// Reuse the same isolated native read fixture as the public entry regression.
const fixture=JSON.parse(readFileSync('../../.runtime/android-identity-qa/research-ordinary-native.json','utf8'));
const original=readFileSync('src/DuplicateEntries.browser.mjs','utf8').replaceAll('\r\n','\n');
const expression=original.slice(original.indexOf('const entry=')+12,original.indexOf(';\nconst plugin='));
let entry=Function('fixture','return '+expression)(fixture);
const csv=Object.fromEntries(['VIX','VXN'].map(k=>['^'+k,readFileSync('../../.runtime/volatility-ui/'+k+'.csv','utf8')]));
entry=entry.replace("if(command==='public_market_request')throw Error('隔离行情未提供');",`if(command==='public_market_request'){const csv=${JSON.stringify(csv)};if(args.request.action==='chart'&&csv[args.request.symbol])return {body:csv[args.request.symbol],fetchedMs:1792713600000};throw Error('隔离行情未提供');}`);
entry=`import {SettingsPageLayout} from '/src/SettingsPageLayout';import {SettingsIndex} from '/src/SettingsIndex';`+entry;
entry=entry.replace("render(new URLSearchParams(location.search).has('personal')?",`render(new URLSearchParams(location.search).has('settings')?<PreviewShell page="settings"><SettingsPageLayout title="设置" onBack={noop}><SettingsIndex onOpen={noop}/></SettingsPageLayout></PreviewShell>:new URLSearchParams(location.search).has('personal')?`);
let browser;const receipts=[];
const rect=(page,selector)=>page.locator(selector).first().evaluate(e=>{const r=e.getBoundingClientRect();return {x:r.x,y:r.y,width:r.width,height:r.height,right:r.right,bottom:r.bottom}});
async function capture(page,stage,screen,scene,metrics={}){
 await page.evaluate(()=>{const e=document.querySelector('.investment-main');if(e)e.scrollTop=0});await page.waitForTimeout(80);
 assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false,`${stage}/${screen}/${scene} has horizontal overflow`);
 await page.screenshot({path:out+stage+'-'+screen+'-'+scene+'.png'});
 receipts.push({stage,screen,scene,metrics});
}
try{
 browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const stage of ['before','after']){
  const plugin={name:'section-spacing-check',enforce:'pre',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(!req.url.startsWith('/section-spacing'))return next();res.setHeader('Content-Type','text/html;charset=utf-8');res.end(await s.transformIndexHtml('/section-spacing','<!doctype html><html lang="zh-CN"><link rel="icon" href="data:,"><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/__section_spacing.tsx"></script></html>'));});},resolveId(id){if(id==='/__section_spacing.tsx')return id;},load(id){if(id==='/__section_spacing.tsx')return entry;if(stage==='before'&&id.startsWith(resolve('src').replaceAll('\\','/'))&&id.endsWith('.css')){const backup=out+'backup/'+basename(id);if(existsSync(backup))return readFileSync(backup,'utf8');}}};
  const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false},plugins:[plugin]});
  try{
   await server.listen();const url=`http://127.0.0.1:${server.httpServer.address().port}`;
   for(const [screen,width,height]of[['outer',413,896],['inner',814,898]]){
    const context=await browser.newContext({viewport:{width,height},isMobile:true,hasTouch:true}),page=await context.newPage(),errors=[];page.setDefaultTimeout(12000);page.on('pageerror',e=>errors.push(e.message));
    if(process.argv.includes('--finance')){
     for(const scene of ['earnings','cash-quality','valuation']){
      await page.goto(url+'/design/'+scene+'.html');await page.locator('.mobile-bottom-nav').waitFor();
      await capture(page,stage,screen,scene);
     }
     assert.deepEqual(errors,[]);await context.close();continue;
    }
    await page.goto(url+'/section-spacing');await page.locator('.home-confirmed-page').waitFor();
    const home=await rect(page,'.home-market-overview'),columns=await rect(page,'.home-workspace-columns'),tools=await rect(page,'.home-market-tools'),reminders=await rect(page,'.home-todo-reminders');
    const homeGap=columns.y-home.bottom,groupGap=screen==='outer'?reminders.y-tools.bottom:reminders.x-tools.right;
    if(stage==='after'){assert.ok(homeGap>=27.9,`${screen} home sections ${homeGap}`);assert.ok(groupGap>=27.9,`${screen} home columns ${groupGap}`);}
    await capture(page,stage,screen,'home',{homeGap,groupGap});
    const nav=page.locator('.mobile-bottom-nav');await nav.getByRole('button',{name:'市场',exact:true}).click();await page.locator('.vol-line-vix').first().waitFor();
    const quotes=await rect(page,'.vol-quotes'),periods=await rect(page,'.vol-periods'),capability=await rect(page,'.vol-capability'),statistics=await rect(page,'.vol-statistics'),quoteGap=periods.y-quotes.bottom,statGap=statistics.y-capability.bottom;
    if(stage==='after'){assert.ok(quoteGap>=27.9);assert.ok(statGap>=27.9);}
    assert.deepEqual(await page.getByRole('navigation',{name:'市场分类',exact:true}).getByRole('button').allTextContents(),['波动环境','事件','观察与信息源']);
    await capture(page,stage,screen,'volatility',{quoteGap,statGap});
    await page.getByRole('navigation',{name:'市场分类',exact:true}).getByRole('button',{name:'事件',exact:true}).click();await page.locator('.market-calendar-filter').waitFor();
    const filter=await rect(page,'.market-calendar-filter'),head=await rect(page,'.market-event-list-head:visible,.market-event-row:visible,.market-events-empty:visible');if(stage==='after')assert.ok(head.y-filter.bottom>=27.9,JSON.stringify({screen,head,filter,style:await page.locator('.market-calendar-filter').evaluate(e=>({margin:getComputedStyle(e).margin,display:getComputedStyle(e).display}))}));
    await capture(page,stage,screen,'events',{filterToList:head.y-filter.bottom});
    await page.getByRole('navigation',{name:'市场分类',exact:true}).getByRole('button',{name:'观察与信息源',exact:true}).click();await page.locator('.market-sources-index').waitFor();
    const sources=await page.locator('.market-sources-index>section').evaluateAll(es=>es.map(e=>{const r=e.getBoundingClientRect();return {y:r.y,bottom:r.bottom}})),sourceGaps=sources.slice(1).map((r,i)=>r.y-sources[i].bottom);
    if(stage==='after')assert.ok(sourceGaps.every(g=>g>=27.9));await capture(page,stage,screen,'sources',{sourceGaps});
    await nav.getByRole('button',{name:'研究',exact:true}).click();await page.locator('.research-index-row').waitFor();const toolbar=await rect(page,'.research-directory-toolbar'),table=await rect(page,'.research-directory-table');if(stage==='after')assert.ok(table.y-toolbar.bottom>=15.9);await capture(page,stage,screen,'research',{toolbarToList:table.y-toolbar.bottom});
    await nav.getByRole('button',{name:'自选',exact:true}).click();await page.locator('.watchlist-quote-entry').waitFor();await capture(page,stage,screen,'watchlist');
    await page.goto(url+'/section-spacing?settings=1');await page.locator('.settings-index-group').first().waitFor();const groups=await page.locator('.settings-index-group').evaluateAll(es=>es.map(e=>{const r=e.getBoundingClientRect();return {y:r.y,bottom:r.bottom}})),settingsGaps=groups.slice(1).map((r,i)=>r.y-groups[i].bottom);if(stage==='after')assert.ok(settingsGaps.every(g=>g>=27.9));await capture(page,stage,screen,'settings',{settingsGaps});
    await page.goto(url+'/section-spacing?personal=1');await page.locator('.personal-center-page').waitFor();await capture(page,stage,screen,'personal');
    await page.goto(url+'/design/assets-ibkr.html');await page.locator('.confirmed-asset-holdings').waitFor();const summary=await rect(page,'.confirmed-asset-summary'),holdings=await rect(page,'.confirmed-asset-holdings');if(stage==='after')assert.ok(holdings.y-summary.bottom>=27.9,`${screen} asset modules`);await capture(page,stage,screen,'assets',{summaryToHoldings:holdings.y-summary.bottom});
    assert.deepEqual(errors,[]);await context.close();
   }
  }finally{await server.close();}
 }
 writeFileSync(out+(process.argv.includes('--finance')?'finance-verification.json':'browser-verification.json'),JSON.stringify({passed:receipts.filter(r=>r.stage==='after').length,failed:0,scope:'same-state before/after public shell; source-backed saved VIX/VXN CSV; isolated personal/research reads and existing asset component preview; no native device',receipts},null,2));console.log(JSON.stringify({passed:receipts.filter(r=>r.stage==='after').length,failed:0,beforeAfterPairs:receipts.length/2}));
}finally{await browser?.close();}
