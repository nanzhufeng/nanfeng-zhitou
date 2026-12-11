import assert from 'node:assert/strict';
import {createRequire} from 'node:module';import {writeFileSync} from 'node:fs';import {createServer} from 'vite';
const require=createRequire(process.env.PLAYWRIGHT_PACKAGE??'C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json'),{chromium}=require('playwright');
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});let browser;const receipts=[];
try{await server.listen();browser=await chromium.launch({headless:true,executablePath:process.env.CHROME_BIN??'C:/Program Files/Google/Chrome/Application/chrome.exe'});
for(const[screen,width,height]of[['inner',814,839],['outer',413,896]]){
const context=await browser.newContext({viewport:{width,height},isMobile:true,hasTouch:true}),page=await context.newPage();
page.setDefaultTimeout(10000);
const origin='http://127.0.0.1:'+server.httpServer.address().port;
await page.route('**/*',route=>route.request().url().startsWith(origin+'/')?route.continue():route.abort());
await page.goto(origin+'/design/layout-regression.html');
const nav=page.getByRole('navigation',{name:'常用功能导航'}),rows=[];
for(const title of ['市场','自选','研究']){
 await nav.getByRole('button',{name:title,exact:true}).click();
 const header=page.locator('.investment-main > .investment-topbar');
 const categories=page.getByRole('navigation',{name:{市场:'市场分类',自选:'自选市场',研究:'研究分类'}[title],exact:true});
 await categories.waitFor();
 const [topbar,tabs]=await Promise.all([header.boundingBox(),categories.boundingBox()]);
 assert.ok(topbar&&tabs);
 const gap=tabs.y-topbar.y-topbar.height;
 assert.ok(gap>=-1&&gap<=8,JSON.stringify({title,topbar,tabs,gap}));
 assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth),false);
 rows.push({title,headerY:topbar.y,headerHeight:topbar.height,gap});
}
assert.ok(rows.every(row=>Math.abs(row.headerY-rows[0].headerY)<=1&&Math.abs(row.headerHeight-rows[0].headerHeight)<=1),JSON.stringify(rows));
await nav.getByRole('button',{name:'自选',exact:true}).click();await page.locator('.mobile-search-toggle').click();await page.getByRole('searchbox',{name:'搜索证券名称或代码'}).waitFor();
const search=await page.evaluate(()=>{
 const bounds=e=>{const {x,y,width,height,right,bottom}=e.getBoundingClientRect();return{x,y,width,height,right,bottom};};
 const root=document.querySelector('.security-search-add:not([hidden])');
 return {
  field:bounds(root.querySelector('.security-search-field')),
  back:bounds(root.querySelector('.security-search-cancel')),
  form:bounds(root.querySelector('form')),
  history:bounds(root.querySelector('.security-search-history h3')),
  discovery:bounds(root.querySelector('.security-search-discovery h3'))
 };
});
assert.ok(search.field.x>=10&&search.field.x<=20,JSON.stringify(search));
assert.ok(Math.abs((width-search.back.right)-search.field.x)<=1,JSON.stringify(search));
assert.equal(search.field.height,44);
assert.equal(search.back.height,44);
assert.ok(Math.abs(search.field.y-search.back.y)<=1,JSON.stringify(search));
assert.equal(search.history.x,search.field.x);
assert.equal(search.discovery.x,search.field.x);
assert.ok(search.history.y>=search.form.bottom&&search.discovery.y>search.history.y,JSON.stringify(search));
await page.getByRole('searchbox',{name:'搜索证券名称或代码'}).fill('Microsoft long name test');
const searchPage=page.getByRole('region',{name:'搜索添加自选',exact:true});
const results=await searchPage.locator('.security-search-results').boundingBox();
assert.ok(!results||Math.abs(results.x-search.field.x)<=1,JSON.stringify({search,results}));
await page.getByRole('button',{name:'返回自选',exact:true}).click();
await searchPage.waitFor({state:'hidden'});
await page.locator('.watchlist-confirmed-page').waitFor();
await nav.waitFor();
receipts.push({screen,rows,search});await context.close();}
writeFileSync(process.env.NANFENG_SEARCH_LAYOUT_REPORT??'../../.runtime/ui-implementation-20261014/compact-search-browser-20261022.json',JSON.stringify(receipts,null,2));console.log(JSON.stringify({passed:receipts.length,primaryHeadersAligned:true,searchInsets:true,searchReturn:true}));
}finally{await browser?.close();await server.close();}


