import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire(process.env.PLAYWRIGHT_PACKAGE??'C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false}}),receipts=[],out=process.env.SETTINGS_EVIDENCE??'../../.runtime/ui-implementation-20261014/';let browser;
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:process.env.CHROME_BIN??'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const [screen,width,height] of [['inner',842,641],['outer',412,732],['narrow',320,732]]){
  const page=await browser.newPage({viewport:{width,height}}),errors=[];page.on('pageerror',e=>errors.push(e.message));page.setDefaultTimeout(10000);
  await page.addInitScript(()=>{const set=Storage.prototype.setItem;Storage.prototype.setItem=function(key,value){if(window.failDisplay&&key==='nanfeng.display.v1'){window.failDisplay=false;throw Error('isolated display storage failure')}return set.call(this,key,value)}});
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/design/layout-regression.html`);
  await page.locator('.mobile-bottom-nav').getByRole('button',{name:'资产',exact:true}).click();await page.getByRole('button',{name:'打开个人中心',exact:true}).click();await page.getByRole('button',{name:'设置',exact:true}).click();
  const centered=await page.locator('.workspace-page-heading h1').evaluate(e=>{const r=e.getBoundingClientRect();return Math.abs(r.x+r.width/2-innerWidth/2)<1});assert.equal(centered,true,'settings title is centered on the page');assert.equal(await page.locator('.confirmed-settings-page').evaluate(e=>getComputedStyle(e).backgroundColor),'rgb(245, 245, 245)');
  const main=page.locator('.investment-main'),back=()=>page.getByRole('button',{name:'返回设置',exact:true}).click();
  const cards=async selector=>{
   const state=await page.locator(selector).evaluateAll(rows=>rows.map(e=>{const s=getComputedStyle(e),h=e.querySelector('.workspace-content-heading h2'),r=e.getBoundingClientRect();return {x:r.x,width:r.width,padding:s.paddingTop,radius:s.borderTopLeftRadius,title:getComputedStyle(h).fontSize}}));
   assert.ok(state.length);assert.ok(state.every(e=>e.title===(width>600?'18px':'16px')));assert.ok(state.every(e=>e.x===state[0].x&&e.width===state[0].width&&e.padding===state[0].padding&&e.radius===state[0].radius));return state;
  };
  await page.getByRole('button',{name:'数据与同步',exact:true}).click();const sources=page.locator('.data-sync-settings-view');assert.equal(await sources.locator('button small').count(),0);assert.equal(await sources.locator('input:visible,select:visible').count(),0);assert.ok(await sources.locator('button').evaluateAll(es=>es.every(e=>e.querySelectorAll('svg').length===2)));await back();
  await page.getByRole('button',{name:'指标监测',exact:true}).click();const monitoring=page.locator('.monitoring-settings-view');assert.equal(await monitoring.locator('.monitoring-rule-status').isVisible(),false);assert.equal(await monitoring.locator('.monitoring-metric-entry small,.monitoring-task-entry small').count(),0);await monitoring.getByRole('button',{name:'阈值与规则',exact:true}).click();assert.equal(await monitoring.locator('.monitoring-rule-status').isVisible(),true);await monitoring.getByRole('button',{name:'返回指标监测',exact:true}).click();assert.equal(await monitoring.locator('.monitoring-rule-status').isVisible(),false);await back();
  await page.getByRole('button',{name:'外观与行情',exact:true}).click();const appearance=page.locator('.appearance-settings-view'),appearanceCards=await cards('.appearance-setting-surface');
  const themeEntry=page.locator('.settings-theme-entry'),themes=page.getByRole('dialog',{name:'主题色',exact:true});
  const geometry=()=>themeEntry.evaluate(e=>{const r=e.getBoundingClientRect();return [r.x,r.y,r.width,r.height]});const before=await geometry();
  for(const name of ['绿色','紫色','黑色','蓝色','粉色','黄色','橙色']){await themeEntry.click();assert.ok(!(await themes.evaluate(e=>getComputedStyle(e).boxShadow)).includes('0.133'),'theme modal uses quiet elevation');assert.equal(await themes.locator('[aria-pressed=true]').count(),1);await themes.getByRole('button',{name,exact:true}).click();assert.equal(await themes.count(),0,'choosing a color closes the picker');assert.match(await themeEntry.innerText(),new RegExp(name));assert.deepEqual(await geometry(),before,'picker retains a stable entry slot');assert.equal(await themeEntry.evaluate(e=>document.activeElement===e),true);}
  await themeEntry.click();await page.keyboard.press('Escape');assert.equal(await themes.count(),0);assert.equal(await themeEntry.evaluate(e=>document.activeElement===e),true);
  await themeEntry.click();await page.evaluate(()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true})));await themes.waitFor({state:'detached'});assert.equal(await themes.count(),0,'Android Back dismisses the picker without leaving appearance');
  await page.getByRole('group',{name:'界面密度',exact:true}).getByRole('button',{name:'紧凑',exact:true}).click();await page.getByRole('group',{name:'涨跌颜色',exact:true}).getByRole('button',{name:'绿涨红跌',exact:true}).click();
  assert.deepEqual(await page.evaluate(()=>JSON.parse(localStorage.getItem('nanfeng.display.v1'))),{theme:'orange',density:'compact',up:'green',skin:'copper'});
  await page.evaluate(()=>window.failDisplay=true);await themeEntry.click();await themes.getByRole('button',{name:'蓝色',exact:true}).click();await appearance.getByRole('alert').waitFor();assert.equal(await page.evaluate(()=>JSON.parse(localStorage.getItem('nanfeng.display.v1')).theme),'orange');assert.match(await themeEntry.innerText(),/橙色/);
  await page.getByRole('button',{name:'恢复默认外观',exact:true}).click();assert.deepEqual(await page.evaluate(()=>JSON.parse(localStorage.getItem('nanfeng.display.v1'))),{theme:'orange',density:'comfortable',up:'red',skin:'copper'});await main.evaluate(e=>e.scrollTop=0);await page.screenshot({path:out+`settings-appearance-${screen}.png`});
  await back();assert.equal(await page.getByRole('button',{name:'外观与行情',exact:true}).evaluate(e=>document.activeElement===e),true,'settings back returns to the exact index entry');await page.getByRole('button',{name:'通知设置',exact:true}).click();const notificationCards=await cards('.notification-settings-surface');assert.equal(notificationCards[0].padding,appearanceCards[0].padding);assert.equal(notificationCards[0].radius,appearanceCards[0].radius);
  assert.equal(await page.locator('.notification-permission-row dd').innerText(),'尚未读取');await page.screenshot({path:out+`settings-notifications-${screen}.png`});
  for(const name of ['提醒中心','后台任务']){
   const entry=page.locator('.notification-settings-entries > button').filter({hasText:name});await entry.scrollIntoViewIfNeeded();const origin=await main.evaluate(e=>e.scrollTop);await entry.click();await page.locator('.secondary-workspace-page > .workspace-page-heading').waitFor();
   await page.evaluate(()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true})));await entry.waitFor();assert.ok(Math.abs(await main.evaluate(e=>e.scrollTop)-origin)<=1);assert.equal(await entry.evaluate(e=>document.activeElement===e),true);
  }
  await back();assert.equal(await page.getByRole('button',{name:'通知设置',exact:true}).evaluate(e=>document.activeElement===e),true,'nested notification paths retain the parent index bookmark');await page.getByRole('button',{name:'返回个人中心',exact:true}).click();await page.getByRole('button',{name:'关于南枫智投',exact:true}).click();const about=page.getByRole('region',{name:'关于南枫智投',exact:true});
  assert.equal(await about.locator('.workspace-content-heading h2').count(),3);assert.deepEqual(await about.locator('.workspace-content-heading h2').evaluateAll(rows=>rows.map(e=>getComputedStyle(e).fontSize)),Array(3).fill(width>600?'18px':'16px'));
  assert.equal(await about.locator('details, textarea').count(),0);
  assert.ok(await about.getByText('构建基准 Commit',{exact:true}).isVisible());
  await main.evaluate(e=>e.scrollTop=0);await page.screenshot({path:out+`settings-about-${screen}.png`});
  await page.getByRole('button',{name:'返回个人中心',exact:true}).click();await page.getByRole('region',{name:'个人中心',exact:true}).waitFor();assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);assert.deepEqual(errors,[]);
  receipts.push({screen,appearanceCards,notificationCards,allThemes:true,actualDisplayWriterAndFailure:true,defaultRestored:true,notificationReturns:true,unknownPermission:true,aboutFieldsWithoutDiagnostics:true});await page.close();
 }
 writeFileSync(out+'settings-presentation-pages-browser.json',JSON.stringify(receipts,null,2));console.log('PASS three widths: appearance saves/failure/reset, shared card geometry, notification nested returns and read-only About');
}finally{await browser?.close();await server.close();}
