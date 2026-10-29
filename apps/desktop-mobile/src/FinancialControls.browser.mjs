import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});
const cases=[['valuation',['估值模型']],['earnings',['盈利预期指标','盈利预期年度']],['cash-quality',['现金质量期间','每股趋势年限','每股趋势指标']]];
const receipts=[],errors=[];let browser;
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const [screen,width,height] of [['inner',842,641],['outer',412,732],['narrow',320,640]]){
  const page=await browser.newPage({viewport:{width,height}});page.on('pageerror',error=>errors.push(error.message));
  for(const [route,labels] of cases){
   await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/design/${route}.html`);
   if(route==='valuation'){
    const surface=await page.locator('.valuation-confirmed-summary').evaluate(e=>{const node=document.createElement('div');node.style.cssText='padding:var(--surface-pad);border-radius:var(--surface-radius)';e.append(node);const expected=getComputedStyle(node),actual=getComputedStyle(e),result={padding:actual.paddingLeft,radius:actual.borderTopLeftRadius,expectedPadding:expected.paddingLeft,expectedRadius:expected.borderTopLeftRadius};node.remove();return result});
    assert.equal(surface.padding,surface.expectedPadding);assert.equal(surface.radius,surface.expectedRadius,`${screen}/valuation uses shared surface radius`);
   }
   for(const label of labels){
    const nav=page.getByRole('navigation',{name:label,exact:true});await nav.waitFor();
    const geometry=()=>nav.evaluate(e=>{const r=e.getBoundingClientRect(),main=e.closest('.investment-main'),offset=main?.scrollTop??0;return {nav:[r.x,r.y+offset,r.width,r.height],buttons:[...e.querySelectorAll('button')].map(b=>{const q=b.getBoundingClientRect();return [q.x,q.y+offset,q.width,q.height]})}});
    const initial=await geometry(),choices=await nav.getByRole('button').allTextContents();
    for(const choice of choices){
     const button=nav.getByRole('button',{name:choice,exact:true});await button.click();
     assert.equal(await button.getAttribute('aria-pressed'),'true');assert.deepEqual(await geometry(),initial,`${screen}/${label}/${choice} moved or rewrapped controls`);
     await button.focus();await page.keyboard.press('Space');assert.deepEqual(await geometry(),initial,`${screen}/${label} keyboard resized controls`);
     const surface=await button.evaluate(e=>{const s=getComputedStyle(e),r=e.getBoundingClientRect();return {background:s.backgroundColor,color:s.color,weight:s.fontWeight,radius:s.borderRadius,shadow:s.boxShadow,height:r.height,clipped:e.scrollWidth>e.clientWidth+1}});
     assert.equal(surface.weight,'600');assert.equal(surface.background,'rgb(229, 229, 229)');assert.equal(surface.radius,'999px');assert.match(surface.shadow,/inset/);assert.equal(surface.clipped,false);
     if(width<=600)assert.ok(surface.height>=44,`${screen}/${label} touch control too small`);
    }
    assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false,`${screen}/${route} overflow`);
    receipts.push({screen,route,label,choices,...initial});
   }
   if(route==='cash-quality'&&screen!=='narrow')await page.screenshot({path:`../../.runtime/ui-implementation-20261014/financial-controls-cash-${screen}.png`,fullPage:true});
  }
  await page.close();
 }
 assert.deepEqual(errors,[]);writeFileSync('../../.runtime/ui-implementation-20261014/financial-controls-browser.json',JSON.stringify(receipts,null,2));console.log(`PASS ${receipts.length} control groups across three widths; layout previews only, no financial reads or writes`);
}finally{await browser?.close();await server.close();}
