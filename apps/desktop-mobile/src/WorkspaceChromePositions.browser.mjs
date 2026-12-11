import assert from 'node:assert/strict';
import {mkdirSync,readFileSync,readdirSync,writeFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {join} from 'node:path';
import {createServer} from 'vite';

const {chromium}=createRequire(process.env.NANFENG_TEST_PLAYWRIGHT??process.env.PLAYWRIGHT_PACKAGE??'C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/package.json')('playwright');
const evidence=process.env.NANFENG_CHROME_OUTPUT??process.env.CHROME_EVIDENCE;
const server=await createServer({server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});
const safeTop=28;
const pages=readdirSync('design').filter(name=>name.endsWith('.html'));
const fixture=name=>JSON.parse(readFileSync(new URL('../tests/fixtures/'+name,import.meta.url),'utf8'));
const valuation=fixture('private-frozen-valuation151.json');
const journal=fixture('journal-review-native92.json');
const tranche={allocation:'1',max_price:'10',condition:'核对原始资料'};
const archivedValuation={boot:{securities:valuation.securities},reopened:{valuation_view:valuation.valuation_view}};
const fixtureByPage={
 'staged-reading.html':{__stagedReadFixture:{rule:{version:'price-budget-tranches-v1',tranches:[tranche]},rows:[{...tranche,amount:'100'}]}},
 'valuation-reading.html':{__valuationFixture:archivedValuation},
 'research-internal.html':{__internalFixture:archivedValuation,__internalDecisionFixture:{boot:archivedValuation.boot,reopened:journal.typed}},
 'journal-preview.html':{__journalPreviewFixture:{boot:archivedValuation.boot,references:archivedValuation.reopened,preview:{typed_decision_preview:{token:'layout-draft',draft:journal.typed.typed_decision_view.decisions[0].draft}}}},
};
const records=[];
const measure=page=>page.evaluate(top=>{
    document.documentElement.style.setProperty('--native-header-top',top+'px');
    const visible=node=>node.checkVisibility()&&!!node.getClientRects().length;
    const box=el=>{const {x,y,width,height}=el.getBoundingClientRect();return {x,y,width,height,cx:x+width/2,cy:y+height/2};};
    const issues=[];
    const headers=[];
    const checkHeading=(node,target,shared)=>{
     const name=target.textContent.trim()||target.getAttribute('aria-label');
     const header=box(node),title=box(target);
     if(Math.abs(header.cx-title.cx)>1)issues.push({name,kind:'title-center',delta:title.cx-header.cx});
     if(header.y>=0&&header.y<top-1)issues.push({name,kind:'safe-area',y:header.y});
     if(shared){
      if(Math.abs(header.y-top)>1||Math.abs(header.height-56)>1)issues.push({name,kind:'shell-position',y:header.y,height:header.height});
      const actions=[...node.querySelectorAll('.mobile-avatar,.research-topbar-more,.mobile-search-toggle,.topbar-meta>button')].map(box);
      if(actions.some(action=>Math.abs(action.cy-header.cy)>1))issues.push({name,kind:'action-alignment'});
     }
     headers.push(name);
    };
    for(const node of document.querySelectorAll('.investment-topbar[data-topbar-kind]')){
     const title=node.querySelector('.mobile-brand > :is(strong,button)');
     if(title&&visible(node))checkHeading(node,title,true);
    }
    for(const node of document.querySelectorAll('.workspace-page-heading,.workspace-section-heading[data-navigation-depth=detail],.security-page-heading,.watchlist-management-page > header')){
     const title=node.querySelector(':scope > :is(h1,h2,.security-title-identity)');
     if(title&&visible(node))checkHeading(node,title,false);
    }
    const searchForm=document.querySelector('.security-search-add:not([hidden]) > form');
    if(searchForm&&visible(searchForm)){
     const search=box(searchForm);
     if(search.y<top-1||search.x<0||search.x+search.width>innerWidth+1)issues.push({kind:'search-position',x:search.x,y:search.y});
     const field=box(searchForm.querySelector('.security-search-field'));
     const back=box(searchForm.querySelector('.security-search-cancel'));
     if(Math.abs(field.cy-back.cy)>1||field.height<43||back.height<43)issues.push({kind:'search-action-alignment',field,back});
    }
    let docks=0;
    for(const node of document.querySelectorAll('.mobile-bottom-nav')){
     if(!visible(node)||getComputedStyle(node).position!=='fixed')continue;
     const dock=box(node);
     if(Math.abs(dock.cx-innerWidth/2)>1||dock.y+dock.height>innerHeight+1)issues.push({kind:'dock-position',x:dock.x,y:dock.y});
     docks++;
    }
    return {headers,docks,issues};
   },safeTop);
let browser;
try{
 await server.listen();
 const origin='http://127.0.0.1:'+server.httpServer.address().port;
 const base=origin+'/design/';
 browser=await chromium.launch({headless:true,executablePath:process.env.NANFENG_CHROME??process.env.CHROME_BIN??'C:/Program Files/Google/Chrome/Application/chrome.exe'});
 for(const [width,height] of [[320,740],[413,947],[814,898],[1280,900]]){
  const context=await browser.newContext({viewport:{width,height},isMobile:width<1000,hasTouch:width<1000});
  for(const file of pages){
   const page=await context.newPage();
   page.setDefaultTimeout(8000);
   if(fixtureByPage[file])await page.addInitScript(data=>Object.assign(window,data),fixtureByPage[file]);
   const errors=[];
   page.on('pageerror',error=>errors.push(error.message));
   await page.route('**/*',route=>route.request().url().startsWith(origin+'/')?route.continue():route.abort());
   await page.goto(base+file);
   await page.locator('.workspace-product').first().waitFor().catch(error=>{throw new Error(`${file}/${width}: ${errors.join(' | ')} ${error.message}`);});
   const result=await measure(page);
   records.push({file,width,...result});
   await page.close();
  }
  if(width<1000){
   const page=await context.newPage();
   page.setDefaultTimeout(8000);
   await page.route('**/*',route=>route.request().url().startsWith(origin+'/')?route.continue():route.abort());
   await page.goto(base+'layout-regression.html');
   const dock=page.getByRole('navigation',{name:'常用功能导航'});
   const visit=label=>dock.getByRole('button',{name:label,exact:true}).click();
   const button=(name)=>page.getByRole('button',{name,exact:true});
   const record=async entry=>{records.push({entry,width,...await measure(page)});};
   const nativeBack=()=>page.evaluate(()=>window.dispatchEvent(new Event('nanfeng:android-back',{cancelable:true})));
   for(const label of ['首页','市场','自选','研究','资产']){
    await visit(label);
    await record(label);
   }
   await visit('首页');
   await button('打开提醒中心').click();
   await page.locator('.investment-workspace[data-page="alerts"]').waitFor();
   await record('首页 → 提醒中心');
   await nativeBack();
   await button('打开证券搜索').click();
   await page.getByRole('region',{name:'搜索添加自选',exact:true}).waitFor();
   await record('首页 → 证券搜索');
   await nativeBack();
   await visit('自选');
   await page.locator('.watchlist-toolbar-actions').getByRole('button',{name:'管理',exact:true}).click();
   await page.getByRole('region',{name:'自选管理',exact:true}).waitFor();
   await record('自选 → 管理');
   await button('返回自选').click();

   await visit('资产');
   await button('打开个人中心').click();
   await page.getByRole('heading',{name:'个人中心',exact:true}).waitFor();
   await record('资产 → 个人中心');
   await button('设置').click();
   await page.getByRole('heading',{name:'设置',exact:true}).waitFor();
   await record('个人中心 → 设置');
   for(const name of ['账号与安全','外观与显示','通知与后台','数据与备份','AI与服务','关于']){
    await button(name).click();
    await page.getByRole('heading',{name,exact:true,level:1}).waitFor();
    await record('设置 → '+name);
    await button('返回设置').click();
   }
   await page.close();
  }
  await context.close();
 }
 if(evidence){
  mkdirSync(evidence,{recursive:true});
  writeFileSync(join(evidence,'workspace-positions.json'),JSON.stringify(records,null,2));
 }
 const failures=records.filter(row=>row.issues.length);
 console.log(JSON.stringify({pages:pages.length,scenes:records.length,headers:records.flatMap(row=>row.headers).length,docks:records.reduce((count,row)=>count+row.docks,0),failedPages:[...new Set(failures.map(row=>row.file??row.entry))]}));
 assert.deepEqual(failures.map(({file,entry,width,issues})=>({page:file??entry,width,issues})),[]);
}finally{await browser?.close();await server.close();}
