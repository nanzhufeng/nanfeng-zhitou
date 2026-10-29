import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
export async function readDocxFact({page,waitFor,id}){
 const archive='[aria-label="当前证券研究档案"] ';
 const selector=`${archive}details[aria-label="研究正文 ${id}"]`;
 await waitFor(`!!document.querySelector(${JSON.stringify(selector)})`);
 await page.evaluate(`(()=>{const d=document.querySelector(${JSON.stringify(selector)});d.parentElement.open=true;d.parentElement.parentElement.open=true;d.open=true;})()`);
 await waitFor(`!!document.querySelector('${archive}[aria-label="DOCX归档正文 ${id}"]')||[...document.querySelectorAll('${archive}[aria-label="研究正文内容 ${id}"] [role="status"]')].some(x=>!x.textContent.includes('正在核对'))`);
 const status=await page.evaluate(`document.querySelector('${archive}[aria-label="研究正文内容 ${id}"] [role="status"]')?.textContent??''`);
 assert.equal(status,'','DOCX archive verification status');
 const visible=await page.evaluate(`document.querySelector('${archive}[aria-label="DOCX归档正文 ${id}"]')?.textContent`);
 const fact=await page.evaluate(`JSON.parse([...document.querySelector(${JSON.stringify(selector)}).parentElement.children].find(x=>x.tagName==='PRE').textContent)`);
 assert.equal(fact.id,id);assert.match(visible,/段落 1/);assert.match(visible,/段落 2/);assert.match(visible,/合成DOCX原件/);assert.match(visible,/利润 & 风险/);
 return {fact,visible};
}
export async function runResearchDocxProbe({page,waitFor,click,fill}){
 await waitFor(`[...document.querySelectorAll('[aria-label="本地研究证据链"] button')].some(b=>b.textContent.trim()==='新建研究'&&!b.disabled)`);
 assert.equal(await click('新建研究'),true);
 await waitFor(`!!document.querySelector('[aria-label="本人原报告录入"]')&&!document.querySelector('[aria-label="本人原报告录入"] fieldset')?.disabled`);
 const bytes=readFileSync(new URL('../../../.runtime/g11-synthetic-report.docx',import.meta.url));
 const hash=createHash('sha256').update(bytes).digest('hex');
 await page.evaluate(`(()=>{document.querySelector('[aria-label="本人原报告录入"]').open=true;const input=document.querySelector('[aria-label="选择本地原报告文件"]');const transfer=new DataTransfer();transfer.items.add(new File([Uint8Array.from(${JSON.stringify([...bytes])})],'synthetic-g11-report.docx',{type:'application/vnd.openxmlformats-officedocument.wordprocessingml.document'}));input.files=transfer.files;input.dispatchEvent(new Event('change',{bubbles:true}));})()`);
 await waitFor(`document.querySelector('[aria-label="原报告正文"]')?.value.includes('合成DOCX原件')&&!document.querySelector('[aria-label="本人原报告录入"] fieldset')?.disabled`);
 assert.equal(await fill('[aria-label="原报告UTC发布时间"]','2026-09-01T00:00'),true);
 assert.equal(await click('生成原报告待核对内容'),true);
 await waitFor(`document.querySelector('[aria-label="研究事实 JSON"]')?.value.includes('archive_extraction')&&!document.querySelector('[aria-label="本人原报告录入"] fieldset')?.disabled`);
 const draft=await page.evaluate(`JSON.parse(document.querySelector('[aria-label="研究事实 JSON"]').value)`);
 assert.deepEqual(draft.fact.document,[...bytes]);assert.equal(draft.fact.document_sha256,hash);
 await page.evaluate(`[...document.querySelectorAll('[aria-label="本地研究证据链"] label')].find(x=>x.textContent.includes('确认有本地存储展示权限')).querySelector('input[type="checkbox"]').click()`);
 assert.equal(await click('保存研究事实'),true);
 await waitFor(`document.querySelector('[aria-label="本地研究证据链"] [role="status"]')?.textContent.includes('研究事实已保存并精确重新读取')`);
 assert.equal(await page.evaluate(`document.querySelector('[aria-label="原报告正文"]').value`),'');
 const saved=await readDocxFact({page,waitFor,id:draft.fact.id});assert.deepEqual(saved.fact,draft.fact);
 return {...saved,id:draft.fact.id,instrument:draft.fact.scope.entity,original_sha256:hash};
}
