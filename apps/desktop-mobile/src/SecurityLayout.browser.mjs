import assert from 'node:assert/strict';
import fs from 'node:fs/promises';
import {fileURLToPath} from 'node:url';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json');
const {chromium}=require('playwright');
const server=await createServer({server:{host:'127.0.0.1',port:0,strictPort:false,watch:null,hmr:false}});let browser;
const output=new URL('../../../.runtime/ui-implementation-20261014/',import.meta.url),checks=[];
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const [screen,width,height] of [['inner',842,641],['outer',412,732],['narrow',320,640]]){
  const context=await browser.newContext({viewport:{width,height}}),page=await context.newPage(),errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/design/security-layout.html`);
  const geometry=()=>page.evaluate(()=>{const rect=selector=>{const e=document.querySelector(selector),r=e?.getBoundingClientRect();return r&&{x:r.x,y:r.y,w:r.width,h:r.height}};return {heading:rect('.security-page-heading'),primary:rect('.security-primary-tabs'),secondary:rect('.security-financial-tabs'),scroll:document.querySelector('.investment-main').scrollTop,overflow:document.documentElement.scrollWidth>innerWidth}});
  const root=await geometry();
  const headerFit=await page.locator('.security-page-heading').evaluate(e=>{const top=e.getBoundingClientRect().top,logo=e.querySelector('.security-title-identity > :first-child').getBoundingClientRect(),name=e.querySelector('h1').getBoundingClientRect(),back=e.querySelector('.security-back').getBoundingClientRect();return {top,logoTop:logo.top,nameTop:name.top,backWidth:back.width,backHeight:back.height}});
  assert.ok(headerFit.logoTop>=headerFit.top-1&&headerFit.nameTop>=headerFit.top-1,'stock identity stays within its shared heading');
  if(width<=600){assert.ok(headerFit.backWidth>=44&&headerFit.backHeight>=44,'outer stock back target is at least 44px');const metrics=await page.locator('.stock-overview-metrics > div').evaluateAll(rows=>rows.map(row=>{const r=row.getBoundingClientRect(),label=row.querySelector('span').getBoundingClientRect(),value=row.querySelector('strong').getBoundingClientRect();return {right:r.right,labelRight:label.right,valueRight:value.right,clipped:row.scrollWidth>row.clientWidth+1}}));assert.ok(metrics.every(m=>!m.clipped&&m.labelRight<=m.right+1&&m.valueRight<=m.right+1),'stock facts remain readable without crossing into neighboring facts');}
  const emptyPrice=page.locator('.stock-price-chart.is-empty');assert.ok((await emptyPrice.boundingBox()).height<=140,'missing price history stays compact');assert.equal(await emptyPrice.locator('.stock-price-plot').count(),0);
  const periods=page.getByRole('navigation',{name:'K线周期',exact:true});
  const periodRects=()=>periods.locator('button').evaluateAll(nodes=>nodes.map(e=>{const r=e.getBoundingClientRect();return [r.x,r.y,r.width,r.height]}));
  const periodBaseline=await periodRects();
  for(const label of ['日K','周K','月K']){await periods.getByRole('button',{name:label,exact:true}).click();assert.deepEqual(await periodRects(),periodBaseline,`${screen}/${label}: quote period geometry`);assert.equal(await periods.getByRole('button',{name:label,exact:true}).getAttribute('aria-pressed'),'true');}
  await page.getByRole('combobox',{name:'分钟周期',exact:true}).selectOption('1');assert.equal(await page.getByRole('combobox',{name:'复权方式',exact:true}).inputValue(),'none');
  if(width<=600)assert.ok(periodBaseline.every(r=>r[3]>=44));
  await page.screenshot({path:fileURLToPath(new URL(`security-shared-overview-${screen}.png`,output))});

  await page.locator('.security-primary-tabs button',{hasText:'财务',exact:true}).click();
  const baseline=await geometry();
  if(width<=600){const controls=await page.locator('nav.workspace-section-tabs:visible > button').evaluateAll(nodes=>nodes.map(e=>{const c=getComputedStyle(e,'::before');return {touch:e.getBoundingClientRect().height,inset:parseFloat(c.top)+parseFloat(c.bottom),radius:c.borderRadius}}));assert.ok(controls.every(c=>c.touch>=44&&c.inset>0&&c.touch-c.inset>=28),`${screen}: compact surfaces keep full touch targets ${JSON.stringify(controls)}`);assert.equal(new Set(controls.map(c=>c.radius)).size,1,'shared navigation has one selected surface geometry');}

  for(const [label,code] of [['盈利预期','earnings'],['每股现金质量','cash'],['财务报表','statements'],['财务指标','metrics'],['盈利预期','earnings']]){
   await page.locator('.security-financial-tabs button',{hasText:label,exact:true}).click();
   const state=await geometry();assert.deepEqual(state.heading,root.heading);assert.deepEqual(state.primary,root.primary);assert.deepEqual(state.secondary,baseline.secondary);assert.equal(state.overflow,false);assert.equal(state.scroll,0);
   if(code==='earnings'){
    const empty=page.locator('.earnings-step-chart.is-empty');assert.ok((await empty.boundingBox()).height<=140,'missing earnings history stays compact');assert.equal(await empty.locator('.earnings-chart-plot').count(),0);const y=await page.locator('.earnings-summary-grid > div').evaluateAll(nodes=>nodes.map(e=>Math.round(e.getBoundingClientRect().y)));assert.equal(new Set(y).size,width>600?1:2,'Earnings summary must use four columns on inner screen and two on outer');}
   if(code==='earnings'){
    const typography=await page.locator('.earnings-confirmed-view').evaluate(e=>{const heading=e.querySelector(':scope > h2'),chart=e.querySelector('.earnings-chart-title'),summary=e.querySelector('.earnings-summary-grid');return {title:getComputedStyle(heading).fontSize,chartTitle:getComputedStyle(chart).fontSize,chartMargin:getComputedStyle(chart).marginTop,chartGap:chart.getBoundingClientRect().top-chart.previousElementSibling.getBoundingClientRect().bottom}});
    assert.equal(typography.title,'16px',`${screen}: earnings module owns title size`);assert.equal(typography.chartTitle,'16px');assert.equal(typography.chartMargin,'14px');assert.ok(Math.abs(typography.chartGap-14)<1,JSON.stringify(typography));
   }
   if(code==='cash'){
    const headings=await page.locator('.cash-quality-confirmed-view h2').evaluateAll(nodes=>nodes.map(e=>({size:getComputedStyle(e).fontSize,margin:getComputedStyle(e).marginTop})));assert.ok(headings.every(h=>h.size==='16px'&&h.margin==='0px'),`${screen}: cash modules own title geometry ${JSON.stringify(headings)}`);
   }
   const active=page.locator('.security-financial-tabs button[aria-pressed="true"]');assert.equal(await active.innerText(),label);
   const style=await active.evaluate((e,compact)=>{const c=getComputedStyle(e,compact?'::before':null);return {background:c.backgroundColor,radius:c.borderRadius,color:getComputedStyle(e).color}},width<=600);assert.equal(style.background,'rgba(0, 0, 0, 0)','selection has no permanent gray background');assert.notEqual(style.color,await page.locator('.security-financial-tabs button:not([aria-pressed="true"])').first().evaluate(e=>getComputedStyle(e).color),'selected foreground remains distinct');
   await page.screenshot({path:fileURLToPath(new URL(`security-shared-${code}-${screen}.png`,output))});
   const trigger=page.getByRole('button',{name:label==='财务报表'?'查看财报来源与记录':label==='财务指标'?'核对指标口径与来源':'数据详情',exact:true});
   await trigger.scrollIntoViewIfNeeded();const before=await geometry();await trigger.click();await page.waitForTimeout(80);
   const source=page.getByRole('region',{name:label==='财务报表'?'财报来源与记录':label==='财务指标'?'财务指标口径与来源':'证券资料来源'});assert.equal(await source.isVisible(),true);
   const sourceHeading=await source.locator('h2').boundingBox();assert.ok(sourceHeading.y>=64&&sourceHeading.y<=100,JSON.stringify({screen,label,sourceHeading,geometry:await geometry()}));
   assert.equal(await source.locator('h2').evaluate(e=>e===document.activeElement),true);
   if(code==='earnings')await page.screenshot({path:fileURLToPath(new URL(`security-shared-sources-${screen}.png`,output))});
   await source.getByRole('button',{name:'返回原位置',exact:true}).click();await page.waitForTimeout(80);
   assert.equal(await source.isVisible(),false);const returned=await geometry();assert.ok(Math.abs(returned.scroll-before.scroll)<1);assert.equal(await active.innerText(),label);
   checks.push({screen,label,geometry:state,sourceReturn:true,originalScroll:before.scroll,returnedScroll:returned.scroll});
  }
  await page.locator('.security-primary-tabs button',{hasText:'概览',exact:true}).click();assert.deepEqual((await geometry()).heading,root.heading);assert.deepEqual(errors,[]);await context.close();
 }
 await fs.writeFile(new URL('security-shared-browser.json',output),JSON.stringify(checks,null,2));console.log(JSON.stringify({checks:checks.length,viewports:3,sourceOpenAndReturn:true,errors:0}));
}finally{await browser?.close();await server.close()}
