const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path');
const {pathToFileURL}=require('node:url');
const {chromium}=require(process.argv[3]||'playwright');
const app=path.resolve(__dirname,'..'),repo=path.resolve(app,'../..'),out=path.resolve(process.argv[2]);
fs.mkdirSync(out,{recursive:true});
(async()=>{let server,browser;const cases=[];
 try{
  const {createServer}=await import(pathToFileURL(path.join(app,'node_modules/vite/dist/node/index.js')).href);
  server=await createServer({root:app,server:{host:'127.0.0.1',port:0,fs:{allow:[repo]}},plugins:[{name:'fund-workspace-fixture',configureServer(s){s.middlewares.use('/fund-workspace-qa.html',async(_req,res)=>{res.setHeader('content-type','text/html; charset=utf-8');res.end(await s.transformIndexHtml('/fund-workspace-qa.html','<html><head><meta charset="utf-8"><link rel="icon" href="data:,"></head><body><div id="root"></div><script type="module" src="/tests/FundWorkspace.fixture.jsx"></script></body></html>'));});}}]});
  await server.listen();browser=await chromium.launch({headless:true,executablePath:process.argv[4]});
  for(const [posture,width,height] of [['inner',842,641],['outer',412,732]]){
   const page=await browser.newPage({viewport:{width,height}}),errors=[];page.on('pageerror',e=>errors.push(e.message));
   page.setDefaultTimeout(6000);await page.goto('http://127.0.0.1:'+server.httpServer.address().port+'/fund-workspace-qa.html');
   const nav=page.getByRole('navigation',{name:'基金业务'}),main=page.locator('.investment-main');await nav.waitFor();
   await main.evaluate(e=>e.scrollTop=0);await page.evaluate(()=>document.fonts.ready);
   const geometry=()=>nav.evaluate(e=>{const r=e.getBoundingClientRect();return {x:r.x,y:r.y,w:r.width,h:r.height,buttons:[...e.children].map(b=>{const r=b.getBoundingClientRect();return{x:r.x,y:r.y,w:r.width,h:r.height}})}});
   await main.evaluate(e=>{const nav=e.querySelector('.fund-business-tabs');e.scrollTop+=Math.max(0,nav.getBoundingClientRect().top-96)});const originScroll=await main.evaluate(e=>e.scrollTop);const initial=await geometry();
   for(const label of ['交易确认','对账','底层暴露','持仓']){
    await nav.getByRole('button',{name:label,exact:true}).click();assert.deepEqual(await geometry(),initial,'switching business modules keeps the shared navigation still');
    const current=nav.locator('[aria-current="page"]');assert.equal(await current.innerText(),label);assert.deepEqual(await current.evaluate(e=>({background:getComputedStyle(e).backgroundColor,border:getComputedStyle(e).borderWidth})),{background:'rgb(229, 229, 229)',border:'0px'});
    const min=width<=600?44:36;assert.ok(initial.buttons.every(b=>b.h>=min));
    if(label!=='持仓'){
     const panel=page.locator('.fund-asset-business > .workspace-domain-panel:not([hidden])');
     const details=panel.locator(':scope > details');if(!(await details.getAttribute('open')!==null))await details.locator(':scope > summary').click();
     const controls=await panel.evaluate(root=>[...root.querySelectorAll('button,input:not([type=checkbox]):not([type=radio]),select,textarea,summary')].filter(e=>e.checkVisibility({visibilityProperty:true})).map(e=>({tag:e.tagName,height:e.getBoundingClientRect().height,text:e.textContent.slice(0,30)})));
     assert.ok(controls.length>0);const surfaces=await panel.locator('button').evaluateAll(nodes=>nodes.filter(e=>e.checkVisibility({visibilityProperty:true})).map(e=>({background:getComputedStyle(e).backgroundColor,border:getComputedStyle(e).borderWidth,tap:getComputedStyle(e).webkitTapHighlightColor,radius:getComputedStyle(e).borderRadius})));assert.ok(surfaces.every(s=>s.background==='rgb(237, 237, 237)'&&s.border==='0px'&&s.tap==='rgba(0, 0, 0, 0)'&&s.radius==='10px'),'shared neutral controls preserve their actual rounded outline');assert.deepEqual(controls.filter(c=>c.height<(width<=600?44:['INPUT','SELECT'].includes(c.tag)?38:36)),[],'all visible business controls use shared density');
     if(label==='对账')await panel.getByLabel('基金账户本地别名',{exact:true}).fill('保留中的本地账户草稿');
     if(label==='底层暴露')await panel.getByLabel('基金重叠来源名称',{exact:true}).fill('保留中的披露来源草稿');
     await main.evaluate((e,top)=>e.scrollTop=top,originScroll);
     await page.screenshot({path:path.join(out,`fund-business-${label==='交易确认'?'confirmation':label==='对账'?'reconciliation':'exposure'}-${posture}.png`)});
    }
    await main.evaluate((e,top)=>e.scrollTop=top,originScroll);
   }
   await nav.getByRole('button',{name:'对账',exact:true}).click();assert.equal(await page.getByLabel('基金账户本地别名',{exact:true}).inputValue(),'保留中的本地账户草稿');
   await nav.getByRole('button',{name:'底层暴露',exact:true}).click();assert.equal(await page.getByLabel('基金重叠来源名称',{exact:true}).inputValue(),'保留中的披露来源草稿');
   assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);assert.deepEqual(errors,[]);
   const calls=await page.evaluate(()=>window.fundWorkspaceCalls);assert.ok(calls.every(a=>['fund_view','fund_orders_view','fund_overlap_view'].includes(a)));
   cases.push({posture,geometry:initial,draftsRetained:true,readOnlyRequests:calls,nativeProof:false});await page.close();
  }
  fs.writeFileSync(path.join(out,'fund-workspace-browser.json'),JSON.stringify({cases},null,2));console.log(JSON.stringify({passed:cases.length,realPanels:true,nativeProof:false}));
 }finally{await browser?.close();await server?.close();}
})().catch(e=>{console.error(e);process.exitCode=1});
