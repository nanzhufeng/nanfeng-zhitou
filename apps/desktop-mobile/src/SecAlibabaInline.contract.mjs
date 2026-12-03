import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {gzipSync} from 'node:zlib';
import {after,test} from 'node:test';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
after(()=>server.close());
const api=await server.ssrLoadModule('/src/secAlibabaInline.ts');
const {buildSecFinancialHistory,hasRecentSecFinancialCoverage}=await server.ssrLoadModule('/src/secFinancialCapture.ts');
const body=readFileSync(process.env.NANFENG_ALIBABA_INLINE??'../../.runtime/account-analysis-implementation-20261105/thread57/alibaba-2026-official-inline.htm');
const envelope=JSON.stringify({format:'sec-issuer-inline-gzip-v1',url:api.alibabaInlineSource.url,sha256:api.alibabaInlineSource.sha256,original_bytes:body.length,gzip_base64:gzipSync(body).toString('base64')});
const raw=n=>readFileSync(new URL('./fixtures/sec-disclosures-20261102/alibaba/'+n+'.json',import.meta.url),'utf8');
const scope={owner:'1'.repeat(32),catalog:'2'.repeat(32),entity:'3'.repeat(32)},now=Date.parse('2026-11-07T03:00:00Z');
const {parseSearch}=await server.ssrLoadModule('/src/publicMarket.ts');
const entry=parseSearch(raw('search')).find(e=>e.symbol==='9988.HK'&&e.venue==='HK');
const data={loading:false,cashCaptureAllowed:true,financialCaptureAllowed:true,security:entry,research:{scope,facts:[]},cash:{scope,checked_ms:now,snapshots:[]},financial:{scope,supplements:[]}};
const tags=['NetCashProvidedByUsedInOperatingActivities','WeightedAverageNumberOfDilutedSharesOutstanding','NetIncomeLoss','Revenues','OperatingIncomeLoss','Assets','Liabilities','StockholdersEquity','EarningsPerShareBasic','EarningsPerShareDiluted'];
const receipts={submissions:raw('submissions'),concepts:Object.fromEntries(tags.map(t=>[t,raw(t)])),observedMs:now};
test('complete official original survives bounded transport and archive byte for byte',async()=>{
 const inline=await api.readAlibabaInlineReceipt(envelope);assert.equal(inline.body,body.toString('utf8'));assert.ok(Buffer.byteLength(envelope)<1048576);
 const rows=api.alibabaInlineAmounts(inline.body),latest=rows.find(p=>p.end==='2026-03-31');
 assert.equal(latest.cash_capex,'126063000000');assert.equal(latest.share_compensation,'14821000000');assert.notEqual(latest.share_compensation,'11180000000');
 const history=await buildSecFinancialHistory(data,{...receipts,issuerInline:inline});assert.equal(history.length,5);
 const p=history[0];assert.equal(p.cash.cash_capex,'126063000000');assert.equal(p.cash.share_compensation,'14821000000');assert.equal(p.cash.operating,'76213000000');assert.equal(p.cash.diluted_shares,'19235000000');
 assert.ok(p.original.fact.document.length<=1048576);assert.equal(p.original.fact.document[0],31);
 const decoded=await api.decodeSecArchive(Uint8Array.from(p.original.fact.document));assert.equal(decoded.archive.issuer_inline.body,body.toString('utf8'));assert.equal(decoded.archive.submissions.body,receipts.submissions);assert.deepEqual(Object.fromEntries(decoded.archive.concepts.map(c=>[JSON.parse(c.body).tag,c.body])),receipts.concepts);
 const existing=await buildSecFinancialHistory(data,receipts);assert.equal(existing[0].cash.cash_capex,null);
 for(let i=0;i<history.length;i++){assert.equal(history[i].cash.operating,existing[i].cash.operating);assert.equal(history[i].cash.diluted_shares,existing[i].cash.diluted_shares);for(const [field,value] of Object.entries(existing[i].supplement.values))assert.equal(history[i].supplement.values[field],value);}
 const stored={...data,research:{...data.research,facts:[p.original]},cash:{...data.cash,snapshots:history.map(p=>({...p.cash,recorded_ms:now}))},financial:{...data.financial,supplements:history.map(p=>({draft:p.supplement,recorded_ms:now}))}};
 assert.equal(await hasRecentSecFinancialCoverage(stored,now+1000),true);
 if(process.env.NANFENG_ALIBABA_CAPTURE_PLAN)writeFileSync(process.env.NANFENG_ALIBABA_CAPTURE_PLAN,JSON.stringify({now,security:entry,plan:p,history}));
 console.log(JSON.stringify({originalBytes:body.length,transportBytes:Buffer.byteLength(envelope),archiveBytes:p.original.fact.document.length,years:history.map(p=>({end:p.cash.period.end,capex:p.cash.cash_capex,sbc:p.cash.share_compensation}))}));
});
test('wrong source, altered full original, corrupted gzip and oversized decompression fail closed',async()=>{
 for(const change of [r=>r.url+='?x',r=>r.sha256='0'.repeat(64),r=>r.original_bytes--,r=>r.gzip_base64=gzipSync(Buffer.from('wrong original')).toString('base64')]){const r=JSON.parse(envelope);change(r);await assert.rejects(api.readAlibabaInlineReceipt(JSON.stringify(r)));}
 await assert.rejects(api.secGzip(gzipSync(Buffer.alloc(16*1024*1024+1)),true),/上限/);
 await assert.rejects(api.decodeSecArchive(gzipSync(Buffer.from('{"format":"other"}'))),/范围/);
 await assert.rejects(api.secGzip(Uint8Array.of(31,139,0),true));
});
test('facts require consolidated annual CNY contexts and conflicting totals are rejected',()=>{
 const source=body.toString('utf8'),rows=api.alibabaInlineAmounts(source);
 assert.ok(rows.every(p=>p.start.endsWith('04-01')&&p.end.endsWith('03-31')));
 const fact=[...source.matchAll(/<ix:nonFraction\b([^>]*)>([\s\S]*?)<\/ix:nonFraction>/gi)].find(m=>m[1].includes(api.alibabaInlineFields.cash_capex.tag)&&m[2]==='126,063');assert.ok(fact);
 assert.throws(()=>api.alibabaInlineAmounts(source+fact[0].replace('126,063','126,064')),/冲突/);
 assert.throws(()=>api.alibabaInlineAmounts(source.replace(fact[0],fact[0].replace('scale="6"','scale="3"'))),/单位/);
});
