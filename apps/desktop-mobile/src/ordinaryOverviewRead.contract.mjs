import assert from 'node:assert/strict';
import {test,after} from 'node:test';
import {readFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {checkedOrdinaryOverview,ordinaryReviewSummary}=await server.ssrLoadModule('/src/ordinaryOverviewRead.ts');
after(()=>server.close());
const actual=JSON.parse(readFileSync('../../.runtime/android-identity-qa/research-ordinary-native.json','utf8')),v=JSON.parse(readFileSync('../../.runtime/android-identity-qa/valuation-contract.json','utf8'));
const entry={id:'US:SYNRESEARCH:USD:stock',symbol:'SYNRESEARCH',name:'Isolated ordinary research',venue:'US',currency:'USD',kind:'stock'},reply={...actual.boot,...actual.reopened};
const hash=value=>createHash('sha256').update(JSON.stringify(value)).digest('hex');
function withEstimates(){
 const source=structuredClone(reply),original=source.research_view.facts.find(row=>row.kind==='original').fact,scope=source.research_view.scope,recorded=original.collected_ms+1000;
 source.estimate_view={scope,checked_ms:recorded+1000,snapshots:[{id:'e'.repeat(32),series:{scope,metric:'eps',fiscal_year:'FY2026',fiscal_end:'2026-12-31',fiscal_definition:'calendar fiscal year',currency:'USD',unit:'USD/share',accounting_basis:'GAAP diluted',share_basis:'unadjusted-v1',provider:'isolated-source',timezone:'America/New_York'},observed_ms:original.collected_ms,recorded_ms:recorded,published_ms:null,source_record:original.id,document_sha256:original.document_sha256,value:'8.6100',analyst_count:20,quality:'available'}]};return source;
}

test('estimate snapshots keep exact decimals, actual reporting currency and original source identity',()=>{
 const source=withEstimates(),before=hash(source);source.estimate_view.snapshots[0].series.currency='CNY';source.estimate_view.snapshots[0].series.unit='CNY/share';const frozen=hash(source),data=checkedOrdinaryOverview('guest',entry,source);
 assert.equal(data.estimates.snapshots[0].value,'8.6100');assert.equal(data.estimates.snapshots[0].series.currency,'CNY');assert.equal(data.estimateError,'');assert.equal(hash(source),frozen);assert.notEqual(before,frozen);
});

test('missing support, proven empty history and unavailable values remain different states',()=>{
 const old=checkedOrdinaryOverview('guest',entry,reply);assert.equal(old.estimates,null);assert.match(old.estimateError,/尚未返回/);
 const source=withEstimates();source.estimate_view.snapshots=[];const empty=checkedOrdinaryOverview('guest',entry,source);assert.deepEqual(empty.estimates.snapshots,[]);assert.equal(empty.estimateError,'');
 const missing=withEstimates();missing.estimate_view.snapshots[0].value=null;missing.estimate_view.snapshots[0].quality='missing';const data=checkedOrdinaryOverview('guest',entry,missing);assert.equal(data.estimates.snapshots[0].value,null);assert.equal(data.estimates.snapshots[0].quality,'missing');
});

test('foreign or broken estimate provenance cannot replace valid research or become empty history',()=>{
 for(const change of [r=>r.estimate_view.scope={...r.estimate_view.scope,entity:'other'},r=>r.estimate_view.snapshots[0].series.scope={...r.estimate_view.scope,owner:'other'},r=>r.estimate_view.snapshots[0].source_record='f'.repeat(32),r=>r.estimate_view.snapshots[0].document_sha256='f'.repeat(64),r=>r.estimate_view.snapshots[0].recorded_ms=r.estimate_view.checked_ms+1,r=>r.estimate_view.snapshots.push(structuredClone(r.estimate_view.snapshots[0])),r=>r.estimate_view.snapshots[0].value='NaN',r=>delete r.estimate_view.snapshots[0].document_sha256,r=>r.estimate_view.snapshots[0].series.currency='USDD',r=>r.estimate_view.snapshots[0].series.fiscal_end='2026-02-30',r=>r.estimate_view.snapshots[0].series.timezone='unknown/timezone']){
  const source=withEstimates();change(source);const before=hash(source),data=checkedOrdinaryOverview('guest',entry,source);assert.equal(data.estimates,null);assert.ok(data.research);assert.match(data.estimateError,/保持未知/);assert.equal(hash(source),before);
 }
});
test('original archive references and bytes remain unchanged while presence is separate from current financial indicators',()=>{
 const before=hash(reply),data=checkedOrdinaryOverview('guest',entry,reply),summary=ordinaryReviewSummary(data);
 assert.equal(data.research,reply.research_view);assert.equal(summary.researchVersions,reply.research_view.facts.filter(row=>row.kind==='publication').length);assert.match(summary.researchLabel,/已归档.*待复核/);assert.equal(summary.valuationVersions,null);assert.equal(hash(reply),before);assert.equal('eps30' in summary,false);
});
test('full declaration mismatch, duplicate mappings and malformed replies never become archive counts',()=>{
 for(const change of [r=>r.securities[0].currency='HKD',r=>r.securities[0].venue='HK',r=>r.securities[0].name='Other declaration',r=>r.securities.push(r.securities[0])]){const bad=structuredClone(reply);change(bad);assert.throws(()=>checkedOrdinaryOverview('guest',entry,bad));}
 assert.throws(()=>checkedOrdinaryOverview('guest',entry,null));
});
test('matching outer scope cannot admit mismatched source or frozen publication scope',()=>{
 for(const change of [r=>r.research_view.facts[0].fact.scope.entity='other',r=>r.research_view.facts.find(row=>row.kind==='publication').fact.frozen_candidate.scope.owner='other',r=>{const p=r.research_view.facts.find(row=>row.kind==='publication').fact;p.scope={...r.research_view.scope};p.frozen_candidate.scope.owner='other'},r=>r.research_view.questions=null]){const bad=structuredClone(reply);change(bad);const data=checkedOrdinaryOverview('guest',entry,bad);assert.equal(data.research,null);assert.equal(ordinaryReviewSummary(data).researchVersions,null);assert.match(data.researchError,/读取失败|范围无法核实/);}
});
test('known empty, unavailable and mixed-owner valuation are distinct',()=>{
 const empty=structuredClone(reply),r=empty.research_view;r.facts=[];r.questions=[];r.report={...r.report,publications:[],latest_publication:null,candidates_pending:[],pending_evidence_ids:[],decisions:[],evidence_sets:[],evidence:[]};empty.valuation_view={scope:{...r.scope},facts:[],research:[],calculations:[],reports:[]};
 const data=checkedOrdinaryOverview('guest',entry,empty);assert.equal(ordinaryReviewSummary(data).researchVersions,0);assert.equal(ordinaryReviewSummary(data).researchLabel,'暂无正式研究');assert.equal(ordinaryReviewSummary(data).valuationVersions,0);
 empty.valuation_view.scope.owner='other';const bad=checkedOrdinaryOverview('guest',entry,empty);assert.equal(bad.research,empty.research_view);assert.equal(bad.valuation,null);assert.equal(ordinaryReviewSummary(bad).valuationVersions,null);
});
test('original formal valuation is counted without claiming a current margin, verdict or trade permission',()=>{
 const scope=v.reopened.valuation_view.scope,mapped=v.boot.securities.find(s=>s.catalog===scope.catalog&&s.instrument===scope.entity),decl={id:`${mapped.venue}:${mapped.symbol}:${mapped.currency}:${mapped.kind}`,symbol:mapped.symbol,name:mapped.name,venue:mapped.venue,currency:mapped.currency,kind:mapped.kind};
 const before=hash(v.reopened.valuation_view),data=checkedOrdinaryOverview('guest',decl,{securities:[mapped],valuation_view:v.reopened.valuation_view}),summary=ordinaryReviewSummary(data);assert.equal(data.valuation,v.reopened.valuation_view);assert.equal(summary.valuationVersions,1);assert.match(summary.valuationLabel,/已归档.*需审阅/);assert.equal('margin' in summary,false);assert.equal(hash(data.valuation),before);
});
