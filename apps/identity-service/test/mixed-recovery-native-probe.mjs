import assert from 'node:assert/strict';
import {readFileSync,existsSync} from 'node:fs';
import {resolve,basename} from 'node:path';
import {verifyDcfFormReopened} from './valuation-dcf-native-probe.mjs';

async function ready(c,label){await c.waitFor(`!![...document.querySelectorAll('.ledger-shell button')].find(x=>x.textContent.trim()===${JSON.stringify(label)}&&!x.disabled&&!x.closest('fieldset')?.disabled)`);assert.equal(await c.click(label),true);}
async function route(c,label){await c.page.evaluate(`document.querySelector('button[aria-label="${label}"]').click()`);}
async function settings(c){await route(c,'设置');await c.waitFor(`!![...document.querySelectorAll('[aria-label="从已有备份恢复并审阅"] button')].find(x=>x.textContent==='列出已恢复工作区'&&!x.disabled)`);}
// Independent public read only; every business write uses the normal GUI.
async function read(c,operation,expectedError=null){
 await c.page.evaluate(`(()=>{window.__mixedRead={pending:true};(async()=>{const invoke=window.__TAURI_INTERNALS__.invoke;const s=await invoke('identity_action',{request:{action:'boot'}});const r=await invoke('identity_action',{request:{action:'finance',key:s.profile.authority+'-'+s.profile.user_id,access_id:s.access_id,operation:${JSON.stringify(operation)}}});window.__mixedRead={pending:false,result:r};})().catch(e=>window.__mixedRead={pending:false,error:String(e)})})()`);
 await c.waitFor(`window.__mixedRead?.pending===false`);const r=await c.page.evaluate(`window.__mixedRead`);assert.equal(r.error,undefined);assert.equal(r.result.error,expectedError);if(expectedError)return;assert(r.result.finance);return r.result.finance;
}
async function objects(c,s){
 const term=await read(c,{action:'term_deposit_read',account:s.account});
 const fund=await read(c,{action:'fund_view'});
 const orders=await read(c,{action:'fund_orders_view'});
 const research=await read(c,{action:'research_view',selection:{...s.selection,thesis_id:s.dcf.source.thesis.frozen_candidate.thesis_id,branch:s.dcf.source.thesis.frozen_candidate.branch}});
 const valuation=await read(c,{action:'valuation_view',selection:s.selection});
 // Query clock is not a saved fact. Compare every other snapshot field exactly.
 assert(Number.isSafeInteger(term.snapshot.as_of_ms)&&term.snapshot.as_of_ms>0);
 const {as_of_ms,...snapshot}=term.snapshot;
 // These three read projections hash the query time into their input digest.
 // Saved fact digests, recorded times, sources and published versions stay intact.
 const stableProjection=p=>{assert(Number.isSafeInteger(p.as_of_ms));assert.match(p.input_fingerprint,/^[0-9a-f]{64}$/);const {as_of_ms,input_fingerprint,...value}=p;return value;};
 snapshot.view={...snapshot.view,positions:snapshot.view.positions.map(stableProjection)};
 assert(Number.isSafeInteger(orders.fund_orders_view.at_ms));
 const {at_ms,...fundOrders}=orders.fund_orders_view;
 fundOrders.rows=fundOrders.rows.map(row=>({...row,projection:row.projection.state==='ready'?{...row.projection,projection:stableProjection(row.projection.projection)}:row.projection}));
 const report=research.research_view.report;assert(Number.isSafeInteger(report.request.as_of_ms));assert.match(report.input_fingerprint,/^[0-9a-f]{64}$/);const {as_of_ms:reportTime,...request}=report.request;const {input_fingerprint:reportDigest,...stableReport}=report;research.research_view.report={...stableReport,request};
 return {snapshot,deposits:term.term_deposits,fund:fund.fund_view,fundOrders,research:research.research_view,valuation:valuation.valuation_view};
}
async function cash(c,amount,source,order='1'){
 await route(c,'投资终端');await c.waitFor(`!!document.querySelector('.ledger-form')&&!document.querySelector('.ledger-form')?.closest('fieldset')?.disabled`);
 for(const [label,value] of [['现金变化',amount],['事件时点','2026-09-20T00:00'],['同一时点的明确顺序',order],['来源依据',source]])assert.equal(await c.fillLedger(label,value),true);
 await c.page.evaluate(`document.querySelector('.ledger-form').closest('form').requestSubmit()`);await c.waitFor(`!!document.querySelector('.ledger-preview')`);
 await c.page.evaluate(`document.querySelector('.ledger-preview input[type=checkbox]').click()`);await ready(c,'确认写入');await c.waitFor(`!document.querySelector('.ledger-preview')`);
}
export async function prepareMixedRecovery(c,dcf){
 await route(c,'投资终端');await c.waitFor(`!!document.querySelector('select[aria-label="当前账户"] option:not([value=""])')`);
 const account=await c.page.evaluate(`document.querySelector('select[aria-label="当前账户"]').value`);
 const before=await read(c,{action:'term_deposit_read',account});assert(before.snapshot.trades.length>0,'mixed fixture must have confirmed security trades');
 await cash(c,'-100','Synthetic mixed term funding 100 USD');
 await route(c,'组合');await c.waitFor(`!!document.querySelector('[aria-label="定期存款"] select option:not([value=""])')`);
 await c.page.evaluate(`document.querySelector('[aria-label="定期存款"] details').open=true`);
 const funding=await c.page.evaluate(`[...document.querySelectorAll('[aria-label="定期存款"] select option')].find(x=>x.textContent.includes('100'))?.value`);assert(funding);
 assert.equal(await c.choose('[aria-label="定期存款"] select',funding),true);
 assert.equal(await c.fill('[aria-label="合同到期日（UTC 日期时间）"]','2026-11-01T00:00'),true);
 assert.equal(await c.fill('[aria-label="定期存款"] details input:not([type])','Synthetic mixed term contract; 100 USD; no supplied rate'),true);
 await c.page.evaluate(`document.querySelector('[aria-label="定期存款"] details input[type=checkbox]').click()`);await ready(c,'确认登记');await c.waitFor(`!!document.querySelector('[aria-label="定期存款"] article')`);
 await route(c,'基金中心');await c.waitFor(`!!document.querySelector('select[aria-label="本地基金账户"]')`);
 assert.equal(await c.fill('input[aria-label="基金账户本地别名"]','Synthetic mixed fund account'),true);
 await c.page.evaluate(`[...document.querySelectorAll('[aria-label="基金平台资料与只读对账"] label')].find(x=>x.textContent.includes('启用本地文件导入及本人手工抄录权限')).querySelector('input').click()`);
 assert.equal(await c.fill('input[aria-label="基金配置理由"]','Synthetic mixed recovery preparation'),true);
 await c.page.evaluate(`[...document.querySelectorAll('[aria-label="基金平台资料与只读对账"] label')].find(x=>x.textContent.includes('明确追加本地配置版本')).querySelector('input').click()`);await ready(c,'确认保存基金平台配置');await c.waitFor(`document.querySelector('select[aria-label="本地基金账户"]')?.value!=='new'`);
 await c.page.evaluate(`document.querySelector('[aria-label="手工抄录基金对账单"]').open=true`);
 for(const [label,value] of [['抄录基金标识','MIXED'],['抄录基金份额','10'],['抄录基金净值','2'],['抄录份额截止','2026-09-19'],['抄录净值日期','2026-09-19'],['抄录披露日期','2026-09-19'],['抄录原件来源','Synthetic mixed statement 10 units NAV 2 CNY']])assert.equal(await c.fill(`input[aria-label="${label}"]`,value),true);
 assert.equal(await c.choose('select[aria-label="抄录净值状态"]','confirmed'),true);
 await c.page.evaluate(`document.querySelectorAll('[aria-label="手工抄录基金对账单"] input[type=checkbox]').forEach(x=>x.click())`);await ready(c,'归档并预览手工抄录');await c.waitFor(`!!document.querySelector('[aria-label="基金声明确认预览"]')`);
 await c.page.evaluate(`document.querySelector('[aria-label="基金声明确认预览"] input[type=checkbox]').click()`);await ready(c,'明确确认基金声明');await c.waitFor(`!document.querySelector('[aria-label="基金声明确认预览"]')`);
 await c.page.evaluate(`document.querySelector('[aria-label="基金期初持仓登记"]').open=true`);await ready(c,'读取可登记的基金声明与期初历史');
 await c.waitFor(`!![...document.querySelectorAll('select[aria-label="基金期初来源"] option')].find(x=>x.textContent.includes('MIXED'))`);
 const source=await c.page.evaluate(`[...document.querySelectorAll('select[aria-label="基金期初来源"] option')].find(x=>x.textContent.includes('MIXED')).value`);assert.equal(await c.choose('select[aria-label="基金期初来源"]',source),true);
 assert.equal(await c.fill('input[aria-label="基金期初账面成本"]','18'),true);assert.equal(await c.fill('input[aria-label="基金期初成本依据"]','Synthetic mixed opening cost 18 CNY'),true);await ready(c,'预览基金期初持仓');await c.waitFor(`!!document.querySelector('[aria-label="基金期初候选预览"]')`);
 await c.page.evaluate(`document.querySelector('[aria-label="基金期初候选预览"] input[type=checkbox]').click()`);await ready(c,'保存期初候选并继续核对');await c.waitFor(`!!document.querySelector('[aria-label="待核对基金期初"]')`);await ready(c,'生成并预览本人期初核对');await c.waitFor(`!!document.querySelector('[aria-label="基金期初确认预览"]')`);
 assert.match(await c.page.evaluate(`document.querySelector('[aria-label="基金期初确认预览"]').innerText`),/10 份 · 成本 18/);await c.page.evaluate(`document.querySelector('[aria-label="基金期初确认预览"] input[type=checkbox]').click()`);await ready(c,'明确保存期初持仓');await c.waitFor(`document.querySelector('[aria-label="基金期初持仓登记"]')?.textContent.includes('本人期初持仓已确认并保存')`);
 if(!dcf)return {account}; // G10 shares only normal asset preparation, not research or recovery.
 const s={account,dcf,selection:{catalog:dcf.read.fact.frozen_candidate.scope.catalog,entity:dcf.read.fact.frozen_candidate.scope.entity}};
 s.baseline=await objects(c,s);assert.equal(s.baseline.deposits.length,1);assert.equal(s.baseline.deposits[0].terms.principal,'100');assert.equal(s.baseline.snapshot.view.cash,String(BigInt(before.snapshot.view.cash)-100n));
 assert(s.baseline.fund.accounts.length===1&&s.baseline.fund.files.length===1);assert(s.baseline.fundOrders.facts.length>0);assert(s.baseline.research&&s.baseline.valuation);return s;
}
async function verify(c,s,expected,readonly){
 if(readonly){const t=s.baseline.deposits[0].terms;await read(c,{action:'term_deposit_open',account:s.account,principal:t.principal,opened_ms:Number(t.opened_ms),maturity_ms:Number(t.maturity_ms),funding_cash_root:t.funding_cash_root,evidence:'Synthetic readonly write must be rejected',confirmed:true},'恢复审阅工作区为只读，请返回当前账本后新增事实');}
 const actual=await objects(c,s);assert.deepEqual(actual,expected,'all mixed core objects must come back exactly from the selected library');
 await verifyDcfFormReopened(c,s.dcf);
 await route(c,'投资终端');await c.waitFor(`!!document.querySelector('select[aria-label="当前账户"] option[value="${s.account}"]')`);assert.equal(await c.choose('select[aria-label="当前账户"]',s.account),true);
 await c.waitFor(`!!document.querySelector('[aria-label="当前账本"]')`);assert.ok((await c.page.evaluate(`document.querySelector('[aria-label="当前账本"]').innerText`)).trim());
 await route(c,'组合');await ready(c,'刷新存款与现金');await c.waitFor(`!!document.querySelector('[aria-label="定存 ${s.baseline.deposits[0].terms.id}"]')`);
 await c.page.evaluate(`document.querySelector('[aria-label="定存 ${s.baseline.deposits[0].terms.id}"] details').open=true`);assert.match(await c.page.evaluate(`document.querySelector('[aria-label="定存 ${s.baseline.deposits[0].terms.id}"]').innerText`),/Synthetic mixed term contract/);
 await route(c,'基金中心');await ready(c,'读取基金平台与资料历史');await c.waitFor(`document.querySelector('[aria-label="基金平台资料与只读对账"]')?.innerText.includes('Synthetic mixed fund account')`);
 assert.equal(await c.page.evaluate(`!!document.querySelector('input[aria-label="基金账户本地别名"]')`),!readonly);
}
export async function runMixedRecovery(c,s,root){
 await settings(c);const mainLocation=await c.page.evaluate(`document.querySelector('[aria-label="本地资料库状态"] .vault-location').textContent`);
 await ready(c,'创建加密备份');await c.waitFor(`document.querySelector('[aria-label="当前身份加密备份"] [role="status"]')?.textContent.includes('已生成加密备份包及恢复材料')`);
 const path=await c.page.evaluate(`document.querySelector('[aria-label="当前身份加密备份"] .vault-location').textContent`);assert(resolve(path).startsWith(resolve(root)+'\\'));assert(existsSync(path));
 const material=await c.page.evaluate(`document.querySelector('input[aria-label="恢复材料"]').value`);assert(material.length>20);
 // Distinguish restored pack from active library using one explicit post-backup cash fact.
 await cash(c,'7','Synthetic post-backup discriminator +7 USD','2');s.mainAfter=await objects(c,s);assert.equal(s.mainAfter.snapshot.view.cash,String(BigInt(s.baseline.snapshot.view.cash)+7n));assert.notDeepEqual(s.mainAfter.snapshot,s.baseline.snapshot);
 await settings(c);const encoded=readFileSync(path).toString('base64');
 await c.page.evaluate(`(()=>{const i=document.querySelector('input[aria-label="选择已有加密备份"]');const d=new DataTransfer();d.items.add(new File([Uint8Array.from(atob(${JSON.stringify(encoded)}),x=>x.charCodeAt(0))],${JSON.stringify(basename(path))}));i.files=d.files;i.dispatchEvent(new Event('change',{bubbles:true}));})()`);
 assert.equal(await c.fill('[aria-label="单独保管的恢复码"]',material),true);await ready(c,'验证备份并预览');
 try{await c.waitFor(`!!document.querySelector('[aria-label="恢复确认预览"]')`);}catch(e){console.log('G14 mixed bounded preview diagnostic:',await c.page.evaluate(`[...document.querySelectorAll('[aria-label="从已有备份恢复并审阅"] [role="alert"]')].map(x=>x.textContent)`));throw e;}
 const target=await c.page.evaluate(`document.querySelector('[aria-label="恢复确认预览"] .hint').textContent.replace(/^新目标：/,'')`);assert(resolve(target).startsWith(resolve(root)+'\\'));assert.notEqual(target,mainLocation);assert.equal(existsSync(target),false);
 const preview=await c.page.evaluate(`document.querySelector('[aria-label="恢复确认预览"]').innerText`);assert(preview.includes(s.baseline.snapshot.view.cash));
 assert.equal(await c.page.evaluate(`[...document.querySelectorAll('[aria-label="恢复确认预览"] button')].find(x=>x.textContent==='确认恢复并打开只读工作区').disabled`),true);
 await c.page.evaluate(`document.querySelector('[aria-label="恢复确认预览"] input[type=checkbox]').click()`);await ready(c,'确认恢复并打开只读工作区');await c.waitFor(`document.querySelector('[aria-label="本地资料库状态"]')?.textContent.includes('已打开 · 只读恢复工作区')`);
 assert.equal(await c.page.evaluate(`document.querySelector('[aria-label="本地资料库状态"] .vault-location').textContent`),target);await verify(c,s,s.baseline,true);
 console.log('G14 mixed isolated readback:',JSON.stringify({cash:s.baseline.snapshot.view.cash,trades:s.baseline.snapshot.trades.length,deposits:s.baseline.deposits.length,fund_accounts:1,fund_files:1,research:true,valuation:true,exact:true,post_backup_discriminator:true}));
 // The real identity service permits 120 requests per 60s. This dense acceptance
 // script pauses once between phases; it never retries a rejected business write.
 console.log('G14 mixed acceptance pacing: 45s before normal close/relogin; identity limiter unchanged');
 await new Promise(resolve=>setTimeout(resolve,45000));
 return {mainLocation,target,id:basename(target)};
}
export async function verifyMixedRecoveryReopened(c,s,r){
 await settings(c);await ready(c,'列出已恢复工作区');await ready(c,`打开恢复工作区 ${r.id.slice(0,8)}`);await c.waitFor(`document.querySelector('[aria-label="本地资料库状态"]')?.textContent.includes('已打开 · 只读恢复工作区')`);
 assert.equal(await c.page.evaluate(`document.querySelector('[aria-label="本地资料库状态"] .vault-location').textContent`),r.target);await verify(c,s,s.baseline,true);
 await settings(c);await ready(c,'返回当前账本');await c.waitFor(`document.querySelector('[aria-label="本地资料库状态"]')?.textContent.includes('已打开 · 可写')`);assert.equal(await c.page.evaluate(`document.querySelector('[aria-label="本地资料库状态"] .vault-location').textContent`),r.mainLocation);await verify(c,s,s.mainAfter,false);
 console.log('G14 mixed normal reopen and return:',JSON.stringify({same_recovery:true,exact_reopened:true,exact_original_after_explicit_discriminator:true,all_core_objects_equal:true}));
}
