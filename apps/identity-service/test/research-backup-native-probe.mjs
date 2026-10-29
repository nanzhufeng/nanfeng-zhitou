import assert from 'node:assert/strict';
import {readFileSync,existsSync} from 'node:fs';
import {resolve,basename} from 'node:path';
import {readPdfFact} from './research-pdf-native-probe.mjs';
import {readDocxFact} from './research-docx-native-probe.mjs';
import {verifyResearchPublicationReopened} from './research-publication-native-probe.mjs';

async function settings({page,waitFor}){
 await page.evaluate(`document.querySelector('button[aria-label="设置"]').click()`);
 await waitFor(`!!document.querySelector('[aria-label="从已有备份恢复并审阅"]')`);
 await waitFor(`!![...document.querySelectorAll('[aria-label="从已有备份恢复并审阅"] button')].find(x=>x.textContent==='列出已恢复工作区'&&!x.disabled)`);
}
async function verifyResearch(context,saved,journey){
 const {page,waitFor,choose}=context;
 await page.evaluate(`document.querySelector('button[aria-label="公司研究"]').click()`);
 await waitFor(`!!document.querySelector('[aria-label="研究证券"] option[value="${saved.instrument}"]')`);
 assert.equal(await choose('[aria-label="研究证券"]',saved.instrument),true);
 await waitFor(`!!document.querySelector('[aria-label="当前证券研究档案"] [aria-label="研究正文 ${saved.id}"]')`);
 const original=await (saved.fact.archive_extraction.format==='pdf'?readPdfFact:readDocxFact)({...context,id:saved.id});
 assert.deepEqual(original.fact,saved.fact,'the restored archive must preserve every original byte and extraction position');
 assert.equal(original.visible,saved.visible);
 await verifyResearchPublicationReopened({...context,publicationVerificationLabel:'G14 research exact readback:'},saved,journey);
}
export async function runResearchBackupProbe(context,saved,journey,root){
 const {page,waitFor,click,fill}=context;
 await settings(context);
 const mainLocation=await page.evaluate(`document.querySelector('[aria-label="本地资料库状态"] .vault-location')?.textContent`);
 assert(mainLocation);
 assert.equal(await click('创建加密备份'),true);
 await waitFor(`document.querySelector('[aria-label="当前身份加密备份"] [role="status"]')?.textContent.includes('已生成加密备份包及恢复材料')`);
 const packagePath=await page.evaluate(`document.querySelector('[aria-label="当前身份加密备份"] .vault-location').textContent`);
 assert(resolve(packagePath).startsWith(resolve(root)+'\\'));
 assert(existsSync(packagePath));
 const material=await page.evaluate(`document.querySelector('input[aria-label="恢复材料"]').value`);
 assert(material.length>20,'backup must return recovery material without logging it');
 const encoded=readFileSync(packagePath).toString('base64');
 assert.equal(await page.evaluate(`(()=>{const input=document.querySelector('input[aria-label="选择已有加密备份"]');const transfer=new DataTransfer();transfer.items.add(new File([Uint8Array.from(atob(${JSON.stringify(encoded)}),x=>x.charCodeAt(0))],${JSON.stringify(basename(packagePath))}));input.files=transfer.files;input.dispatchEvent(new Event('change',{bubbles:true}));return input.files.length===1;})()`),true);
 assert.equal(await fill('[aria-label="单独保管的恢复码"]',material),true);
 await waitFor(`!![...document.querySelectorAll('[aria-label="从已有备份恢复并审阅"] button')].find(x=>x.textContent==='验证备份并预览'&&!x.disabled)`);
 assert.equal(await click('验证备份并预览'),true);
 try{await waitFor(`!!document.querySelector('[aria-label="恢复确认预览"]')`);}catch(error){
  console.log('G14 bounded recovery diagnostic:',await page.evaluate(`(()=>{const r=document.querySelector('[aria-label="从已有备份恢复并审阅"]');return {alerts:[...r.querySelectorAll('[role="alert"]')].map(x=>x.textContent),preview:!!r.querySelector('[aria-label="恢复确认预览"]'),code_empty:r.querySelector('[aria-label="单独保管的恢复码"]').value==='',buttons:[...r.querySelectorAll('button')].map(x=>({text:x.textContent,disabled:x.disabled}))};})()`));throw error;
 }
 assert.equal(await page.evaluate(`document.querySelector('[aria-label="单独保管的恢复码"]').value`),'');
 const target=await page.evaluate(`document.querySelector('[aria-label="恢复确认预览"] .hint').textContent.replace(/^新目标：/,'')`);
 assert(resolve(target).startsWith(resolve(root)+'\\'));
 assert.notEqual(target,mainLocation);
 assert.equal(existsSync(target),false,'preview must not publish the recovery workspace');
 const summary=await page.evaluate(`document.querySelector('[aria-label="恢复预检研究摘要"]').textContent`);
 assert.match(summary,/研究原件 1 · 研究证据 2 · 研究候选 2 · 正式研究版本 2 · 研究决策 0 · 研究报告缓存 \d+/);
 assert(!summary.includes('未提供'));
 assert.equal(await page.evaluate(`[...document.querySelectorAll('[aria-label="恢复确认预览"] button')].find(x=>x.textContent==='确认恢复并打开只读工作区').disabled`),true);
 await page.evaluate(`document.querySelector('[aria-label="恢复确认预览"] input[type=checkbox]').click()`);
 assert.equal(await click('确认恢复并打开只读工作区'),true);
 await waitFor(`document.querySelector('[aria-label="本地资料库状态"]')?.textContent.includes('已打开 · 只读恢复工作区')`);
 assert.equal(await page.evaluate(`document.querySelector('[aria-label="本地资料库状态"] .vault-location').textContent`),target);
 assert.equal(await page.evaluate(`document.querySelector('[aria-label="已打开恢复库研究摘要"] p').textContent`),summary);
 await verifyResearch(context,saved,journey);
 assert.equal(await page.evaluate(`!!document.querySelector('[aria-label="本人研究候选录入"]')`),false,'restored research cannot offer writable candidates');
 console.log('G14 isolated research recovery:',JSON.stringify({format:saved.fact.archive_extraction.format,originals:1,evidence:2,publications:2,exact_original:true,exact_sources:true,exact_frozen_body:true,readonly:true}));
 return {target,mainLocation,id:basename(target),summary};
}
export async function verifyResearchBackupReopened(context,saved,journey,recovery){
 const {page,waitFor,click}=context;
 await settings(context);
 assert.equal(await click('列出已恢复工作区'),true);
 await waitFor(`!![...document.querySelectorAll('[aria-label="从已有备份恢复并审阅"] button')].find(x=>x.textContent==='打开恢复工作区 ${recovery.id.slice(0,8)}'&&!x.disabled)`);
 assert.equal(await click(`打开恢复工作区 ${recovery.id.slice(0,8)}`),true);
 await waitFor(`document.querySelector('[aria-label="本地资料库状态"]')?.textContent.includes('已打开 · 只读恢复工作区')`);
 assert.equal(await page.evaluate(`document.querySelector('[aria-label="本地资料库状态"] .vault-location').textContent`),recovery.target);
 assert.equal(await page.evaluate(`document.querySelector('[aria-label="已打开恢复库研究摘要"] p').textContent`),recovery.summary);
 await verifyResearch(context,saved,journey);
 await settings(context);
 assert.equal(await click('返回当前账本'),true);
 await waitFor(`document.querySelector('[aria-label="本地资料库状态"]')?.textContent.includes('已打开 · 可写')`);
 assert.equal(await page.evaluate(`document.querySelector('[aria-label="本地资料库状态"] .vault-location').textContent`),recovery.mainLocation);
 await verifyResearch(context,saved,journey);
 console.log('G14 normal reopen and return:',JSON.stringify({same_workspace:true,exact_reopened:true,original_library_unchanged:true}));
}
