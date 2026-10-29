const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path');
const {pathToFileURL}=require('node:url'),{chromium}=require(process.argv[3]);
const app=path.resolve(__dirname,'..'),out=path.resolve(process.argv[2]);fs.mkdirSync(out,{recursive:true});
(async()=>{let server,browser,page;const cases=[];
 try{
  const {createServer}=await import(pathToFileURL(path.join(app,'node_modules/vite/dist/node/index.js')).href);
  server=await createServer({root:app,server:{host:'127.0.0.1',port:0,watch:null}});await server.listen();
  browser=await chromium.launch({headless:true,executablePath:process.argv[4]});
  for(const [screen,width,height] of [['inner',842,641],['outer',412,732],['narrow',320,732]])for(const mode of ['official','estimate','unknown','foreign']){
   page=await browser.newPage({viewport:{width,height}});page.setDefaultTimeout(6000);const errors=[];page.on('pageerror',e=>errors.push(e.message));
   await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/design/fund-reading.html?nav=${mode}`);
   const row=page.getByRole('button',{name:'查看合成基金持仓',exact:true}).first();await row.waitFor();await row.click();
   const nav=page.getByRole('region',{name:'净值与汇率',exact:true});await nav.waitFor();
   const field=label=>nav.locator('dl > div').filter({has:page.locator('dt',{hasText:new RegExp(`^${label}$`)})}).locator('dd');
   await nav.locator('.fund-holding-detail-source > summary').click();
   assert.equal(await field('基金类型').innerText(),'来源未提供');assert.equal(await field('QDII 类型与交易日时滞').innerText(),'来源未提供');
   await nav.locator('.fund-holding-detail-source > summary').click();
   assert.equal(await field('净值状态').innerText(),mode==='official'?'已披露净值':mode==='estimate'?'估算净值':'来源待核对');
   assert.equal(await nav.evaluate(e=>getComputedStyle(e).borderLeftWidth),'0px');
   const open=nav.getByRole('button',{name:'查看净值与汇率来源',exact:true});
   if(mode==='foreign'){assert.equal(await open.isDisabled(),true);assert.equal(await field('披露净值').innerText(),'未知 CNY');}
   else{
    if(mode!=='unknown'){assert.equal(await field(mode==='estimate'?'估算净值':'披露净值').innerText(),'3 CNY');assert.equal(await field('折算汇率').innerText(),'同币种，无需折算');}
    await open.scrollIntoViewIfNeeded();await open.evaluate(e=>{const m=e.closest('.investment-main'),n=document.querySelector('.mobile-bottom-nav').getBoundingClientRect();m.scrollTop+=e.getBoundingClientRect().top-(64+n.top)/2});await open.focus();
    const scroll=await page.locator('.investment-main').evaluate(e=>e.scrollTop),requests=await page.evaluate(()=>window.__fundReadingAudit.actions.length);
    await open.click();const reader=page.getByRole('region',{name:'持仓净值与汇率来源',exact:true});await reader.waitFor();
    assert.equal(await reader.locator('.fund-source-row-grid > article').count(),1);assert.equal(await nav.isVisible(),false);
    assert.equal(await reader.locator('h2').evaluate(e=>e===document.activeElement),true);
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);
    if(mode==='official'&&screen!=='narrow')await page.screenshot({path:path.join(out,`fund-nav-source-${screen}.png`)});
    await page.evaluate(()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true})));
    await nav.waitFor();assert.equal(await open.evaluate(e=>e===document.activeElement),true);assert.ok(Math.abs(await page.locator('.investment-main').evaluate(e=>e.scrollTop)-scroll)<2);
    assert.equal(await page.evaluate(()=>window.__fundReadingAudit.actions.length),requests,'source reading is local and read-only');
    if(mode==='official'){
     if(screen!=='narrow'){await nav.evaluate(e=>{const m=e.closest('.investment-main'),bar=document.querySelector('.investment-topbar').getBoundingClientRect();m.scrollTop+=e.getBoundingClientRect().top-bar.bottom-16});await page.screenshot({path:path.join(out,`fund-nav-detail-${screen}.png`)});}
     await page.getByRole('button',{name:'隐藏金额',exact:true}).click();assert.equal(await field('披露净值').innerText(),'•••• CNY');
     await open.scrollIntoViewIfNeeded();await open.click();await reader.waitFor();assert.match(await reader.innerText(),/••••/);assert.deepEqual(await reader.locator('dd').allTextContents(),['••••','••••']);
     await reader.getByRole('button',{name:'返回持仓详情',exact:true}).click();await nav.waitFor();
     // A report-currency change invalidates an open source reader before paint.
     await open.scrollIntoViewIfNeeded();await open.click();await reader.waitFor();
     await page.locator('.asset-more-actions > summary').click();await page.getByRole('button',{name:'来源与口径',exact:true}).click();
     await page.getByLabel('基金显示币种',{exact:true}).selectOption('USD');await page.waitForFunction(()=>!document.querySelector('.fund-holding-nav-reader'));
     await page.getByRole('button',{name:'返回基金汇总',exact:true}).click();
     await nav.waitFor();assert.equal(await field('报表币种').innerText(),'USD');assert.equal(await field('折算汇率').innerText(),'来源待核对');
    }
   }
   await page.getByRole('button',{name:'返回基金持仓',exact:true}).click();assert.equal(await row.evaluate(e=>e===document.activeElement),true);
   assert.equal(await page.evaluate(()=>window.__fundReadingAudit.reports.every(r=>JSON.stringify(r.value)===r.before)),true,'original reports unchanged');
   assert.equal(await page.evaluate(()=>window.__fundReadingAudit.actions.some(a=>!['summary_scope_view','summary_read','fund_orders_view','summary_history','portfolio_return_history_page'].includes(a))),false,'no financial writes');
   assert.deepEqual(errors,[]);cases.push({screen,mode,sourceReturn:true,immutableReports:true,noWrites:true});await page.close();page=null;
  }
  fs.writeFileSync(path.join(out,'fund-nav-browser.json'),JSON.stringify(cases,null,2));console.log(JSON.stringify({passed:cases.length,failed:0}));
 }catch(error){if(page)await page.screenshot({path:path.join(out,'fund-nav-failed.png')}).catch(()=>{});throw error;}
 finally{await browser?.close();await server?.close();}
})().catch(error=>{console.error(error);process.exitCode=1});
