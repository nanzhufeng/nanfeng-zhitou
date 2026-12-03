import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const browser=new Window({url:'http://sec-archive.invalid'});
for(const k of ['window','document','HTMLElement','Event','Node'])globalThis[k]=k==='window'?browser:browser[k];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;browser.HTMLElement.prototype.scrollIntoView=function(){};
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {ResearchDocumentBody}=await server.ssrLoadModule('/src/ResearchDocumentPreview.tsx');
const {readSecArchivePresentation:read,researchOriginalTitle:title}=await server.ssrLoadModule('/src/secArchivePresentation.ts');
const saved=JSON.parse(readFileSync('../../.runtime/research-data-path-20261102/thread51/native-result.json','utf8'));
const originals=saved.response.research_view.facts.filter(f=>f.kind==='original').map(f=>f.fact);
after(async()=>{await server.close();await browser.happyDOM.close()});
test('actual SEC archives expose distinct periods, issuer and exact official endpoints without rewriting bytes',()=>{
 assert.equal(originals.length,2);
 const before=JSON.stringify(originals),records=originals.map(read);
 assert.ok(records.every(Boolean));assert.ok(records.some(r=>r.form==='10-Q'));assert.ok(records.some(r=>r.form==='10-K'));
 assert.equal(new Set(originals.map(title)).size,2);
 for(const record of records){assert.equal(record.ticker,'MSFT');assert.equal(record.cik,'0000789019');assert.equal(record.concepts.length,12);assert.match(record.submissionsUrl,/^https:\/\/data.sec.gov\/submissions\//)}
 assert.equal(JSON.stringify(originals),before);
});
test('cross-company fields, unsafe URLs, duplicate concepts and unmatched filings fall back to original bytes',()=>{
 const a=JSON.parse(new TextDecoder().decode(Uint8Array.from(originals[0].document)));
 for(const mutate of [a=>a.cik='0000320193',a=>a.submissions.url='https://example.com',a=>a.latest_accession='0000000000-00-000000',a=>a.concepts.push(a.concepts[0]),a=>{const c=JSON.parse(a.concepts[0].body);c.cik=320193;a.concepts[0].body=JSON.stringify(c)}]){
  const copy=structuredClone(a);mutate(copy);assert.equal(read({...originals[0],document:[...new TextEncoder().encode(JSON.stringify(copy))]}),null);
 }
});
test('verified structured reading keeps the complete machine archive available and rejects a wrong hash',async()=>{
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 const render=async fact=>{await act(async()=>{root.render(h(ResearchDocumentBody,{kind:'original',fact,reading:true}));await new Promise(r=>setTimeout(r,50))});await act(async()=>new Promise(r=>setTimeout(r,30)))};
 try{
  await render(originals[0]);assert.ok(host.querySelector('[aria-label="SEC披露档案核对"]'));assert.equal(host.querySelector('pre'),null);
  const raw=[...host.querySelectorAll('details')].find(d=>d.querySelector('summary')?.textContent==='原始机器档案');
  await act(async()=>{raw.open=true;raw.dispatchEvent(new Event('toggle'))});
  let text='';for(let i=0;i<150;i++){text+=host.querySelector('pre').textContent;const next=[...host.querySelectorAll('button')].find(b=>b.textContent==='下一段');if(!next||next.disabled)break;await act(async()=>next.click())}
  assert.equal(text,new TextDecoder().decode(Uint8Array.from(originals[0].document)));
  await render(originals[1]);assert.equal(host.querySelector('pre'),null);assert.match(host.textContent,/季度披露档案/);
  await render({...originals[0],document_sha256:'0'.repeat(64)});assert.equal(host.querySelector('[aria-label="SEC披露档案核对"]'),null);assert.match(host.textContent,/校验值不一致/);
 }finally{await act(async()=>root.unmount());host.remove()}
});


test('actual HK Alibaba archive distinguishes SEC ticker, trading currency and ordinary-share reporting basis',async()=>{
 const receipt=JSON.parse(readFileSync('../../.runtime/account-analysis-implementation-20261105/thread56/android-public-financial-read.json','utf8'));
 const fact=receipt.result.companies.find(c=>c.security.symbol==='9988.HK').overview.research_view.facts.find(f=>f.kind==='original').fact;
 const before=JSON.stringify(fact),archive=read(fact);assert.ok(archive);assert.equal(archive.ticker,'BABA');
 const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
 try{await act(async()=>{root.render(h(ResearchDocumentBody,{kind:'original',fact,reading:true}));await new Promise(r=>setTimeout(r,60))});await act(async()=>new Promise(r=>setTimeout(r,50)));
  assert.match(host.textContent,/SEC登记代码BABA/);assert.match(host.textContent,/所用上市线09988 · HK/);assert.match(host.textContent,/交易币种HKD/);assert.match(host.textContent,/报告币种CNY/);assert.match(host.textContent,/每股口径普通股/);assert.doesNotMatch(host.textContent,/上市代码BABA/);
 }finally{await act(async()=>root.unmount());host.remove()}
 const data=JSON.parse(new TextDecoder().decode(Uint8Array.from(fact.document)));
 for(const change of [b=>b.exchange_code='00700',b=>b.reporting_currency='USD',b=>b.ads_ordinary_ratio=1,b=>b.source_url='https://example.com']){
  const copy=structuredClone(data);change(copy.listing_binding);assert.equal(read({...fact,document:[...new TextEncoder().encode(JSON.stringify(copy))]}),null);
 }
 assert.equal(JSON.stringify(fact),before);
});
