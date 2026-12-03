import assert from 'node:assert/strict';
import {mkdirSync,writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const {chromium}=createRequire(process.env.PLAYWRIGHT_PACKAGE??'C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json')('playwright');
const out=process.env.SETTINGS_EVIDENCE??'../../.runtime/settings-hierarchy/';
mkdirSync(out,{recursive:true});
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});let browser;const receipts=[];
try{await server.listen();browser=await chromium.launch({headless:true,executablePath:process.env.CHROME_BIN??'C:/Program Files/Google/Chrome/Application/chrome.exe'});
for(const width of [320,413,814]){
 const page=await browser.newPage({viewport:{width,height:896}});page.setDefaultTimeout(10000);const errors=[];page.on('pageerror',e=>errors.push(e.message));
 await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/design/layout-regression.html`);
 await page.locator('.investment-workspace').evaluate(e=>e.style.setProperty('--native-header-top','28px'));
 await page.locator('.mobile-bottom-nav').getByRole('button',{name:'资产',exact:true}).click();
 await page.getByRole('button',{name:'打开个人中心',exact:true}).click();
 const personal=await page.locator('.personal-center-heading').evaluate(e=>{const h=e.getBoundingClientRect(),r=e.querySelector('h1').getBoundingClientRect();return {top:h.y,center:r.x+r.width/2}});
 const card=page.locator('.personal-identity-card');await card.hover();assert.equal(await card.evaluate(e=>getComputedStyle(e).backgroundColor),'rgb(255, 255, 255)','account card stays pure white on hover');await card.focus();assert.equal(await card.evaluate(e=>getComputedStyle(e).backgroundColor),'rgb(255, 255, 255)','account card stays pure white on focus');assert.ok(personal.top>=28);assert.ok(Math.abs(personal.center-width/2)<1);await page.screenshot({path:out+`personal-safe-${width}.png`});
 await page.getByRole('button',{name:'设置',exact:true}).click();
 const inspect=async(label)=>{
  await page.locator('.investment-main').evaluate(e=>e.scrollTop=0);
  const state=await page.locator('.investment-main').evaluate(root=>{
   const visible=e=>!e.closest('[hidden]')&&e.getClientRects().length&&getComputedStyle(e).visibility!=='hidden';
   const headings=[...root.querySelectorAll('.workspace-page-heading')].filter(visible).map(e=>{const r=e.getBoundingClientRect(),t=e.querySelector('h1').getBoundingClientRect();return {title:e.textContent,top:r.y,center:t.x+t.width/2}});
   const cards=[...root.querySelectorAll('section,article,div,button')].filter(visible).filter(e=>getComputedStyle(e).boxShadow!=='none'&&!getComputedStyle(e).boxShadow.includes('inset')).map(e=>({class:e.className,shadow:getComputedStyle(e).boxShadow}));
   const outside=[...root.querySelectorAll('button,input,select,textarea')].filter(visible).filter(e=>{const r=e.getBoundingClientRect();return r.width>0&&(r.x<-.5||r.right>innerWidth+.5)}).map(e=>({tag:e.tagName,name:e.getAttribute('aria-label')||e.textContent,x:e.getBoundingClientRect().x,right:e.getBoundingClientRect().right}));
   return {headings,cards,outside,background:getComputedStyle(root).backgroundColor,scrollOverflow:root.scrollWidth>root.clientWidth+1};
  });
  assert.equal(state.headings.length,1,label+' owns one page header');assert.ok(state.headings[0].top>=28,label+' below native status bar');assert.ok(Math.abs(state.headings[0].center-width/2)<1,label+' centered title');assert.deepEqual(state.outside,[],label+' controls not clipped');assert.equal(state.scrollOverflow,false,label+' no horizontal content overflow');
  assert.ok(state.cards.every(c=>!c.shadow.includes('0.045')&&!c.shadow.includes('0.07')),label+' no primary card elevation');
  if(['外观与行情','数据与备份','通知设置'].includes(label))await page.screenshot({path:out+`settings-audit-${label}-${width}.png`});receipts.push({width,label,...state});
 };
 await inspect('设置');
 for(const label of ['账号与安全','隐私与授权','外观与行情','通知设置','数据与同步','数据与备份','指标监测','AI服务与模型']){
  await page.getByRole('button',{name:label,exact:true}).click();await inspect(label);
  if(label==='账号与安全')for(const child of ['登录设备','账号恢复']){await page.getByRole('button',{name:child,exact:false}).first().click();await inspect(child);await page.getByRole('button',{name:'返回设置',exact:true}).click();await page.getByRole('button',{name:'账号与安全',exact:true}).click();}
  if(label==='数据与同步'){
   await page.getByRole('button',{name:'盈透连接',exact:true}).click();await inspect('盈透连接');await page.getByRole('button',{name:'返回数据与同步',exact:true}).click();
   await page.getByRole('button',{name:'已归档来源',exact:true}).click();await inspect('已归档来源');await page.getByRole('button',{name:'返回数据与同步',exact:true}).click();
  }
  if(label==='指标监测'){await page.getByRole('button',{name:'阈值与规则',exact:true}).click();await inspect('阈值与规则');await page.getByRole('button',{name:'返回指标监测',exact:true}).click();}
  await page.getByRole('button',{name:'返回设置',exact:true}).click();
 }
 await page.getByRole('button',{name:'返回个人中心',exact:true}).click();assert.equal(await page.locator('.personal-center-heading h1').innerText(),'个人中心');assert.deepEqual(errors,[]);await page.close();
}
writeFileSync(out+'settings-all-levels.json',JSON.stringify(receipts,null,2));console.log(`PASS ${receipts.length} settings states: title safety/centering, clipping, quiet card elevation, nested return`);
}finally{await browser?.close();await server.close();}
