import assert from 'node:assert/strict';

const pdfQuote2='独立生成器代表样本。';
async function openAncestors(page,selector){
 assert.equal(await page.evaluate(`(()=>{let e=document.querySelector(${JSON.stringify(selector)});if(!e)return false;while(e){if(e.tagName==='DETAILS')e.open=true;e=e.parentElement;}return true;})()`),true);
}
async function savePrepared({page,waitFor,click},kind){
 await waitFor(`JSON.parse(document.querySelector('[aria-label="研究事实 JSON"]').value||'{}').kind===${JSON.stringify(kind)}`);
 const prepared=await page.evaluate(`JSON.parse(document.querySelector('[aria-label="研究事实 JSON"]').value)`);
 await page.evaluate(`(()=>{const c=[...document.querySelectorAll('[aria-label="本地研究证据链"] label')].find(x=>x.textContent.includes('确认有本地存储展示权限')).querySelector('input');if(!c.checked)c.click();})()`);
 assert.equal(await click('保存研究事实'),true);
 await waitFor(`document.querySelector('[aria-label="研究事实 JSON"]')?.value===''&&!document.querySelector('[aria-label="研究事实 JSON"]')?.disabled`);
 return prepared.fact;
}
async function candidate(context,evidenceId,version){
 const {page,waitFor,fill,choose,click}=context;
 await openAncestors(page,'[aria-label="本人研究候选录入"]');
 const fields={'候选研究标题':`派生来源正式研究 v${version}`,'候选研究正文':`本人隔离研究第${version}版，仅验证来源绑定。`,'候选研究时间范围':'隔离一年','候选价值驱动':'利润披露','候选关键假设':'原始报告口径待本人核对','候选风险':'来源为合成样本','候选失效条件':'原句与假设不一致','候选催化剂':'下一份本人报告','候选监控指标':'报告原句及原页'};
 for(const [label,value] of Object.entries(fields))assert.equal(await fill(`[aria-label="${label}"]`,value),true);
 assert.equal(await choose(`[aria-label="候选证据立场 ${evidenceId}"]`,version===1?'support':'counter'),true);
 assert.equal(await click('生成研究候选待核对内容'),true);
 const fact=await savePrepared(context,'candidate');
 assert.deepEqual(fact.evidence.map(x=>x.anchor.evidence_id),[evidenceId]);
 assert.equal(fact.author.kind,'human');
 await waitFor(`document.querySelector('[aria-label="候选研究标题"]')?.value===''`);
 return fact;
}
async function publish(context,candidate){
 const {page,waitFor,fill,click}=context;
 assert.equal(await fill('[aria-label="研究理由"]',`本人审阅并发布 ${candidate.title}`),true);
 assert.equal(await click('预览人工发布'),true);
 await waitFor(`!!document.querySelector('[aria-label="研究发布预览"]')`);
 const preview=await page.evaluate(`JSON.parse(document.querySelector('[aria-label="研究发布预览"] pre').textContent)`);
 assert.deepEqual(preview.publication.frozen_candidate,candidate);
 assert.equal(await page.evaluate(`[...document.querySelectorAll('[aria-label="研究发布预览"] button')].find(x=>x.textContent==='确认发布研究版本').disabled`),true);
 assert.equal(await page.evaluate(`!!document.querySelector('[aria-label="正式版本引用来源 ${preview.publication.id}"]')`),false,'preview must not appear as a saved formal version');
 await page.evaluate(`document.querySelector('[aria-label="确认人工研究发布"]').click()`);
 assert.equal(await click('确认发布研究版本'),true);
 await waitFor(`!!document.querySelector('[aria-label="正式版本引用来源 ${preview.publication.id}"]')&&!document.querySelector('[aria-label="研究发布预览"]')`);
 const saved=await page.evaluate(`JSON.parse([...document.querySelector('[aria-label="正式版本引用来源 ${preview.publication.id}"]').parentElement.children].find(x=>x.tagName==='PRE').textContent)`);
 assert.deepEqual(saved,preview.publication);
 return saved;
}
export async function readPublicationSources({page,waitFor},publication,evidence,original){
 const format=original.archive_extraction.format==='pdf'?'PDF':'DOCX';
 const root=`[aria-label="正式版本引用来源 ${publication.id}"]`;
 await waitFor(`!!document.querySelector(${JSON.stringify(root)})`);
 await openAncestors(page,root);
 const evidenceSelector=`${root} [aria-label="研究引用证据 ${evidence.id}"]`;
 await openAncestors(page,evidenceSelector);
 await openAncestors(page,`${evidenceSelector} [aria-label="研究正文 ${evidence.id}"]`);
 await openAncestors(page,`${evidenceSelector} [aria-label="研究正文 ${original.id}"]`);
 try{await waitFor(`!!document.querySelector(${JSON.stringify(`${root} [aria-label="${format}归档正文 ${original.id}"]`)})&&!!document.querySelector(${JSON.stringify(`${root} mark`)})`);}catch(error){
  console.log('Publication source diagnostic:',await page.evaluate(`(()=>{const r=document.querySelector(${JSON.stringify(root)});return {status:[...r.querySelectorAll('[role="status"]')].map(x=>x.textContent),details:[...r.querySelectorAll('details')].map(x=>({label:x.getAttribute('aria-label'),open:x.open})),mark:!!r.querySelector('mark'),archive:!!r.querySelector('[aria-label="${format}归档正文 ${original.id}"]')};})()`));throw error;
 }
 const state=await page.evaluate(`(()=>{const r=document.querySelector(${JSON.stringify(root)});return {publication:JSON.parse([...r.parentElement.children].find(x=>x.tagName==='PRE').textContent),evidenceIds:[...r.querySelectorAll('details[aria-label^="研究引用证据 "]')].map(x=>x.getAttribute('aria-label').slice(7)),visible:r.textContent,mark:r.querySelector('mark').textContent,original:r.querySelector('[aria-label="${format}归档正文 ${original.id}"]').textContent,status:[...r.querySelectorAll('[role="status"]')].map(x=>x.textContent)}})()`);
 assert.deepEqual(state.publication,publication);
 const frozenBody=await page.evaluate(`(()=>{const b=document.querySelector('[aria-label="正式研究正文 ${publication.id}"]');if(!b)return null;return {text:b.textContent,groups:[...b.querySelectorAll('section ul')].map(x=>[...x.querySelectorAll('li')].map(y=>y.textContent))};})()`);
 assert(frozenBody,'formal thesis must be readable without opening raw JSON');
 assert(frozenBody.text.includes(publication.frozen_candidate.body));
 assert(frozenBody.text.includes(publication.frozen_candidate.time_horizon));
 assert(frozenBody.text.includes(publication.reason));
 assert.deepEqual(frozenBody.groups,['value_drivers','assumptions','risks','invalidation_conditions','catalysts','monitoring_metrics'].map(key=>publication.frozen_candidate[key]));
 state.body=frozenBody;
 const storedEvidence=await page.evaluate(`JSON.parse([...document.querySelector('[aria-label="当前证券研究档案"] [aria-label="研究正文 ${evidence.id}"]').parentElement.children].find(x=>x.tagName==='PRE').textContent)`);
 assert.deepEqual(storedEvidence,evidence,'normal archive UI must return the entire original evidence fact');
 assert.deepEqual(state.evidenceIds,[evidence.id]);
 assert.deepEqual(state.status,[]);
 assert.equal(state.mark,Buffer.from(evidence.document).subarray(evidence.locator.byte_start,evidence.locator.byte_end).toString('utf8'));
 const position=evidence.archive_text_reference.positions[0];
 assert(state.visible.includes(`${format==='PDF'?'PDF页':'DOCX段落'} ${position.number} [${position.byte_start}, ${position.byte_end})`));
 assert(state.visible.includes(evidence.archive_text_reference.parser_version));
 assert(state.original.includes(original.document_sha256));
 assert(state.original.includes(original.archive_extraction.text_sha256));
 return state;
}
export async function runResearchPublicationProbe(context,saved){
 const {page,waitFor,fill,choose,click}=context;
 const pdf=saved.fact.archive_extraction.format==='pdf',quote2=pdf?pdfQuote2:'利润 & 风险：仅作隔离测试。';
 assert(saved.evidence,'the journey needs an already saved derived quotation');
 const firstCandidate=await candidate(context,saved.evidence.id,1);
 assert.equal(firstCandidate.base_publication,null);
 const first=await publish(context,firstCandidate);
 const before=await readPublicationSources(context,first,saved.evidence.fact,saved.fact);
 await openAncestors(page,'[aria-label="本人证据录入"]');
 assert.equal(await choose('[aria-label="被纠错证据"]',saved.evidence.id),true);
 assert.equal(await choose('[aria-label="证据原报告"]',saved.id),true);
 const text=saved.fact.archive_extraction.text,start=text.indexOf(quote2),end=start+quote2.length;
 assert(start>=0);
 await waitFor(`document.querySelector('[aria-label="证据只读原文"]')?.value===${JSON.stringify(text)}&&!document.querySelector('[aria-label="本人证据录入"] fieldset')?.disabled`);
 assert.equal(await page.evaluate(`(()=>{const t=document.querySelector('[aria-label="证据只读原文"]');t.scrollIntoView({block:'center'});t.focus();t.setSelectionRange(${start},${end});t.dispatchEvent(new Event('select',{bubbles:true}));return document.activeElement===t;})()`),true);
 await waitFor(`document.querySelector('[aria-label="证据选区预览"]')?.textContent===${JSON.stringify(quote2)}`);
 const locatorLabel=pdf?'第二页独立生成器原句':'第二段利润风险原句';
 for(const [label,value] of [['证据标题',pdf?'第二页新纠错证据':'第二段新纠错证据'],['证据作者','本人合成来源核对'],['证据定位说明',locatorLabel]])assert.equal(await fill(`[aria-label="${label}"]`,value),true);
 assert.equal(await click('生成证据待核对内容'),true);
 const corrected=await savePrepared(context,'evidence');
 assert.equal(corrected.supersedes,saved.evidence.id);
 assert.deepEqual(corrected.archive_text_reference.positions,[pdf?{number:2,byte_start:59,byte_end:105}:{number:2,byte_start:17,byte_end:56}]);
 assert.deepEqual(corrected.locator,{label:locatorLabel,byte_start:pdf?75:17,byte_end:pdf?105:56});
 assert.deepEqual(await readPublicationSources(context,first,saved.evidence.fact,saved.fact),before,'evidence correction must preserve v1');
 const next=await candidate(context,corrected.id,2);
 assert.equal(next.base_publication,first.id);
 const second=await publish(context,next);
 assert.equal(second.version,2);
 assert.deepEqual(await readPublicationSources(context,first,saved.evidence.fact,saved.fact),before,'v2 must preserve the full v1 fact and visible navigation');
 const after=await readPublicationSources(context,second,corrected,saved.fact);
 const source=await page.evaluate(`document.querySelector('[aria-label="按证据来源筛选研究"] option:nth-child(2)')?.value`);
 assert(source);
 assert.equal(await choose('[aria-label="按证据来源筛选研究"]',source),true);
 assert.equal(await page.evaluate(`document.querySelector('[aria-label="已有研究"]')?.value`),`${next.thesis_id}:main`);
 assert.equal(await page.evaluate(`document.querySelectorAll('[aria-label="已有研究"] option').length`),2);
 console.log('G11 publication before normal close:',JSON.stringify({format:pdf?'pdf':'docx',first:first.id,second:second.id,old_evidence:saved.evidence.id,new_evidence:corrected.id,source,old_locator:saved.evidence.fact.locator,new_locator:corrected.locator}));
 return {first,second,corrected,before,after,source,study:`${next.thesis_id}:main`};
}
export async function prepareDocxPublicationEvidence(context,saved){
 const {page,waitFor,fill,choose,click}=context;
 assert.equal(saved.fact.archive_extraction.text,'合成DOCX原件\n利润 & 风险：仅作隔离测试。');
 assert.deepEqual(saved.fact.archive_extraction.paragraphs,[{number:1,byte_start:0,byte_end:16},{number:2,byte_start:17,byte_end:56}]);
 await openAncestors(page,'[aria-label="本人证据录入"]');
 assert.equal(await choose('[aria-label="证据原报告"]',saved.id),true);
 await waitFor(`document.querySelector('[aria-label="证据只读原文"]')?.value===${JSON.stringify(saved.fact.archive_extraction.text)}&&!document.querySelector('[aria-label="本人证据录入"] fieldset')?.disabled`);
 assert.equal(await page.evaluate(`(()=>{const t=document.querySelector('[aria-label="证据只读原文"]');t.scrollIntoView({block:'center'});t.focus();t.setSelectionRange(0,8);t.dispatchEvent(new Event('select',{bubbles:true}));return document.activeElement===t;})()`),true);
 await waitFor(`document.querySelector('[aria-label="证据选区预览"]')?.textContent==='合成DOCX原件'`);
 for(const [label,value] of [['证据标题','DOCX首段本人证据'],['证据作者','独立合成DOCX作者'],['证据定位说明','第一段原件标题']])assert.equal(await fill(`[aria-label="${label}"]`,value),true);
 assert.equal(await click('生成证据待核对内容'),true);
 const fact=await savePrepared(context,'evidence');
 assert.equal(fact.original_report_id,saved.id);
 assert.deepEqual(fact.archive_text_reference,{format:'docx',parser_version:'docx-main-paragraphs-v1',original_sha256:saved.original_sha256,positions:[{number:1,byte_start:0,byte_end:16}]});
 assert.deepEqual(fact.locator,{label:'第一段原件标题',byte_start:0,byte_end:16});
 assert.deepEqual(fact.document,[...Buffer.from(saved.fact.archive_extraction.text)]);
 return {...saved,evidence:{id:fact.id,fact}};
}
export async function verifyResearchPublicationReopened(context,saved,journey){
 const {page,waitFor,choose}=context;
 await waitFor(`!!document.querySelector('[aria-label="已有研究"] option[value="${journey.study}"]')`);
 assert.equal(await choose('[aria-label="按证据来源筛选研究"]',journey.source),true);
 assert.equal(await choose('[aria-label="已有研究"]',journey.study),true);
 await waitFor(`!!document.querySelector('[aria-label="正式版本引用来源 ${journey.second.id}"]')`);
 assert.deepEqual(await readPublicationSources(context,journey.first,saved.evidence.fact,saved.fact),journey.before);
 assert.deepEqual(await readPublicationSources(context,journey.second,journey.corrected,saved.fact),journey.after);
 console.log(context.publicationVerificationLabel??'G11 publication normal reopen:',JSON.stringify({first:journey.first.id,second:journey.second.id,exact_frozen_sources:true,old_reference_unchanged:true,source_filter:journey.source}));
}
