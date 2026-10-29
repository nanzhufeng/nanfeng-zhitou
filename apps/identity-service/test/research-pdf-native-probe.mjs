import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {pdfFixture} from '../../desktop-mobile/src/researchPdfFixture.mjs';
import {readFileSync} from 'node:fs';
const sample=process.env.NANFENG_NATIVE_G11_PDF_SAMPLE;
if(sample&&!['cjk','mixed'].includes(sample))throw Error('Unknown independent PDF sample');
const fixtures=new URL('../../../.runtime/pdf-general-fixtures/',import.meta.url);
const producer=sample?JSON.parse(readFileSync(new URL('expected.json',fixtures),'utf8')):null;
const expectedPages=sample?producer[sample==='cjk'?'cjk_pages':'mixed_pages']:['Synthetic PDF original','Profit & risk: isolated test only.'];
const expectedText=expectedPages.join('\n');
let end=0;const expectedPositions=expectedPages.map((text,i)=>{const start=end+Number(i>0);end=start+Buffer.byteLength(text);return {number:i+1,byte_start:start,byte_end:end};});
const parserVersion='pdfjs-6.3.289-text-layer-v1';
export async function readPdfFact({page,waitFor,id}){
 const archive='[aria-label="当前证券研究档案"] ';
 const selector=`${archive}details[aria-label="研究正文 ${id}"]`;
 await waitFor(`!!document.querySelector(${JSON.stringify(selector)})`);
 await page.evaluate(`(()=>{const d=document.querySelector(${JSON.stringify(selector)});d.parentElement.open=true;d.parentElement.parentElement.open=true;d.open=true;})()`);
 await waitFor(`!!document.querySelector('${archive}[aria-label="PDF归档正文 ${id}"]')||[...document.querySelectorAll('${archive}[aria-label="研究正文内容 ${id}"] [role="status"]')].some(x=>!x.textContent.includes('正在核对'))`);
 assert.equal(await page.evaluate(`document.querySelector('${archive}[aria-label="研究正文内容 ${id}"] [role="status"]')?.textContent??''`),'','PDF archive re-extraction status');
 const visible=await page.evaluate(`document.querySelector('${archive}[aria-label="PDF归档正文 ${id}"]')?.textContent`),fact=await page.evaluate(`JSON.parse([...document.querySelector(${JSON.stringify(selector)}).parentElement.children].find(x=>x.tagName==='PRE').textContent)`);
 assert.equal(fact.id,id);assert.equal(typeof visible,'string');assert.match(visible,/PDF页 1/);assert.match(visible,/PDF页 2/);
 for(const text of expectedPages.filter(Boolean))for(const line of text.split('\n'))assert(visible.includes(line),'independent expected line visible');
 if(expectedPages.some(text=>text===''))assert(visible.includes('本页文字层为空；扫描/OCR未评估。'));
 return {fact,visible};
}
export async function readPdfEvidenceFact({page,waitFor,id}){
 const selector=`details[aria-label="研究正文 ${id}"]`;
 await waitFor(`!!document.querySelector(${JSON.stringify(selector)})`);
 await page.evaluate(`(()=>{const d=document.querySelector(${JSON.stringify(selector)});d.parentElement.open=true;d.parentElement.parentElement.open=true;d.open=true;})()`);
 await waitFor(`!!document.querySelector('[aria-label="研究正文内容 ${id}"] mark')`);
 const visible=await page.evaluate(`document.querySelector('[aria-label="研究正文内容 ${id}"]').textContent`),fact=await page.evaluate(`JSON.parse([...document.querySelector(${JSON.stringify(selector)}).parentElement.children].find(x=>x.tagName==='PRE').textContent)`);
 assert.equal(await page.evaluate(`document.querySelector('[aria-label="研究正文内容 ${id}"] mark').textContent`),'利润与风险：仅作隔离测试。');
 assert(visible.includes('派生文字层证据'));assert(visible.includes('PDF页 1 [0, 58)'));assert(visible.includes('不是原二进制偏移'));
 return {fact,visible,id};
}
export async function runResearchPdfProbe({page,waitFor,click,fill,choose}){
 await waitFor(`[...document.querySelectorAll('[aria-label="本地研究证据链"] button')].some(b=>b.textContent.trim()==='新建研究'&&!b.disabled)`);
 assert.equal(await click('新建研究'),true);
 await waitFor(`!!document.querySelector('[aria-label="本人原报告录入"]')&&!document.querySelector('[aria-label="本人原报告录入"] fieldset')?.disabled`);
 const bytes=sample?readFileSync(new URL(sample==='cjk'?'reportlab-cjk.pdf':'reportlab-mixed-image.pdf',fixtures)):pdfFixture(),hash=createHash('sha256').update(bytes).digest('hex');
 // Populate the application's actual File input and dispatch its ordinary change event.
 await page.evaluate(`(()=>{document.querySelector('[aria-label="本人原报告录入"]').open=true;const input=document.querySelector('[aria-label="选择本地原报告文件"]');const transfer=new DataTransfer();transfer.items.add(new File([Uint8Array.from(${JSON.stringify([...bytes])})],'synthetic-g11-report.pdf',{type:'application/pdf'}));input.files=transfer.files;input.dispatchEvent(new Event('change',{bubbles:true}));})()`);
 await waitFor(`document.querySelector('[aria-label="原报告正文"]')?.value===${JSON.stringify(expectedText)}&&!document.querySelector('[aria-label="本人原报告录入"] fieldset')?.disabled`);
 assert.equal(await page.evaluate(`document.querySelector('[aria-label="原报告正文"]').readOnly`),true);
 assert.equal(await fill('[aria-label="原报告UTC发布时间"]','2026-09-01T00:00'),true);
 assert.equal(await click('生成原报告待核对内容'),true);
 await waitFor(`document.querySelector('[aria-label="研究事实 JSON"]')?.value.includes('${parserVersion}')&&!document.querySelector('[aria-label="本人原报告录入"] fieldset')?.disabled`);
 const draft=await page.evaluate(`JSON.parse(document.querySelector('[aria-label="研究事实 JSON"]').value)`);
 assert.deepEqual(draft.fact.document,[...bytes]);assert.equal(draft.fact.document_sha256,hash);
 assert.equal(draft.fact.archive_extraction.text,expectedText);
 assert.equal(draft.fact.archive_extraction.parser_version,parserVersion);
 assert.equal(draft.fact.archive_extraction.text_sha256,createHash('sha256').update(expectedText).digest('hex'));
 assert.deepEqual(draft.fact.archive_extraction.pages,expectedPositions);
 await page.evaluate(`[...document.querySelectorAll('[aria-label="本地研究证据链"] label')].find(x=>x.textContent.includes('确认有本地存储展示权限')).querySelector('input[type="checkbox"]').click()`);
 assert.equal(await click('保存研究事实'),true);
 await waitFor(`document.querySelector('[aria-label="本地研究证据链"] [role="status"]')?.textContent.includes('研究事实已保存并精确重新读取')`);
 assert.equal(await page.evaluate(`document.querySelector('[aria-label="原报告正文"]').value`),'');
 const saved=await readPdfFact({page,waitFor,id:draft.fact.id});assert.deepEqual(saved.fact,draft.fact);
 let evidence;
 if(process.env.NANFENG_NATIVE_G11_PDF_EVIDENCE_PROBE==='1'){
  assert.equal(sample,'cjk','derived quotation needs the independently specified CJK source');
  await page.evaluate(`(()=>{let element=document.querySelector('[aria-label="本人证据录入"]');while(element){if(element.tagName==='DETAILS')element.open=true;element=element.parentElement;}})()`);
  assert.equal(await choose('[aria-label="证据原报告"]',draft.fact.id),true);
  await waitFor(`document.querySelector('[aria-label="证据只读原文"]')?.value===${JSON.stringify(expectedText)}&&!document.querySelector('[aria-label="本人证据录入"] fieldset')?.disabled`);
  const excerpt='利润与风险：仅作隔离测试。',start=expectedText.indexOf(excerpt),end=start+excerpt.length;
  assert.equal(await page.evaluate(`(()=>{const t=document.querySelector('[aria-label="证据只读原文"]');t.scrollIntoView({block:'center'});t.focus();t.setSelectionRange(${start},${end});t.dispatchEvent(new Event('select',{bubbles:true}));document.dispatchEvent(new Event('selectionchange',{bubbles:true}));t.dispatchEvent(new KeyboardEvent('keyup',{key:'Shift',bubbles:true}));return document.activeElement===t;})()`),true,'visible text selection must obtain real DOM focus');
  await waitFor(`document.querySelector('[aria-label="证据选区预览"]')?.textContent===${JSON.stringify(excerpt)}`);
  assert.equal(await fill('[aria-label="证据定位说明"]','中文第一页利润风险原句'),true);
  assert.equal(await fill('[aria-label="证据标题"]','派生中文原句合成证据'),true);
  assert.equal(await fill('[aria-label="证据作者"]','独立ReportLab合成作者'),true);
  assert.equal(await click('生成证据待核对内容'),true);
  await waitFor(`document.querySelector('[aria-label="研究事实 JSON"]')?.value.includes('archive_text_reference')&&!document.querySelector('[aria-label="本人证据录入"] fieldset')?.disabled`);
  const candidate=await page.evaluate(`JSON.parse(document.querySelector('[aria-label="研究事实 JSON"]').value)`);
  assert.deepEqual(candidate.fact.document,[...Buffer.from(expectedText)]);assert.equal(candidate.fact.document_sha256,createHash('sha256').update(expectedText).digest('hex'));
  assert.deepEqual(candidate.fact.archive_text_reference,{original_sha256:hash,parser_version:parserVersion,format:'pdf',positions:[expectedPositions[0]]});
  assert.equal(candidate.fact.original_report_id,draft.fact.id);
  assert.deepEqual(candidate.fact.locator,{label:'中文第一页利润风险原句',byte_start:Buffer.byteLength(expectedText.slice(0,start)),byte_end:Buffer.byteLength(expectedText.slice(0,end))});
  await page.evaluate(`(()=>{const input=[...document.querySelectorAll('[aria-label="本地研究证据链"] label')].find(x=>x.textContent.includes('确认有本地存储展示权限')).querySelector('input[type="checkbox"]');if(!input.checked)input.click();})()`);
  assert.equal(await click('保存研究事实'),true);
  await waitFor(`document.querySelector('[aria-label="本地研究证据链"] [role="status"]')?.textContent.includes('研究事实已保存并精确重新读取')`);
  evidence=await readPdfEvidenceFact({page,waitFor,id:candidate.fact.id});assert.deepEqual(evidence.fact,candidate.fact);
 }
 return {...saved,id:draft.fact.id,instrument:draft.fact.scope.entity,original_sha256:hash,evidence};
}
