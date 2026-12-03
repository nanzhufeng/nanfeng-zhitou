import assert from 'node:assert/strict';
import {readFileSync,writeFileSync,mkdirSync} from 'node:fs';
import {createServer} from 'vite';
const {chromium}=await import(process.env.NANFENG_PLAYWRIGHT_MODULE??'playwright');
const receipt=JSON.parse(readFileSync(process.env.NANFENG_RESEARCH_DARK_RECEIPT??new URL('../tests/fixtures/research-ordinary-native.json',import.meta.url),'utf8'));
const actual=receipt.reopened??receipt;
const out=process.env.NANFENG_RESEARCH_DARK_OUTPUT;if(out)mkdirSync(out,{recursive:true});
const entry=`import React from 'react';import{createRoot}from'react-dom/client';import{ResearchPanel}from'/src/ResearchPanel';import{ResearchPageHeading}from'/src/ResearchPageLayout';import{AppearanceSettings,readDisplayPreferences}from'/src/SettingsIndex';import{skinStyle}from'/src/appSkins';import'/src/styles.css';import'/src/InvestmentWorkspace';
const actual=await(await fetch('/__research_dark_receipt')).json();window.researchCalls=[];
const request=async op=>{window.researchCalls.push(structuredClone(op));if(op.action!=='research_view'&&op.action!=='accounts')throw Error('Unexpected research write '+op.action);return structuredClone(actual)};
function App(){const[display,setDisplay]=React.useState(readDisplayPreferences),[appearance,setAppearance]=React.useState(false);window.openResearchAppearance=()=>setAppearance(true);window.closeResearchAppearance=()=>setAppearance(false);const s=actual.securities[0];return <main className="investment-workspace workspace-product" data-chrome-layout="safe-viewport" data-page={appearance?'settings':'research'} data-workspace-family="research" data-workspace-depth="detail" data-skin={display.skin} style={skinStyle(display.skin)}><section className="investment-main">{appearance?<AppearanceSettings value={display} onChange={setDisplay}/>:<><ResearchPageHeading onNavigate={()=>{}}/><ResearchPanel readonly={false} storageKind="ordinary" securities={actual.securities} request={request} onDirectoryBack={()=>{}} ordinaryResearchTarget={{catalog:s.catalog,instrument:s.instrument,revision:1,origin:'directory'}}/></>}</section></main>}createRoot(document.getElementById('root')).render(<App/>);`;
const server=await createServer({logLevel:'error',server:{host:'127.0.0.1',port:0,watch:null,hmr:false},plugins:[{name:'research-dark',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(req.url==='/__research_dark_receipt'){res.setHeader('Content-Type','application/json');res.end(JSON.stringify(actual));return}if(req.url!=='/__research_dark')return next();res.setHeader('Content-Type','text/html;charset=utf-8');res.end(await s.transformIndexHtml(req.url,'<!doctype html><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/@research-dark.tsx"></script>'))})},resolveId(id){if(id==='/@research-dark.tsx')return id},load(id){if(id==='/@research-dark.tsx')return entry}}]});
// Read the actual painted foreground/background rather than asserting implementation tokens.
const contrast=async locator=>locator.evaluateAll(nodes=>{
 const rgb=s=>(s.match(/[\d.]+/g)??[]).slice(0,3).map(Number),lum=c=>c.map(v=>v/255).map(v=>v<=.04045?v/12.92:((v+.055)/1.055)**2.4).reduce((s,v,i)=>s+v*[.2126,.7152,.0722][i],0);
 return nodes.filter(e=>e.checkVisibility()&&e.textContent.trim()).map(e=>{let p=e,bg;while(p){const c=getComputedStyle(p).backgroundColor;if(c!=='transparent'&&c!=='rgba(0, 0, 0, 0)'){bg=c;break}p=p.parentElement}const a=lum(rgb(getComputedStyle(e).color)),b=lum(rgb(bg??'rgb(255,255,255)'));return{text:e.textContent.trim().slice(0,48),ratio:(Math.max(a,b)+.05)/(Math.min(a,b)+.05)}});
});
let browser;const results=[],errors=[];
try{
 await server.listen();browser=await chromium.launch({channel:process.env.NANFENG_BROWSER_CHANNEL??'chrome',headless:true});
 for(const width of [360,413,842]){
  const page=await browser.newPage({viewport:{width,height:1000},reducedMotion:'reduce'});page.setDefaultTimeout(8000);page.on('pageerror',e=>errors.push(e.message));
  await page.route('**/*',route=>route.request().url().startsWith('http://127.0.0.1:')?route.continue():route.abort());
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/__research_dark`);await page.locator('.research-reader').waitFor();
  await page.evaluate(()=>window.openResearchAppearance());await page.getByRole('button',{name:'皮肤：浅金',exact:true}).click();await page.getByRole('listbox',{name:'皮肤滚轮'}).press('End');await page.waitForFunction(()=>document.querySelector('main').dataset.skin==='dark');await page.getByRole('button',{name:'完成',exact:true}).click();await page.evaluate(()=>window.closeResearchAppearance());await page.locator('.research-reader').waitFor();
  const rows=[];
  for(const tab of ['正文','原文','证据','候选','问题','日志']){
   await page.locator('.research-reading-tabs').getByRole('button',{name:tab,exact:true}).click();
   const pane=page.locator('.research-reading-pane:visible'),record=pane.locator('.research-reading-record').first(),count=await pane.locator('.research-reading-record').count();
   const v=actual.research_view,expected=tab==='正文'?v.report.publications.length:tab==='问题'?v.questions.length:tab==='日志'?v.report.decisions.length:v.facts.filter(f=>f.kind===({'原文':'original','证据':'evidence','候选':'candidate'}[tab])).length;
   assert.equal(count,expected,`${tab} must expose every original record`);
   const list=await contrast(pane.locator('.research-reading-record strong,.research-reading-record small'));assert.ok(list.every(r=>r.ratio>=4.5),JSON.stringify({width,tab,list}));
   if(count){await record.click();await pane.locator('.research-reading-record-detail').waitFor();const content=await pane.innerText();assert.ok(content.trim().length>20);for(const summary of await pane.locator('details > summary').all())if(await summary.isVisible()&&!await summary.evaluate(e=>e.parentElement.open))await summary.click();const ink=await contrast(pane.locator('h2,h3,h4,p,pre,li,dt,dd,summary'));assert.ok(ink.every(r=>r.ratio>=4.5),JSON.stringify({width,tab,ink:ink.filter(r=>r.ratio<4.5)}));if(out&&['正文','证据'].includes(tab))await page.screenshot({path:`${out}/${width}-${tab}.jpg`,fullPage:true});await pane.getByRole('button',{name:`返回${tab}列表`,exact:true}).click();await record.waitFor();}
   rows.push({tab,count,listContrast:list});
  }
  const scope=page.locator('.research-selection-options');if(!await scope.evaluate(e=>e.open))await scope.locator(':scope > summary').click();
  await page.getByRole('button',{name:'研究证券',exact:true}).click();const popup=page.getByRole('dialog',{name:'研究证券选项',exact:true});await popup.waitFor();const options=await contrast(popup.getByRole('option'));assert.ok(options.every(r=>r.ratio>=4.5),JSON.stringify({width,options}));await page.keyboard.press('Escape');assert.equal(await page.getByRole('button',{name:'研究证券',exact:true}).evaluate(e=>e===document.activeElement),true);
  assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));assert.ok(await page.evaluate(()=>window.researchCalls.every(o=>['research_view','accounts'].includes(o.action))));
  results.push({width,rows,options});await page.close();
 }
 assert.deepEqual(errors,[]);if(out)writeFileSync(`${out}/results.json`,JSON.stringify({results,errors},null,2));console.log(JSON.stringify({passed:true,widths:results.map(r=>r.width),chapters:results.reduce((n,r)=>n+r.rows.length,0)}));
}finally{await browser?.close();await server.close()}
