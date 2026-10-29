import assert from 'node:assert/strict';
import {test} from 'node:test';
import {readFileSync} from 'node:fs';
import {createRequire} from 'node:module';
import {transformWithOxc} from 'vite';
const require=createRequire(import.meta.url);
const {chromium}=require('C:/Users/Administrator/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright');
test('real short viewport keeps a long editor and all five touch targets usable then restores original sizes',async()=>{
 const source=readFileSync(new URL('./InvestmentWorkspace.tsx',import.meta.url),'utf8');
 const functionSource=source.slice(source.indexOf('export function revealFocusedWorkspaceInput'),source.indexOf('\nfunction Icon'));
 const compiled=(await transformWithOxc(functionSource.replace('export function','function'),'workspace-focus.ts')).code;
 const css=readFileSync(new URL('./mobile-investment.css',import.meta.url),'utf8');
 const browser=await chromium.launch({executablePath:process.env.CHROME_PATH??'C:/Program Files/Google/Chrome/Application/chrome.exe',headless:true});
 try{
  const page=await browser.newPage({viewport:{width:797,height:797}});
  await page.setContent(`<style>${css}\nhtml,body{margin:0;height:100%}.workspace-main{height:100vh;display:grid;grid-template-rows:auto minmax(0,1fr) auto}.investment-topbar{height:74px;min-height:74px}.workspace-page{overflow:auto;min-height:0}label{display:block}textarea{display:block;box-sizing:border-box;width:100%;font:18px/1.3 sans-serif}</style><main id="root" class="investment-workspace workspace-product"><section class="workspace-main"><header class="investment-topbar"><button class="mobile-avatar">头像</button></header><div class="workspace-page"><div style="height:600px"></div><label>研究正文<textarea rows="6"></textarea></label><div style="height:600px"></div></div><nav class="mobile-bottom-nav">${['首页','市场','自选','研究','资产'].map(t=>`<button>${t}</button>`).join('')}</nav></section></main>`);
  await page.addScriptTag({content:compiled});
  const text='Unpublished synthetic text; preserve every character.\n'.repeat(30);
  await page.locator('textarea').fill(text);
  const geometry=()=>page.evaluate(()=>{const rect=e=>{const r=e.getBoundingClientRect();return{top:r.top,bottom:r.bottom,height:r.height,width:r.width}};const root=document.querySelector('#root'),input=root.querySelector('textarea'),nav=root.querySelector('nav');return{input:rect(input),header:rect(root.querySelector('header')),footer:rect(nav),buttons:[...nav.querySelectorAll('button')].map(e=>({text:e.textContent,...rect(e)})),value:input.value,start:input.selectionStart,end:input.selectionEnd,focused:document.activeElement===input,scroll:input.scrollTop}});
  await page.evaluate(()=>{document.querySelector('textarea').setSelectionRange(7,13);revealFocusedWorkspaceInput(document.querySelector('#root'))});
  const normal=await geometry();
  await page.setViewportSize({width:797,height:150});await page.evaluate(()=>revealFocusedWorkspaceInput(document.querySelector('#root')));
  const short=await geometry();assert.equal(short.value,text);assert.equal(short.start,7);assert.equal(short.end,13);assert.equal(short.focused,true);
  assert.ok(short.input.top>=short.header.bottom-1);assert.ok(short.input.bottom<=short.footer.top+1);assert.ok(short.input.height>=44);assert.ok(short.buttons.every(b=>b.height>=44));assert.deepEqual(short.buttons.map(b=>b.text),['首页','市场','自选','研究','资产']);
  await page.keyboard.press('Control+End');await page.keyboard.type('X');const edited=await geometry();assert.equal(edited.value,text+'X');assert.ok(edited.scroll>0,'the complete long text remains editable inside the constrained input');
  await page.setViewportSize({width:797,height:797});await page.evaluate(()=>revealFocusedWorkspaceInput(document.querySelector('#root')));const restored=await geometry();assert.equal(restored.input.height,normal.input.height);assert.equal(restored.header.height,normal.header.height);assert.deepEqual(restored.buttons.map(b=>b.height),normal.buttons.map(b=>b.height));assert.equal(restored.value,text+'X');
 }finally{await browser.close();}
});
