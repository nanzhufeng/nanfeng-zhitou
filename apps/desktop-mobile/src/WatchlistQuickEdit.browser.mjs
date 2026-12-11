import assert from 'node:assert/strict';import{createRequire}from'node:module';import{createServer}from'vite';import{mkdirSync}from'node:fs';
const{chromium}=createRequire(process.env.PLAYWRIGHT_PACKAGE??'/Users/nanzhufeng/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright/package.json')('playwright');
const entry=`import React from'react';import{createRoot}from'react-dom/client';import{PreviewShell}from'/design/PreviewShell';import{OrdinaryWatchlist}from'/src/OrdinaryWatchlist';import{useOrdinaryWatchlist}from'/src/useOrdinaryWatchlist';import{writeOrdinaryWatchlist,readOrdinaryWatchlist,ordinaryWatchlistKey}from'/src/ordinaryWatchlistStore';import{writeWatchlistManagement,readWatchlistManagement,watchlistManagementKey}from'/src/watchlistManagementStore';const initial='account:quick-edit';if(localStorage.getItem(ordinaryWatchlistKey(initial))===null){[['MSFT','微软'],['GOOG','谷歌']].forEach(([symbol,name],i)=>writeOrdinaryWatchlist(localStorage,initial,i,{id:'US:'+symbol+':USD:stock',symbol,name,venue:'US',currency:'USD',kind:'stock'},true,100+i));writeWatchlistManagement(localStorage,initial,2,0,{type:'group-create',id:'core',name:'核心'});localStorage.setItem('original-research','retained research bytes')}window.managementWrites=0;window.listWrites=0;window.concurrentGroup=()=>{const view=readOrdinaryWatchlist(localStorage,initial),layout=readWatchlistManagement(localStorage,initial);writeWatchlistManagement(localStorage,initial,view.revision,layout.revision,{type:'group-rename',id:'core',name:'核心已更新'});window.dispatchEvent(new StorageEvent('storage',{key:watchlistManagementKey(initial),storageArea:localStorage}))};window.concurrentList=()=>{const view=readOrdinaryWatchlist(localStorage,initial);writeOrdinaryWatchlist(localStorage,initial,view.revision,{id:'US:AAPL:USD:stock',symbol:'AAPL',name:'苹果',venue:'US',currency:'USD',kind:'stock'},true,500);window.dispatchEvent(new StorageEvent('storage',{key:ordinaryWatchlistKey(initial),storageArea:localStorage}))};window.savedList=()=>readOrdinaryWatchlist(localStorage,initial);const put=Storage.prototype.setItem;Storage.prototype.setItem=function(k,v){if(k===ordinaryWatchlistKey(initial))window.listWrites++;if(k===watchlistManagementKey(initial)){if(window.failManagement)throw Error('隔离保存失败');window.managementWrites++}return put.call(this,k,v)};window.savedLayout=()=>readWatchlistManagement(localStorage,initial);const dirty=value=>window.quickDirty=value;function App(){const[scope,S]=React.useState(initial),[readonly,R]=React.useState(false),watchlist=useOrdinaryWatchlist(scope);window.switchOwner=()=>S('account:other');window.setReadonly=R;return <PreviewShell page="watchlist"><div className="workspace-domain-panel"><section className="workspace-page workspace-ordinary-page"><OrdinaryWatchlist namespace={scope} watchlist={{...watchlist,readonly}} active onResearch={()=>{}} onDraftChange={dirty}/></section></div></PreviewShell>}createRoot(document.getElementById('root')).render(<App/>);`;
const plugin={name:'quick-edit-public-fixture',resolveId:id=>id==='/@quick-edit.tsx'?id:null,load:id=>id==='/@quick-edit.tsx'?entry:null,configureServer(s){s.middlewares.use(async(req,res,next)=>{if(req.url!=='/quick-edit')return next();res.setHeader('Content-Type','text/html');res.end(await s.transformIndexHtml(req.url,'<meta name="viewport" content="width=device-width,initial-scale=1"><div id="root"></div><script type="module" src="/@quick-edit.tsx"></script>'))})}};
const artifactDir=process.env.QUICK_EDIT_ARTIFACT_DIR??'output/playwright/quick-edit';
const server=await createServer({plugins:[plugin],server:{host:'127.0.0.1',port:0,watch:null,hmr:false}});let browser;mkdirSync(artifactDir,{recursive:true});
try{await server.listen();browser=await chromium.launch({headless:true,executablePath:process.env.CHROME_BIN??'/Applications/Google Chrome.app/Contents/MacOS/Google Chrome'});for(const width of[360,413,842]){const context=await browser.newContext({viewport:{width,height:850},hasTouch:true}),page=await context.newPage(),errors=[];page.on('pageerror',e=>errors.push(e.message));await page.goto('http://127.0.0.1:'+server.httpServer.address().port+'/quick-edit');const row=()=>page.locator('[data-security-id="US:MSFT:USD:stock"]'),dialog=()=>page.getByRole('dialog',{name:/^自选操作 · /});await row().waitFor();
// A short tap still opens the original security page.
await row().click();await page.locator('.ordinary-watchlist.has-overview').waitFor();await page.getByRole('button',{name:'返回自选列表',exact:true}).click();
// Movement cancels the pending long press, with no editor or write.
await row().dispatchEvent('pointerdown',{pointerId:7,isPrimary:true,button:0,clientX:80,clientY:200,pointerType:'touch'});await row().dispatchEvent('pointermove',{pointerId:7,isPrimary:true,clientX:80,clientY:225,pointerType:'touch'});await page.waitForTimeout(520);await row().dispatchEvent('pointercancel',{pointerId:7});assert.equal(await page.locator('dialog[open]').count(),0);assert.equal(await page.evaluate(()=>window.managementWrites),0);
// Real held input opens one modal and suppresses the release click.
const box=await row().boundingBox();
await page.mouse.move(box.x+80,box.y+20);await page.mouse.down();await page.waitForTimeout(520);await page.mouse.up();
await dialog().waitFor();
const menu=await dialog().evaluate(d=>{
 const r=d.getBoundingClientRect(),h=d.querySelector('h2').getBoundingClientRect();
 return {overflows:d.scrollWidth>d.clientWidth,center:r.left+r.width/2,title:h.left+h.width/2};
});
assert.ok(!menu.overflows&&Math.abs(menu.center-menu.title)<1,JSON.stringify(menu));
assert.equal(await dialog().getByRole('heading',{name:'微软',exact:true}).count(),1);
assert.deepEqual(await dialog().locator('.quick-edit-menu-row > span').allTextContents(),['移出自选','修改分组','编辑自选','备注']);
assert.equal(await dialog().getByRole('textbox').count(),0);
assert.equal(await dialog().getByRole('checkbox').count(),0);
if(process.argv.includes('--capture'))await page.screenshot({path:artifactDir+'/'+width+'.jpg',type:'jpeg'});
// The finger that opened the menu can end over an action without highlighting or selecting it.
const opening=await dialog().evaluate(async d=>{
 const row=d.querySelector('.quick-edit-remove'),r=row.getBoundingClientRect();
 return {x:r.x+10,y:r.y+r.height/2,focus:document.activeElement?.tagName,background:getComputedStyle(row).backgroundColor};
});
await page.mouse.move(opening.x,opening.y);
const incidentalHighlight=await dialog().locator('.quick-edit-remove').evaluate(row=>getComputedStyle(row).backgroundColor);
const surface=await dialog().boundingBox();
await page.mouse.click(surface.x+4,surface.y+surface.height/2);
assert.equal(await dialog().isVisible(),true,'blank space inside the card does not dismiss');
assert.ok(box.y+15<surface.y,'watchlist row lies behind the backdrop');
await page.mouse.move(box.x+24,box.y+15);
await page.mouse.down();
const waitsForRelease=await dialog().isVisible();
await page.mouse.up();
await dialog().waitFor({state:'hidden'});
assert.equal(await page.locator('.ordinary-watchlist.has-overview').count(),0,'backdrop click must not open the row below');
assert.deepEqual(await page.evaluate(()=>[window.listWrites,window.managementWrites]),[0,0]);
assert.deepEqual({focus:opening.focus,startBackground:opening.background,incidentalHighlight,waitsForRelease},{
 focus:'H2',startBackground:'rgba(0, 0, 0, 0)',incidentalHighlight:'rgba(0, 0, 0, 0)',waitsForRelease:true,
},'menu opens neutral and consumes the complete backdrop gesture');
const reopen=async()=>{await row().focus();await page.keyboard.press('Shift+F10');await dialog().waitFor();};
// Verify touch-generated backdrop clicks and preserve intentional keyboard navigation.
const cdp=await context.newCDPSession(page);
await cdp.send('Input.dispatchTouchEvent',{type:'touchStart',touchPoints:[{x:box.x+24,y:box.y+15}]});
await dialog().waitFor();
await cdp.send('Input.dispatchTouchEvent',{type:'touchEnd',touchPoints:[]});
const afterTouch=await dialog().evaluate(d=>({
 focus:document.activeElement?.tagName,
 focusedAction:d.contains(document.activeElement)&&document.activeElement.matches('button,input'),
 highlights:[...d.querySelectorAll('.quick-edit-menu-row,.quick-edit-pin')].map(row=>getComputedStyle(row).backgroundColor),
}));
assert.ok(!afterTouch.focusedAction&&afterTouch.highlights.every(value=>value==='rgba(0, 0, 0, 0)'),JSON.stringify(afterTouch));
await page.touchscreen.tap(box.x+24,box.y+15);
await dialog().waitFor({state:'hidden'});
assert.equal(await page.locator('.ordinary-watchlist.has-overview').count(),0);
assert.deepEqual(await page.evaluate(()=>[window.listWrites,window.managementWrites]),[0,0]);
await reopen();
const removeBox=await dialog().locator('.quick-edit-remove').boundingBox();
await page.mouse.move(removeBox.x+12,removeBox.y+removeBox.height/2);
await page.mouse.down();
await page.mouse.move(box.x+24,box.y+15,{steps:4});
await page.mouse.up();
assert.equal(await dialog().isVisible(),true,'dragging from inside to the backdrop is not a dismissal');
await page.keyboard.press('Escape');
await dialog().waitFor({state:'hidden'});
await reopen();
await page.keyboard.press('Tab');
assert.equal(await page.getByRole('button',{name:'关闭自选操作',exact:true}).evaluate(button=>document.activeElement===button),true);
await page.keyboard.press('Escape');
await dialog().waitFor({state:'hidden'});
assert.equal(await row().evaluate(button=>document.activeElement===button),true);
const openPage=async(title)=>{await dialog().getByRole('button',{name:new RegExp(`^${title}(?: 已填写)?$`)}).click();const panel=page.getByRole('dialog',{name:title,exact:true});await panel.waitFor();return panel;};
const close=async()=>{await page.getByRole('button',{name:'关闭自选操作',exact:true}).click();await page.locator('dialog[open]').waitFor({state:'hidden'});};
await reopen();
await dialog().getByRole('switch',{name:'置顶',exact:true}).click();
await dialog().waitFor({state:'hidden'});
assert.deepEqual(await page.evaluate(()=>window.savedLayout().pinned),['US:MSFT:USD:stock']);
await reopen();
const management=page.getByRole('region',{name:'自选管理'});
const beforeGroups=await page.evaluate(()=>window.managementWrites);
await dialog().getByRole('button',{name:'修改分组',exact:true}).click();
await management.getByRole('button',{name:'管理分组',exact:true,pressed:true}).waitFor();
await management.getByRole('button',{name:'新建分组',exact:true}).waitFor();
assert.equal(await page.locator('dialog[open]').count(),0);
assert.equal(await page.evaluate(()=>window.managementWrites),beforeGroups);
await management.getByRole('button',{name:'返回自选',exact:true}).click();
await management.waitFor({state:'hidden'});
await row().click({button:'right'});await dialog().waitFor();
const note=await openPage('备注');
await note.getByRole('textbox').fill('关注下次财报');
await note.getByRole('button',{name:'保存',exact:true}).click();
await note.waitFor({state:'hidden'});
await page.reload();
await reopen();
await openPage('备注');
assert.equal(await note.getByRole('textbox').inputValue(),'关注下次财报');
await note.getByRole('textbox').fill('取消这次修改');
await page.touchscreen.tap(box.x+24,box.y+15);
assert.equal(await note.getByRole('textbox').inputValue(),'取消这次修改','backdrop cannot discard a note draft');
await note.getByRole('button',{name:'取消',exact:true}).click();
await dialog().waitFor();
assert.equal(await page.evaluate(()=>window.savedLayout().notes['US:MSFT:USD:stock']),'关注下次财报');
await close();
await reopen();
await openPage('备注');
await note.getByRole('textbox').fill('旧列表快照的备注');
await page.evaluate(()=>window.concurrentList());
const staleListWrites=await page.evaluate(()=>window.managementWrites);
await note.getByRole('button',{name:'保存',exact:true}).click();
await note.getByText(/自选已变化/).waitFor();
assert.equal(await page.evaluate(()=>window.managementWrites),staleListWrites);
assert.equal(await page.evaluate(()=>window.savedLayout().notes['US:MSFT:USD:stock']),'关注下次财报');
await close();
// Delete requires a second confirmation; cancel never writes, confirm changes only the list.
const google=page.locator('[data-security-id="US:GOOG:USD:stock"]');await google.focus();await page.keyboard.press('Shift+F10');await dialog().waitFor();const beforeDelete=await page.evaluate(()=>({list:window.listWrites,management:window.managementWrites,revision:window.savedList().revision}));await dialog().getByRole('button',{name:'移出自选',exact:true}).click();const confirm=page.getByRole('dialog',{name:'移出自选',exact:true});await confirm.waitFor();await confirm.getByRole('button',{name:'取消',exact:true}).click();await dialog().waitFor();assert.equal(await page.evaluate(()=>window.listWrites),beforeDelete.list);await dialog().getByRole('button',{name:'移出自选',exact:true}).click();await confirm.getByRole('button',{name:'确认移出',exact:true}).click();await page.waitForFunction(()=>!document.querySelector('[data-security-id="US:GOOG:USD:stock"]'));assert.equal(await page.evaluate(()=>window.listWrites),beforeDelete.list+1);assert.equal(await page.evaluate(()=>window.savedList().revision),beforeDelete.revision+1);assert.equal(await page.evaluate(()=>window.managementWrites),beforeDelete.management);assert.equal(await page.evaluate(()=>localStorage.getItem('original-research')),'retained research bytes');
// Read-only views and ownership changes never reuse a pending timer or draft.
await page.evaluate(()=>window.setReadonly(true));await page.waitForFunction(()=>!document.querySelector('[data-security-id="US:MSFT:USD:stock"]').hasAttribute('aria-haspopup'));await row().focus();await page.keyboard.press('Shift+F10');assert.equal(await page.locator('dialog[open]').count(),0);await page.evaluate(()=>window.setReadonly(false));await page.waitForFunction(()=>document.querySelector('[data-security-id="US:MSFT:USD:stock"]').hasAttribute('aria-haspopup'));await row().focus();await page.keyboard.press('Shift+F10');await dialog().waitFor();await openPage('备注');await note.getByRole('textbox').fill('退出账号时未保存的备注');const ownerWrites=await page.evaluate(()=>window.managementWrites);await page.evaluate(()=>window.switchOwner());await page.waitForFunction(()=>!document.querySelector('dialog[open]'));assert.equal(await page.evaluate(()=>window.managementWrites),ownerWrites);assert.equal(await page.evaluate(()=>localStorage.getItem('original-research')),'retained research bytes');assert.deepEqual(errors,[]);await page.reload();
await reopen();
await dialog().getByRole('button',{name:'编辑自选',exact:true}).click();
await management.getByRole('button',{name:'编辑自选',exact:true,pressed:true}).waitFor();
assert.equal(await page.locator('dialog[open]').count(),0);
await context.close();}console.log('PASS 3 viewports: neutral menu and backdrop isolation with mouse/touch/keyboard, pin, direct group management and note editor, management, delete confirmation and readonly/owner isolation');}finally{await browser?.close();await server.close()}
