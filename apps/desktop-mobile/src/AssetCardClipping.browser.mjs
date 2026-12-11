import assert from 'node:assert/strict';
import {mkdirSync,writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const {chromium}=createRequire(process.env.PLAYWRIGHT_PACKAGE??'/Users/nanzhufeng/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright/package.json')('playwright');
const out=process.env.NF_ASSET_CARD_QA_OUT??'../../.runtime/mac-continuation/interaction-performance-thread20/card-clipping';mkdirSync(out,{recursive:true});
// Production components and ledger ancestry; public names and synthetic amounts only.
const entry=`import React from'react';import{createRoot}from'react-dom/client';import{PreviewShell}from'/design/PreviewShell';import{BrokerAssetPageView}from'/src/BrokerAssetPageView';import{BrokerQuickActions}from'/src/BrokerQuickActions';import{WorkspacePanel}from'/src/WorkspacePanel';import{skinStyle}from'/src/appSkins';import'/src/InvestmentWorkspace';
const h=React.createElement,rows=['NVDA','MSFT','QQQM','TSM','GOOGL','AMZN','AAPL','META'].map((symbol,i)=>({id:symbol,symbol,name:['英伟达','微软','INVESCO NASDAQ 100 ETF','台积电','谷歌A','亚马逊','苹果','META'][i],venue:'US',currency:'USD',quantity:'64',marketValue:'12000.00',price:'205.25',averageCost:'197.62',cost:'11000.00',profit:'1234.56',profitPercent:'8.5',today:'—',weight:'21.89%'}));
const props={name:'盈透',totalLabel:'账户总值',total:'96000.00',currency:'USD',totalCurrency:'USD',scopeLabel:'合成布局样本',masked:false,onMask(){},sourceNavigation:null,accountAssets:'96000.00',holdings:'96000.00',cash:'0',today:'—',actions:h(BrokerQuickActions,{onAnalysis(){},onChanges(){},onTrade(){},onRefresh(){},onMore(){}}),rows};
window.setSkin=id=>{const r=document.querySelector('.investment-workspace');r.dataset.skin=id;for(const[k,v]of Object.entries(skinStyle(id)))r.style.setProperty(k,v)};function App(){const [name,N]=React.useState('盈透');window.setBroker=N;return <PreviewShell page="portfolio"><WorkspacePanel active><div className="workspace-ledger-container"><div><div className="ledger-shell workspace-ledger"><WorkspacePanel active><div className="asset-overview-content"><div><BrokerAssetPageView {...props} name={name}/></div></div></WorkspacePanel></div></div></div></WorkspacePanel></PreviewShell>;}createRoot(document.getElementById('root')).render(h(App));`;
const plugin={name:'asset-card-clipping',configureServer(s){s.middlewares.use(async(req,res,next)=>{if(req.url!=='/asset-card-clipping')return next();res.setHeader('Content-Type','text/html');res.end(await s.transformIndexHtml(req.url,'<!doctype html><meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/@card-clipping.jsx"></script>'))})},resolveId:id=>id==='/@card-clipping.jsx'?id:null,load:id=>id==='/@card-clipping.jsx'?entry:null};
// A skin image completing between captures changes the comparison background.
async function settlePaint(page){
 await page.evaluate(async()=>{
  await document.fonts.ready;
  const art=getComputedStyle(document.querySelector('.investment-workspace')).getPropertyValue('--skin-art');
  await Promise.all([...art.matchAll(/url\(["']?([^"')]+)["']?\)/g)].map(async match=>{const image=new Image();image.src=match[1];await image.decode()}));
  await new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve)));
 });
}
async function verifyShadow(page,label){
 await settlePaint(page);
 const summary=page.locator('.confirmed-asset-summary'),rect=await summary.boundingBox();
 if(process.env.NF_SHADOW_RED)await page.locator('.workspace-ledger>.workspace-domain-panel').evaluateAll(es=>es.forEach(e=>e.style.overflowX='clip'));
 const actual=await page.screenshot();
 const saved=await page.locator('.workspace-ledger>.workspace-domain-panel').evaluateAll(es=>es.map(e=>e.style.cssText));
 await page.locator('.workspace-ledger>.workspace-domain-panel').evaluateAll(es=>es.forEach(e=>e.style.overflow='visible'));
 const reference=await page.screenshot();
 const shadowStyle=await summary.evaluate(e=>e.style.cssText);await summary.evaluate(e=>e.style.setProperty('box-shadow','none','important'));const unshadowed=await page.screenshot();await summary.evaluate((e,v)=>e.style.cssText=v,shadowStyle);
 await page.locator('.workspace-ledger>.workspace-domain-panel').evaluateAll((es,values)=>es.forEach((e,i)=>e.style.cssText=values[i]),saved);
 const result=await page.evaluate(async({actual,reference,unshadowed,rect})=>{async function pixels(text){const bitmap=await createImageBitmap(await(await fetch('data:image/png;base64,'+text)).blob());const canvas=new OffscreenCanvas(bitmap.width,bitmap.height),ctx=canvas.getContext('2d');ctx.drawImage(bitmap,0,0);bitmap.close();return ctx.getImageData(0,0,canvas.width,canvas.height)}const[a,b,c]=await Promise.all([pixels(actual),pixels(reference),pixels(unshadowed)]);let compared=0,clipped=0,shadowPixels=0;const yy=Math.min(a.height-1,Math.floor(rect.y+rect.height-24));for(let y=Math.floor(rect.y+24);y<Math.min(yy,rect.y+100);y++)for(const start of [Math.floor(rect.x)-7,Math.ceil(rect.x+rect.width)+1])for(let x=start;x<start+6;x++){if(x<0||x>=a.width)continue;const i=(y*a.width+x)*4;compared++;if([0,1,2].some(k=>Math.abs(a.data[i+k]-b.data[i+k])>1))clipped++;if([0,1,2].some(k=>Math.abs(b.data[i+k]-c.data[i+k])>1))shadowPixels++}return{compared,clipped,shadowPixels}}, {actual:actual.toString('base64'),reference:reference.toString('base64'),unshadowed:unshadowed.toString('base64'),rect});
 writeFileSync(out+'/shadow-'+label+'.json',JSON.stringify(result,null,2));writeFileSync(out+'/shadow-'+label+'-actual.png',actual);writeFileSync(out+'/shadow-'+label+'-reference.png',reference);
 assert.ok(result.shadowPixels>50,'the reference must paint an actual visible shadow');assert.equal(result.clipped,0,'summary shadow pixels must match an unclipped reference outside the card');return result;
}
const server=await createServer({plugins:[plugin],server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});let browser;const results=[];
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:process.env.CHROME_BIN??'/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'});
 for(const width of (process.env.NF_CLIP_RED?[814]:[360,413,600,814,842])){
  const page=await browser.newPage({viewport:{width,height:900},hasTouch:true}),errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto('http://127.0.0.1:'+server.httpServer.address().port+'/asset-card-clipping');await page.locator('.broker-holdings-grid').waitFor();await page.evaluate(()=>document.querySelector('.investment-workspace').dataset.skin='copper');
  for(const skin of ['classic','copper','jade','pearl','sky','blush'])for(const broker of ['盈透','东方财富']){
   await page.evaluate(({skin,broker})=>{window.setSkin(skin);window.setBroker(broker)},{skin,broker});
   const measure=()=>page.evaluate(()=>{const box=e=>{const r=e.getBoundingClientRect();return{left:r.left,right:r.right,width:r.width}};const card=document.querySelector('.confirmed-asset-holdings'),panel=card.closest('.workspace-domain-panel'),table=card.querySelector('.broker-holdings-viewport');return{panel:box(panel),card:box(card),title:box(card.querySelector('h2')),profit:box(card.querySelector('.holdings-summary-profit')),logo:box(card.querySelector('.broker-logo-frame')),table:box(table),main:box(document.querySelector('.investment-main')),clippingAncestors:(()=>{const a=[];for(let e=card.parentElement;e;e=e.parentElement){const c=getComputedStyle(e);if(['hidden','clip','auto','scroll'].includes(c.overflowX))a.push({...box(e),tag:e.tagName,classes:String(e.className),overflow:c.overflowX})}return a})(),mainScrollLeft:document.querySelector('.investment-main').scrollLeft,innerScrollLeft:table.scrollLeft}});
   const before=await measure();results.push({width,skin,broker,before});if(width===814&&broker==='盈透')results.at(-1).shadow=await verifyShadow(page,skin);writeFileSync(out+'/partial.json',JSON.stringify(results,null,2));
   if(width===814&&skin==='copper'&&broker==='盈透')await page.screenshot({path:out+'/'+(process.env.NF_CLIP_RED?'before':'after')+'-814.png'});
   assert.ok(Math.abs(before.card.left-before.main.left)<=1,'lower holdings surface must extend to the actual viewport edge, not stay inset in the ledger panel: '+JSON.stringify(before));
   assert.ok(Math.abs(before.card.right-before.main.right)<=1,'lower holdings surface must extend to the right viewport edge');
   const clipLeft=Math.max(...before.clippingAncestors.map(a=>a.left)),clipRight=Math.min(...before.clippingAncestors.map(a=>a.right));
   assert.ok(before.title.left>=clipLeft+7,'complete heading stays visible after full-bleed layout');assert.ok(before.profit.right<=clipRight-7,'complete cumulative profit stays visible');assert.ok(before.logo.left>=clipLeft+7,'first security logo stays visible');
   await page.locator('.broker-holdings-viewport').evaluate(e=>e.scrollLeft=e.scrollWidth);const moved=await measure();assert.equal(moved.mainScrollLeft,0);assert.equal(moved.card.left,before.card.left);assert.equal(moved.title.left,before.title.left);assert.equal(moved.profit.right,before.profit.right);assert.ok(moved.logo.left>=moved.table.left-1,'pinned identity stays complete during data scroll');if(width<600)assert.ok(moved.innerScrollLeft>0);
   await page.locator('.broker-holdings-viewport').evaluate(e=>e.scrollLeft=0);
   const toggle=page.locator('.broker-details-toggle');await toggle.press('Enter');assert.equal(await toggle.getAttribute('aria-expanded'),'false');const collapsed=await measure();assert.equal(collapsed.title.left,before.title.left);assert.equal(collapsed.profit.right,before.profit.right);assert.equal(collapsed.card.left,before.card.left);results.at(-1).collapsed=collapsed;
   if(width===814&&skin==='copper'&&broker==='盈透')await page.screenshot({path:out+'/after-collapsed-814.png'});
   await toggle.press('Enter');assert.equal(await toggle.getAttribute('aria-expanded'),'true');assert.deepEqual(errors,[]);
  }await page.close();
 }writeFileSync(out+'/verification.json',JSON.stringify({passed:true,scope:'production broker surfaces + ledger CSS ancestry, synthetic rows; no native/private owner acceptance',results},null,2));console.log('PASS full-bleed lower asset surfaces, complete title/total/logo paint bounds, retained data scrolling, five widths / six skins');
}finally{await browser?.close();await server.close()}
