import assert from 'node:assert/strict';
import {writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {createServer} from 'vite';
const require=createRequire('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false}}),receipts=[],out='../../.runtime/ui-implementation-20261014/';let browser;
try{
 await server.listen();browser=await chromium.launch({headless:true,executablePath:'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const [screen,width,height] of [['inner',842,641],['outer',412,732],['narrow',320,732]]){
  const page=await browser.newPage({viewport:{width,height}}),errors=[];page.on('pageerror',e=>errors.push(e.message));page.setDefaultTimeout(10000);
  await page.addInitScript(()=>{const set=Storage.prototype.setItem;Storage.prototype.setItem=function(key,value){if(window.failDisplay&&key==='nanfeng.display.v1'){window.failDisplay=false;throw Error('isolated display storage failure')}return set.call(this,key,value)}});
  await page.goto(`http://127.0.0.1:${server.httpServer.address().port}/design/layout-regression.html`);
  await page.getByRole('button',{name:'打开个人中心',exact:true}).click();await page.getByRole('button',{name:'设置',exact:true}).click();
  const main=page.locator('.investment-main'),back=()=>page.getByRole('button',{name:'返回设置',exact:true}).click();
  const cards=async selector=>{
   const state=await page.locator(selector).evaluateAll(rows=>rows.map(e=>{const s=getComputedStyle(e),h=e.querySelector('.workspace-content-heading h2'),r=e.getBoundingClientRect();return {x:r.x,width:r.width,padding:s.paddingTop,radius:s.borderTopLeftRadius,title:getComputedStyle(h).fontSize}}));
   assert.ok(state.length);assert.ok(state.every(e=>e.title===(width>600?'18px':'16px')));assert.ok(state.every(e=>e.x===state[0].x&&e.width===state[0].width&&e.padding===state[0].padding&&e.radius===state[0].radius));return state;
  };
  await page.getByRole('button',{name:'外观与行情',exact:true}).click();const appearance=page.locator('.appearance-settings-view'),appearanceCards=await cards('.appearance-setting-surface');
  const themes=page.getByRole('group',{name:'主题色',exact:true}),geometry=()=>themes.getByRole('button').evaluateAll(items=>items.map(e=>{const r=e.getBoundingClientRect();return [r.x,r.y,r.width,r.height]}));
  const before=await geometry();for(const name of ['绿色','紫色','黑色','蓝色','粉色','黄色','橙色']){await themes.getByRole('button',{name,exact:true}).click();assert.deepEqual(await geometry(),before,'theme checks retain each control slot');assert.equal(await themes.locator('[aria-pressed=true]').evaluate(e=>getComputedStyle(e).backgroundColor),'rgb(229, 229, 229)');}
  await page.getByRole('group',{name:'界面密度',exact:true}).getByRole('button',{name:'紧凑',exact:true}).click();await page.getByRole('group',{name:'涨跌颜色',exact:true}).getByRole('button',{name:'绿涨红跌',exact:true}).click();
  assert.deepEqual(await page.evaluate(()=>JSON.parse(localStorage.getItem('nanfeng.display.v1'))),{theme:'orange',density:'compact',up:'green'});
  await page.evaluate(()=>window.failDisplay=true);await themes.getByRole('button',{name:'蓝色',exact:true}).click();await appearance.getByRole('alert').waitFor();assert.equal(await page.evaluate(()=>JSON.parse(localStorage.getItem('nanfeng.display.v1')).theme),'orange');assert.equal(await themes.getByRole('button',{name:'橙色',exact:true}).getAttribute('aria-pressed'),'true');
  await page.getByRole('button',{name:'恢复默认外观',exact:true}).click();assert.deepEqual(await page.evaluate(()=>JSON.parse(localStorage.getItem('nanfeng.display.v1'))),{theme:'orange',density:'comfortable',up:'red'});await main.evaluate(e=>e.scrollTop=0);await page.screenshot({path:out+`settings-appearance-${screen}.png`});
  await back();assert.equal(await page.getByRole('button',{name:'外观与行情',exact:true}).evaluate(e=>document.activeElement===e),true,'settings back returns to the exact index entry');await page.getByRole('button',{name:'通知设置',exact:true}).click();const notificationCards=await cards('.notification-settings-surface');assert.equal(notificationCards[0].padding,appearanceCards[0].padding);assert.equal(notificationCards[0].radius,appearanceCards[0].radius);
  assert.equal(await page.locator('.notification-permission-row dd').innerText(),'尚未读取');await page.screenshot({path:out+`settings-notifications-${screen}.png`});
  for(const name of ['提醒中心','后台任务']){
   const entry=page.locator('.notification-settings-entries > button').filter({hasText:name});await entry.scrollIntoViewIfNeeded();const origin=await main.evaluate(e=>e.scrollTop);await entry.click();await page.locator('.secondary-workspace-page > .workspace-page-heading').waitFor();
   await page.evaluate(()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true})));await entry.waitFor();assert.ok(Math.abs(await main.evaluate(e=>e.scrollTop)-origin)<=1);assert.equal(await entry.evaluate(e=>document.activeElement===e),true);
  }
  await back();assert.equal(await page.getByRole('button',{name:'通知设置',exact:true}).evaluate(e=>document.activeElement===e),true,'nested notification paths retain the parent index bookmark');await page.getByRole('button',{name:'返回个人中心',exact:true}).click();await page.getByRole('button',{name:'关于南枫智投',exact:true}).click();const about=page.getByRole('region',{name:'关于南枫智投',exact:true});
  assert.equal(await about.locator('.workspace-content-heading h2').count(),3);assert.deepEqual(await about.locator('.workspace-content-heading h2').evaluateAll(rows=>rows.map(e=>getComputedStyle(e).fontSize)),Array(3).fill(width>600?'18px':'16px'));
  const build=about.locator('.about-build-details');assert.equal(await build.getAttribute('open'),null);await build.locator(':scope > summary').click();assert.ok(await build.locator('.workspace-record-fields').isVisible());await build.locator(':scope > summary').click();
  await about.getByText('诊断预览',{exact:true}).click();const diagnostic=about.getByRole('textbox',{name:'可复制的诊断文本',exact:true});assert.equal(await diagnostic.getAttribute('readonly'),'');await about.getByText('诊断预览',{exact:true}).click();await main.evaluate(e=>e.scrollTop=0);await page.screenshot({path:out+`settings-about-${screen}.png`});
  await page.getByRole('button',{name:'返回个人中心',exact:true}).click();await page.getByRole('region',{name:'个人中心',exact:true}).waitFor();assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);assert.deepEqual(errors,[]);
  receipts.push({screen,appearanceCards,notificationCards,allThemes:true,actualDisplayWriterAndFailure:true,defaultRestored:true,notificationReturns:true,unknownPermission:true,aboutFieldsAndReadonlyDiagnostic:true});await page.close();
 }
 writeFileSync(out+'settings-presentation-pages-browser.json',JSON.stringify(receipts,null,2));console.log('PASS three widths: appearance saves/failure/reset, shared card geometry, notification nested returns and read-only About');
}finally{await browser?.close();await server.close();}
