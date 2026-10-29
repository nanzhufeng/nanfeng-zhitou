const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path');
// Use an installed local Playwright, or pass the available runtime module as argv[4].
const {chromium}=require(process.argv[4]||'playwright');
const {pathToFileURL}=require('node:url');const app=path.resolve(__dirname,'..'),repo=path.resolve(app,'../..'),qa=process.argv[3]||path.join(repo,'.runtime/asset-reading-tests',Date.now()+'-'+process.pid);fs.mkdirSync(qa,{recursive:true});const phase=process.argv[2]||'regression';assert.match(phase,/^[a-z0-9-]+$/);const out=path.join(qa,'m2-reading-browser-'+phase+'.json');assert.ok(!fs.existsSync(out));
(async()=>{const {createServer}=await import(pathToFileURL(path.join(app,'node_modules/vite/dist/node/index.js')).href);let server,browser,page;const errors=[];
try{
 const fixture=path.join(__dirname,'AssetReading.fixture.js').replaceAll('\\','/');
 server=await createServer({root:app,server:{host:'127.0.0.1',port:0,fs:{allow:[repo]}},plugins:[{name:'isolated-reading-fixture',configureServer(s){s.middlewares.use('/reading-qa.html',async(_req,res)=>{res.setHeader('content-type','text/html; charset=utf-8');res.end(await s.transformIndexHtml('/reading-qa.html',`<html><head><meta charset="utf-8"><link rel="icon" href="data:,"><title>Isolated asset reading QA</title><style>body{margin:0;font:20px sans-serif}#fixture-controls{position:fixed;right:0;top:0;z-index:2000}#fixture-controls button{font-size:10px}</style></head><body><div id="fixture-controls"></div><div id="app"></div><script type="module" src="/@fs/${fixture}"></script></body></html>`));});}}]});await server.listen();
 server.middlewares.use('/favicon.ico',(_req,res)=>{res.statusCode=204;res.end();});
 browser=await chromium.launch({...(process.argv[5]?{executablePath:process.argv[5]}:{channel:'chrome'}),headless:true});page=await browser.newPage({viewport:{width:1200,height:800}});page.setDefaultTimeout(6000);page.on('pageerror',e=>errors.push(e.message));page.on('console',m=>{if(m.type()==='error')errors.push(m.text())});page.on('response',r=>{if(r.status()>=400)errors.push(r.status()+' '+r.url())});
 const address=server.httpServer.address();await page.goto('http://127.0.0.1:'+address.port+'/reading-qa.html');assert.equal(await page.title(),'Isolated asset reading QA');
 if(phase==='environment'){await page.waitForTimeout(800);fs.writeFileSync(out,JSON.stringify({phase,pageErrors:errors,visibleText:(await page.locator('body').innerText()).slice(0,200),validBusinessRed:false},null,2));return;}
 for(const [width,height] of [[842,641],[412,740]]){
  await page.setViewportSize({width,height});await page.locator('.asset-more-actions > summary').click();
  const menu=await page.locator('.asset-more-actions > nav').evaluate(e=>{const r=e.getBoundingClientRect();return {left:r.left,right:r.right,width:innerWidth}});
  assert.ok(menu.left>=0&&menu.right<=menu.width,'asset More menu remains within the viewport');
  await page.locator('.asset-more-actions > summary').click();
 }
 await page.setViewportSize({width:1200,height:800});
 await page.locator('.asset-more-actions > summary').click();await page.getByRole('button',{name:'配置分析',exact:true}).click();await page.getByRole('button',{name:'配置分析',exact:true}).click();await page.getByRole('button',{name:'全部',exact:true}).click();
 const dialog=page.getByRole('dialog',{name:'资产分析',exact:true});const geometryCases=[];
 const geometry=()=>dialog.evaluate(root=>{const rect=s=>{const e=root.querySelector(s),r=e.getBoundingClientRect();return{x:r.x,y:r.y,w:r.width,h:r.height}};return{heading:rect('.workspace-page-heading'),classification:rect('.asset-analysis-classification'),periods:rect('.asset-analysis-periods'),buttons:[...root.querySelectorAll('.workspace-section-tabs > button')].map(e=>{const r=e.getBoundingClientRect();return{x:r.x,y:r.y,w:r.width,h:r.height}}),font:getComputedStyle(root.querySelector('h1')).fontSize,overflow:document.documentElement.scrollWidth>innerWidth}});
 for(const [width,height] of [[842,641],[412,740]]){
  await page.setViewportSize({width,height});await page.waitForTimeout(50);const baseline=await geometry();assert.equal(baseline.heading.y,0);assert.equal(baseline.heading.h,width<=600?72:105);assert.equal(baseline.font,width<=600?'20px':'24px');
  for(const section of ['收益分析','配置分析','个股盈亏','风险分析'])for(const period of ['近1月','近3月','近6月','近1年','今年以来','全部']){
   await dialog.getByRole('navigation',{name:'资产分析分类'}).getByRole('button',{name:section,exact:true}).click();await dialog.getByRole('navigation',{name:'分析时间范围'}).getByRole('button',{name:period,exact:true}).click();
   assert.deepEqual(await geometry(),baseline,'classification/period never moves the common heading or controls');
   for(const label of ['资产分析分类','分析时间范围']){const surface=await dialog.getByRole('navigation',{name:label}).locator('[aria-pressed=true]').evaluate(e=>{const s=getComputedStyle(e);return{bg:s.backgroundColor,border:s.borderTopWidth,h:e.getBoundingClientRect().height}});assert.equal(surface.bg,'rgb(229, 229, 229)');assert.equal(surface.border,'0px');assert.ok(surface.h>=(width<=600?44:36));}
   geometryCases.push({width,height,section,period,...baseline});
  }
  await dialog.getByRole('navigation',{name:'资产分析分类'}).getByRole('button',{name:'配置分析',exact:true}).click();const cards=await dialog.locator('.asset-analysis-account-grid').evaluateAll(grids=>grids.flatMap(g=>{const max=Math.max(...getComputedStyle(g).gridTemplateColumns.split(' ').map(parseFloat));return [...g.children].map(e=>({width:e.getBoundingClientRect().width,column:max}))}));assert.ok(cards.every(c=>c.width<=c.column+1),'account card padding stays inside its grid column');
  await dialog.locator('.asset-analysis-sources > summary').click();await dialog.locator('[data-reading-source] details > summary').first().click();
  assert.ok(await dialog.evaluate(e=>e.scrollWidth<=e.clientWidth+1),'opened scope and frozen-source fingerprints never create a horizontal analysis scroller');
  await dialog.locator('[data-reading-source] details > summary').first().click();await dialog.locator('.asset-analysis-sources > summary').click();
  await dialog.evaluate(e=>e.scrollTop=0);await page.waitForTimeout(50);await page.locator('#fixture-controls').evaluate(e=>e.style.visibility='hidden');await page.screenshot({path:path.join(qa,'asset-analysis-'+(width<=600?'outer':'inner')+'.png')});await page.locator('#fixture-controls').evaluate(e=>e.style.visibility='visible');
 }
 await page.setViewportSize({width:1200,height:800});await page.waitForTimeout(50);const ids=await page.evaluate(()=>window.fixture.ids);await dialog.locator('article').filter({hasText:ids[12]}).waitFor();
 const bounds=await dialog.boundingBox();await page.mouse.move(bounds.x+bounds.width*.65,bounds.y+bounds.height*.55);
 const readingRow=dialog.locator('article').filter({hasText:ids[12]});const initial=await readingRow.boundingBox();await page.mouse.wheel(0,initial.y-(await dialog.locator('.asset-analysis-toolbar').evaluate(e=>e.getBoundingClientRect().bottom))-8);await page.waitForTimeout(180);
 let target=await dialog.evaluate((root,id)=>{const clip=root.getBoundingClientRect(),line=root.querySelector('.asset-analysis-toolbar').getBoundingClientRect().bottom+16;return [...root.querySelectorAll('article')].find(e=>e.textContent.includes(id)&&e.getBoundingClientRect().bottom>line&&e.getBoundingClientRect().top<line+100)?.querySelector('small')?.textContent??null},ids[12]);
 if(!target?.includes(ids[12])){const geometry=await dialog.evaluate(root=>({scrollTop:root.scrollTop,clientHeight:root.clientHeight,scrollHeight:root.scrollHeight,rect:root.getBoundingClientRect().toJSON(),rows:[...root.querySelectorAll('article')].map(e=>({top:e.getBoundingClientRect().top,text:e.querySelector('small')?.textContent}))}));fs.writeFileSync(out,JSON.stringify({phase,pageErrors:errors,target,geometry,validBusinessRed:false},null,2));}
 assert.ok(target?.includes(ids[12]),'actual browser wheel reaches the twelfth immutable frozen record');await page.waitForTimeout(80);const before=await dialog.evaluate(root=>{const c=root.getBoundingClientRect();const a=[...root.querySelectorAll('article')].find(e=>e.textContent.includes('0000000000000000000000000000000d'));return{top:a.getBoundingClientRect().top-c.top,text:a.textContent};});
 await page.getByRole('button',{name:'重建同一来源',exact:true}).click();await dialog.locator('article').filter({hasText:ids[12]}).waitFor();await page.waitForTimeout(180);
 const after=await dialog.evaluate(root=>{const c=root.getBoundingClientRect();const a=[...root.querySelectorAll('article')].find(e=>e.textContent.includes('0000000000000000000000000000000d'));return{top:a.getBoundingClientRect().top-c.top,text:a.textContent};});

 assert.equal(errors.length,0);assert.equal(after.text,before.text);const readingEdge=await dialog.locator('.asset-analysis-toolbar').evaluate(e=>e.getBoundingClientRect().bottom-e.closest('.asset-visual-page').getBoundingClientRect().top);fs.writeFileSync(path.join(qa,'source-reader-position.json'),JSON.stringify({before,after,readingEdge,saved:await page.evaluate(()=>JSON.parse(localStorage.getItem('nanfeng.asset-analysis-reading.v1:reading-browser-owner')))},null,2));assert.ok(after.top>=readingEdge-1&&after.top<readingEdge+64,'same immutable source resumes below the fixed reading toolbar');
 const cases=['same immutable source across changed query clocks and current fingerprint'];
 const key='nanfeng.asset-analysis-reading.v1:reading-browser-owner';
 const saved=await page.evaluate(key=>JSON.parse(localStorage.getItem(key)),key);
 assert.equal(saved.source_id,ids[12]);assert.equal(saved.source_fingerprint,'d'.padStart(64,'0'));
 assert.deepEqual(Object.keys(saved).sort(),['kind','page','period','scope_fingerprint','section','source_fingerprint','source_id','version']);
 assert.match(saved.scope_fingerprint,/^[0-9a-f]{64}$/);assert.equal(saved.page,'asset-analysis');
 const edge=()=>dialog.locator('.asset-analysis-toolbar').evaluate(e=>e.getBoundingClientRect().bottom-e.closest('.asset-visual-page').getBoundingClientRect().top);
 const targetTop=()=>dialog.locator('article').filter({hasText:ids[12]}).evaluate(e=>e.getBoundingClientRect().top-e.closest('.asset-visual-page').getBoundingClientRect().top);
 if(phase==='regression'||phase==='boundaries'){
  await page.setViewportSize({width:412,height:740});await page.evaluate(()=>document.body.style.fontSize='26px');
  await page.getByRole('button',{name:'重建同一来源',exact:true}).click();await dialog.locator('article').filter({hasText:ids[12]}).waitFor();await page.waitForTimeout(150);assert.ok(await targetTop()>=(await edge())-1&&await targetTop()<(await edge())+64);assert.equal(await dialog.locator('article').filter({hasText:ids[12]}).evaluate(e=>e.textContent),before.text);
  cases.push('same source after real narrow viewport and larger-font remount');
  await page.getByRole('button',{name:'改变冻结来源',exact:true}).click();await dialog.locator('article').filter({hasText:ids[12]}).waitFor();await page.waitForTimeout(100);assert.ok(await targetTop()>(await edge())+100);cases.push('changed source fingerprint stays at fallback and does not page history');
  await page.getByRole('button',{name:'切换资料主人',exact:true}).click();await page.locator('.asset-more-actions > summary').waitFor();assert.equal(await page.getByRole('dialog').count(),0);cases.push('another owner cannot inherit the private reading page');
  await page.reload();await dialog.locator('article').filter({hasText:ids[12]}).waitFor();await page.getByRole('button',{name:'延后来源返回',exact:true}).click();
  await page.waitForFunction(()=>typeof window.fixture.delayedResolve==='function');const lateBounds=await dialog.boundingBox();await page.mouse.move(lateBounds.x+lateBounds.width*.6,lateBounds.y+lateBounds.height*.7);await page.mouse.wheel(0,180);await page.waitForTimeout(60);await page.evaluate(()=>window.fixture.delayedResolve());await dialog.locator('article').filter({hasText:ids[12]}).waitFor();await page.waitForTimeout(120);assert.ok(await targetTop()>(await edge())+100);cases.push('late source never overwrites a manual wheel gesture');
  await page.evaluate(({key,saved})=>localStorage.setItem(key,JSON.stringify({...saved,confirmed:true})),{key,saved});await page.reload();await dialog.locator('article').filter({hasText:ids[12]}).waitFor();await page.waitForTimeout(120);assert.ok(await targetTop()>(await edge())+100);cases.push('expanded storage schema cannot resume an anchor');
  await page.addInitScript(()=>{const get=Storage.prototype.getItem,set=Storage.prototype.setItem;Storage.prototype.getItem=function(k){if(k.startsWith('nanfeng.asset-analysis-reading.'))throw Error('isolated get failure');return get.call(this,k)};Storage.prototype.setItem=function(k,v){if(k.startsWith('nanfeng.asset-analysis-reading.'))throw Error('isolated set failure');return set.call(this,k,v)};});
  await page.reload();await dialog.locator('article').filter({hasText:ids[12]}).waitFor();await page.waitForTimeout(120);assert.ok(await targetTop()>(await edge())+100);await page.mouse.wheel(0,100);cases.push('location get and set failure leaves normal reading usable');
  const capability=await browser.newPage({viewport:{width:1200,height:800}});capability.setDefaultTimeout(6000);capability.on('pageerror',e=>errors.push(e.message));
  try{
   await capability.addInitScript(()=>Object.defineProperty(window.crypto,'subtle',{configurable:true,value:undefined}));
   await capability.goto('http://127.0.0.1:'+address.port+'/reading-qa.html');await capability.locator('.asset-more-actions > summary').click();await capability.getByRole('button',{name:'配置分析',exact:true}).click();await capability.getByRole('button',{name:'配置分析',exact:true}).click();await capability.getByRole('button',{name:'全部',exact:true}).click();
   await capability.getByRole('dialog').locator('article').filter({hasText:ids[12]}).waitFor();await capability.mouse.move(800,400);await capability.mouse.wheel(0,300);await capability.waitForTimeout(60);
   assert.equal(await capability.evaluate(k=>localStorage.getItem(k),key),null);assert.equal(await capability.locator('vite-error-overlay').count(),0);cases.push('missing SubtleCrypto disables location only and leaves reading usable');
  }finally{await capability.close();}
 }
 assert.equal(await page.locator('vite-error-overlay').count(),0);assert.equal(errors.length,0);
 assert.ok(await page.evaluate(()=>window.fixture.frozenBefore===window.fixture.frozenNow()));
 await dialog.getByRole('button',{name:'返回资产',exact:true}).click();await page.waitForTimeout(50);
 const overview=page.locator('.investment-main');await page.mouse.move(400,300);await page.mouse.wheel(0,40);await page.waitForTimeout(60);
 const more=page.locator('.asset-more-actions > summary');await more.scrollIntoViewIfNeeded();const origin=await overview.evaluate(e=>e.scrollTop);assert.ok(origin>0,'return case starts at a nonzero asset reading offset');
 await more.click();await page.getByRole('button',{name:'风险分析',exact:true}).click();await dialog.waitFor();await page.keyboard.press('Escape');await page.waitForTimeout(100);
 assert.equal(await dialog.count(),0);assert.ok(Math.abs(await overview.evaluate(e=>e.scrollTop)-origin)<=1);assert.equal(await more.evaluate(e=>document.activeElement===e),true);
 cases.push('explicit back and Escape restore the exact asset offset and More focus');
 const calls=await page.evaluate(()=>window.fixture.calls);assert.ok(calls.every(c=>['read','summary_history','portfolio_return_history_page'].includes(c)));
 const result={phase,cases,geometryCases,realChromiumLayout:true,normalAssetEntry:true,before,after,pageErrors:errors,wholeFrozenFixtureUnchanged:true,readOnlyFixtureRequests:true,phoneProof:false};
 fs.writeFileSync(out,JSON.stringify(result,null,2));console.log(JSON.stringify({phase,casesPassed:cases.length,realBrowserLayout:true,phoneProof:false}));
}finally{if(!fs.existsSync(out)&&page)fs.writeFileSync(out,JSON.stringify({phase,pageErrors:errors,title:await page.title(),visibleText:(await page.locator('body').innerText()).slice(0,1000),validBusinessRed:false},null,2));if(browser)await browser.close();if(server)await server.close();}
})().catch(e=>{console.error(e.stack);process.exitCode=1;});
