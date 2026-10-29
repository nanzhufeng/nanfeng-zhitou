import assert from 'node:assert/strict';
import {spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';

const modules=[['overview','首页'],['holdings','投资终端'],['funds','基金中心'],['portfolio','组合'],['market','市场观察台'],['research','公司研究'],['valuation','估值'],['opportunities','机会观察'],['journal','投资日志与会议'],['alerts','提醒中心'],['settings','设置']];
const originalText='G07 isolated source.\nOriginal text retained across all eleven modules.\n';
const originalSource='synthetic://g07/minimum-window/original';
let controlBounds=[];

async function route({page,waitFor,choose},id){
  assert.equal(await choose('select[aria-label="切换功能模块"]',id),true);
  await waitFor(`document.querySelector('select[aria-label="切换功能模块"]')?.value===${JSON.stringify(id)} && document.querySelector('button[aria-label=${JSON.stringify(modules.find(x=>x[0]===id)[1])}]')?.getAttribute('aria-current')==='page'`);
}

async function openDetailsFor(page,selector){
  return page.evaluate(`(()=>{const e=document.querySelector(${JSON.stringify(selector)});if(!e)return false;const chain=[];for(let p=e;p;p=p.parentElement)if(p.tagName==='DETAILS')chain.push(p);for(const d of chain.reverse())if(!d.open)d.querySelector(':scope > summary').click();return e.checkVisibility();})()`);
}

// DOM activation is deliberate: this measures scrolling/layout of the native WebView,
// and does not claim an OS mouse-click or system-DPI variation.
async function reachable(page,selector,index=0,text=null){
  const result=await page.evaluate(`(()=>{const e=[...document.querySelectorAll(${JSON.stringify(selector)})].filter(e=>e.checkVisibility()&&(${JSON.stringify(text)}===null||e.textContent.trim()===${JSON.stringify(text)}))[${index}];if(!e)return {missing:${JSON.stringify(selector)}};e.scrollIntoView({block:'center',inline:'nearest',behavior:'instant'});const r=e.getBoundingClientRect();let clips=[];for(let p=e.parentElement;p;p=p.parentElement){const c=getComputedStyle(p),b=p.getBoundingClientRect();if(/hidden|clip|auto|scroll/.test(c.overflowX)&& (r.left<b.left-1||r.right>b.right+1))clips.push(p.className||p.tagName);if(/hidden|clip|auto|scroll/.test(c.overflowY)&& (r.top<b.top-1||r.bottom>b.bottom+1))clips.push(p.className||p.tagName);}return {label:e.getAttribute('aria-label')||e.textContent.trim().slice(0,70),left:r.left,right:r.right,top:r.top,bottom:r.bottom,width:r.width,height:r.height,viewport:[innerWidth,innerHeight],bodyWidth:document.body.scrollWidth,clips,disabled:!!e.disabled};})()`);
  assert.ok(!result.missing,JSON.stringify(result));
  assert.ok(result.width>0&&result.height>0&&result.left>=-1&&result.right<=result.viewport[0]+1&&result.top>=-1&&result.bottom<=result.viewport[1]+1&&!result.clips.length,`clipped control: ${JSON.stringify(result)}`);
  assert.ok(result.bodyWidth<=result.viewport[0]+1,`horizontal page overflow: ${JSON.stringify(result)}`);
  controlBounds.push({selector,index,...result});
  return result;
}

function nativeGeometry(pid){
  const script=`Add-Type -TypeDefinition 'using System;using System.Runtime.InteropServices;public class G07Rect{[StructLayout(LayoutKind.Sequential)]public struct R{public int L,T,Ri,B;}[DllImport("user32.dll")]public static extern bool GetWindowRect(IntPtr h,out R r);[DllImport("user32.dll")]public static extern bool GetClientRect(IntPtr h,out R r);[DllImport("user32.dll")]public static extern uint GetDpiForWindow(IntPtr h);}';$p=Get-Process -Id ${pid};$w=New-Object G07Rect+R;$c=New-Object G07Rect+R;[void][G07Rect]::GetWindowRect($p.MainWindowHandle,[ref]$w);[void][G07Rect]::GetClientRect($p.MainWindowHandle,[ref]$c);@{outer=@($w.L,$w.T,$w.Ri,$w.B);client=@($c.L,$c.T,$c.Ri,$c.B);dpi=[G07Rect]::GetDpiForWindow($p.MainWindowHandle);responding=$p.Responding}|ConvertTo-Json -Compress`;
  const r=spawnSync('powershell.exe',['-NoProfile','-NonInteractive','-Command',script],{windowsHide:true,encoding:'utf8',timeout:15000});
  assert.equal(r.status,0,r.stderr);const g=JSON.parse(r.stdout.trim());
  assert.equal(g.outer[2]-g.outer[0],600);assert.equal(g.outer[3]-g.outer[1],500);assert.equal(g.responding,true);return g;
}

async function eleven(ctx){
  const result=[];
  for(const [id,label]of modules){
    await route(ctx,id);
    await reachable(ctx.page,'select[aria-label="切换功能模块"]');
    const end=await ctx.page.evaluate(`(()=>{const xs=[...document.querySelectorAll('.investment-workspace h2,.investment-workspace h3,.investment-workspace summary')].filter(e=>e.checkVisibility());return xs.length-1;})()`);
    assert.ok(end>=0,`missing module terminal: ${label}`);
    const bounds=await reachable(ctx.page,'.investment-workspace h2,.investment-workspace h3,.investment-workspace summary',end);
    result.push({id,label,terminal:bounds.label,bounds});
  }
  return result;
}

async function readOriginal(ctx,id){
  const selector=`details[aria-label="研究正文 ${id}"]`;
  await ctx.waitFor(`!!document.querySelector(${JSON.stringify(selector)})`);
  assert.equal(await openDetailsFor(ctx.page,selector),true);
  const pre=`[aria-label="研究正文内容 ${id}"] pre`;
  await ctx.waitFor(`document.querySelector(${JSON.stringify(pre)})?.innerText.includes('Original text retained')`);
  const visible=await ctx.page.evaluate(`document.querySelector('[aria-label="研究正文内容 ${id}"]')?.innerText`);
  assert.ok(visible.includes(originalSource));
  const text=await ctx.page.evaluate(`document.querySelector(${JSON.stringify(pre)})?.textContent`);
  assert.equal(text,originalText);
  await reachable(ctx.page,pre);
  const fact=await ctx.page.evaluate(`JSON.parse([...document.querySelector(${JSON.stringify(selector)}).parentElement.children].find(e=>e.tagName==='PRE').textContent)`);
  assert.equal(Buffer.from(fact.document).toString('utf8'),originalText);
  assert.equal(fact.document_sha256,createHash('sha256').update(originalText).digest('hex'));
  return {visible,text,fact};
}

export async function runMinWindowProbe(ctx){
  controlBounds=[];
  ctx.resize();await ctx.waitFor('innerWidth<=620');
  const geometry=nativeGeometry(ctx.pid);
  const viewport=await ctx.page.evaluate('({width:innerWidth,height:innerHeight,dpr:devicePixelRatio})');
  // The cash form is a normal human-owned write path; retain every field through
  // all modules before preview/confirmation, then read the original source text.
  assert.equal(await ctx.fillLedger('现金变化','25'),true);
  assert.equal(await ctx.fillLedger('事件时点','2026-09-05T00:00'),true);
  assert.equal(await ctx.fillLedger('同一时点','1'),true);
  assert.equal(await ctx.fillLedger('来源依据','G07 isolated human cash source'),true);
  const formBefore=await ctx.page.evaluate(`[...document.querySelectorAll('.ledger-form input,.ledger-form select')].map(e=>({value:e.value,type:e.type}))`);
  const navigation=await eleven(ctx);
  await route(ctx,'holdings');
  assert.deepEqual(await ctx.page.evaluate(`[...document.querySelectorAll('.ledger-form input,.ledger-form select')].map(e=>({value:e.value,type:e.type}))`),formBefore);
  for(const selector of ['.ledger-form input','.ledger-form select']){
    const count=await ctx.page.evaluate(`[...document.querySelectorAll(${JSON.stringify(selector)})].filter(e=>e.checkVisibility()).length`);
    for(let i=0;i<count;i++)await reachable(ctx.page,selector,i);
  }
  await reachable(ctx.page,'.ledger-form + p + button');
  await ctx.page.evaluate(`document.querySelector('.ledger-form').closest('form').requestSubmit()`);
  await ctx.waitFor(`!!document.querySelector('.ledger-preview')`);
  await reachable(ctx.page,'.ledger-preview input[type=checkbox]');
  assert.equal(await ctx.page.evaluate(`document.querySelector('.ledger-preview input[type=checkbox]').checked`),false);
  await ctx.page.evaluate(`document.querySelector('.ledger-preview input[type=checkbox]').click()`);
  await reachable(ctx.page,'.ledger-preview button');
  assert.equal(await ctx.click('确认写入'),true);
  await ctx.waitFor(`!document.querySelector('.ledger-preview')&&!!document.querySelector('.ledger-holdings-card details')`);
  await ctx.page.evaluate(`document.querySelector('.ledger-holdings-card details summary').click()`);
  await ctx.waitFor(`document.querySelector('.ledger-holdings-card details')?.innerText.includes('G07 isolated human cash source')`);
  const cashSource=await ctx.page.evaluate(`[...document.querySelectorAll('.ledger-holdings-card details p')].find(e=>e.innerText.includes('G07 isolated human cash source'))?.innerText`);
  assert.match(cashSource,/现金 25 USD/);
  await reachable(ctx.page,'.ledger-holdings-card details p',1);
  // Establish a synthetic security catalog and one synthetic imported trade via
  // the existing file review controls. No private JSON write or research template.
  await ctx.choose('select[aria-label="报表成交日期格式"]','rfc3339');
  const csv='Trades,Header,Reference,Symbol,Exchange,Currency,Side,Quantity,Price,Fee,Tax,TradeUTC,SettlementUTC,Description\nTrades,Data,G07,G07S,XNAS,USD,buy,1,1,0,0,2026-09-01T16:00:00Z,2026-09-02T20:00:00Z,synthetic\n';
  await ctx.page.evaluate(`(()=>{const input=document.querySelector('input[aria-label="选择 CSV 文件"]');const dt=new DataTransfer();dt.items.add(new File([${JSON.stringify(csv)}],'g07-synthetic.csv',{type:'text/csv'}));input.files=dt.files;input.dispatchEvent(new Event('change',{bubbles:true}));})()`);
  await ctx.waitFor(`document.querySelector('[aria-label="文件导入与对账"]')?.innerText.includes('g07-synthetic.csv')`);
  assert.equal(await ctx.click('建立该证券映射'),true);
  await ctx.waitFor(`!!document.querySelector('input[aria-label="市场代码 MIC"]')`);
  await ctx.fill('input[aria-label="市场代码 MIC"]','XNAS');
  await ctx.choose('select[aria-label="资产类型"]','stock');
  await ctx.choose('select[aria-label="交易时区"]','America/New_York');
  await ctx.fill('[aria-label="文件导入与对账"] fieldset input[type=datetime-local]','2026-01-01T00:00');
  await reachable(ctx.page,'[aria-label="文件导入与对账"] fieldset button');
  assert.equal(await ctx.click('确认建立证券映射'),true);
  await ctx.waitFor(`!!document.querySelector('select[aria-label="证券映射 G07S"] option:not([value=""])')`);
  const account=await ctx.page.evaluate(`document.querySelector('select[aria-label="账户映射 G07S"] option:not([value=""])').value`);
  const listing=await ctx.page.evaluate(`document.querySelector('select[aria-label="证券映射 G07S"] option:not([value=""])').value`);
  await ctx.choose('select[aria-label="账户映射 G07S"]',account);
  await ctx.choose('select[aria-label="证券映射 G07S"]',listing);
  assert.equal(await ctx.click('生成整文件预览'),true);
  await ctx.waitFor(`!!document.querySelector('[aria-label="文件确认预览"]')`);
  await ctx.fill('[aria-label="文件审阅理由"]','G07 isolated source review');
  await ctx.page.evaluate(`document.querySelector('[aria-label="文件确认预览"] input[type=checkbox]').click()`);
  assert.equal(await ctx.click('确认整文件写入'),true);
  await ctx.waitFor(`document.querySelector('[aria-label="文件导入与对账"] [role="status"]')?.innerText.includes('文件已确认')`);
  assert.match(await ctx.page.evaluate(`document.querySelector('[aria-label="文件导入与对账"] [role="status"]').innerText`),/(?:导入|新增)\s*1/);
  await route(ctx,'research');
  await ctx.waitFor(`!!document.querySelector('select[aria-label="研究证券"] option:not([value=""])')`);
  const instrument=await ctx.page.evaluate(`document.querySelector('select[aria-label="研究证券"] option:not([value=""])').value`);
  await ctx.choose('select[aria-label="研究证券"]',instrument);
  await ctx.waitFor(`[...document.querySelectorAll('[aria-label="本地研究证据链"] button')].some(e=>e.textContent.trim()==='新建研究'&&!e.disabled)`);
  assert.equal(await ctx.click('新建研究'),true);
  await ctx.waitFor(`!!document.querySelector('[aria-label="本人原报告录入"]')&&!document.querySelector('[aria-label="本人原报告录入"] fieldset')?.disabled`);
  assert.equal(await openDetailsFor(ctx.page,'[aria-label="原报告来源"]'),true);
  for(const [label,value]of [['原报告来源',originalSource],['原报告UTC发布时间','2026-09-01T00:00'],['原报告正文',originalText]]){
    const selector=`[aria-label="${label}"]`;assert.equal(await ctx.fill(selector,value),true);await reachable(ctx.page,selector);
  }
  const originalDraft=await ctx.page.evaluate(`[...document.querySelector('[aria-label="本人原报告录入"]').querySelectorAll('input,textarea,select')].map(e=>e.value)`);
  await route(ctx,'valuation');await route(ctx,'settings');await route(ctx,'funds');await route(ctx,'research');
  assert.deepEqual(await ctx.page.evaluate(`[...document.querySelector('[aria-label="本人原报告录入"]').querySelectorAll('input,textarea,select')].map(e=>e.value)`),originalDraft);
  await reachable(ctx.page,'[aria-label="本人原报告录入"] button');
  assert.equal(await ctx.click('生成原报告待核对内容'),true);
  await ctx.waitFor(`document.querySelector('textarea[aria-label="研究事实 JSON"]')?.value.includes('"kind": "original"')`);
  const fact=await ctx.page.evaluate(`JSON.parse(document.querySelector('textarea[aria-label="研究事实 JSON"]').value).fact`);
  assert.equal(Buffer.from(fact.document).toString('utf8'),originalText);
  await ctx.page.evaluate(`[...document.querySelectorAll('[aria-label="本地研究证据链"] label')].find(e=>e.textContent.includes('确认有本地存储展示权限')).querySelector('input').click()`);
  await reachable(ctx.page,'[aria-label="本地研究证据链"] input[type=checkbox]');
  assert.equal((await reachable(ctx.page,'[aria-label="本地研究证据链"] button',0,'保存研究事实')).disabled,false);
  assert.equal(await ctx.click('保存研究事实'),true);
  await ctx.waitFor(`document.querySelector('[aria-label="本地研究证据链"] [role="status"]')?.textContent.includes('研究事实已保存并精确重新读取')`);
  const source=await readOriginal(ctx,fact.id);
  assert.deepEqual(source.fact,fact);
  console.log('G07 minimum window:',JSON.stringify({geometry,viewport,navigation,controls:controlBounds,cashDraftRetained:true,researchDraftRetained:true,originalId:fact.id,sha256:createHash('sha256').update(originalText).digest('hex')}));
  return {instrument,id:fact.id,source,cashSource};
}

export async function verifyMinWindowReopened(ctx,saved){
  await route(ctx,'holdings');
  await ctx.waitFor(`!!document.querySelector('.ledger-holdings-card details')`);
  await ctx.page.evaluate(`document.querySelector('.ledger-holdings-card details summary').click()`);
  await ctx.waitFor(`document.querySelector('.ledger-holdings-card details')?.innerText.includes('G07 isolated human cash source')`);
  assert.equal(await ctx.page.evaluate(`[...document.querySelectorAll('.ledger-holdings-card details p')].find(e=>e.innerText.includes('G07 isolated human cash source'))?.innerText`),saved.cashSource);
  await route(ctx,'research');
  await ctx.waitFor(`!!document.querySelector('select[aria-label="研究证券"]')`);
  await ctx.choose('select[aria-label="研究证券"]',saved.instrument);
  await ctx.waitFor(`!!document.querySelector('details[aria-label="研究正文 ${saved.id}"]')`);
  assert.deepEqual(await readOriginal(ctx,saved.id),saved.source);
  console.log('G07 minimum window normal reopen:',JSON.stringify({id:saved.id,exactCashSource:true,exactOriginalText:true,exactOriginalFact:true,normalClose:true}));
}
