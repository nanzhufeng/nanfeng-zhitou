import assert from "node:assert/strict";
import {createElement} from "react";
import {renderToStaticMarkup} from "react-dom/server";
import {createServer} from "vite";

const source={kind:"publication",value:{id:"valuation-1",version:1,confirmed_ms:0,frozen_candidate:{valuation_id:"valuation-root-1",scope:{owner:"owner-1",catalog:"catalog-1",entity:"entity-1"}}}};
const scope=source.value.frozen_candidate.scope;
const original={id:"root-1",scope,canonical_source:{archive:"price-root"},published_ms:0,collected_ms:1,document:[228,187,183],document_sha256:"root-sha"};
const evidence={id:"evidence-1",scope,kind:"public_fact",title:"冻结价格资料",author:"本人",original_report_id:"root-1",source:{archive:"price-source"},published_ms:0,collected_ms:1,applicable_from_ms:0,applicable_to_ms:null,locator:{label:"价格",byte_start:0,byte_end:3},document:[228,187,183],document_sha256:"evidence-sha"};
const rate={numerator:"1",denominator:"2",percent:"50"};
const comparison={version:"valuation-price-comparison-v1",observation_id:"observation-1",observed_ms:1,valuation:{id:"valuation-1",fingerprint:"valuation-fingerprint"},price_evidence:{evidence_id:"evidence-1",fingerprint:"price-fingerprint"},report_fingerprint:"report-fingerprint",status:{status:"computed",details:{price:"10",currency:"USD",scenarios:[{value:"8",safety_margin:rate,price_change:rate},{value:"10",safety_margin:rate,price_change:rate},{value:"12",safety_margin:rate,price_change:rate}],upside_to_bull:rate,drawdown_to_bear:rate}}};
const view={facts:[{kind:"publication",value:source.value},{kind:"publication",value:{id:"valuation-2",version:2,confirmed_ms:1,frozen_candidate:{valuation_id:"valuation-root-1",scope:source.value.frozen_candidate.scope}}}],reports:[{request:{scope,observation_id:"observation-1"},observation:{id:"observation-1",scope,valuation:{id:"valuation-1",fingerprint:"valuation-fingerprint"},price_evidence:{evidence_id:"evidence-1",fingerprint:"price-fingerprint"},observed_ms:1},valuation:{id:"valuation-1",fingerprint:"valuation-fingerprint"},input_fingerprint:"report-fingerprint",status:"risk"}],research:[{kind:"original",fact:original},{kind:"evidence",fact:evidence}],price_comparisons:[comparison]};
const server=await createServer({server:{middlewareMode:true,watch:null},appType:"custom"});
try {
  const {ReviewValuationSources}=await server.ssrLoadModule("/src/ReviewValuationSources.tsx");
  const linked=renderToStaticMarkup(createElement(ReviewValuationSources,{sources:[source],lookup:{"valuation-1":{valuation_id:"valuation-1",view,failed:false}},onRead:()=>{}}));
  assert.match(linked,/当前正式估值与机会状态（只读）/);
  assert.match(linked,/当前同 ID 估值：第 1 版/);
  assert.match(linked,/valuation-2（第 2 版）/);
  assert.match(linked,/observation-1（风险条件未通过）/);
  assert.match(linked,/价格与估值情景比较/);
  assert.match(linked,/冻结价格证据 ID：evidence-1/);
  const inconsistent=renderToStaticMarkup(createElement(ReviewValuationSources,{sources:[source],lookup:{"valuation-1":{valuation_id:"valuation-1",view:{...view,price_comparisons:[{...comparison,report_fingerprint:"other-report"}]},failed:false}}}));
  assert.match(inconsistent,/当前价格比较与精确机会报告的估值、证据指纹或报告指纹不一致/);
  const evidenceMismatch=renderToStaticMarkup(createElement(ReviewValuationSources,{sources:[source],lookup:{"valuation-1":{valuation_id:"valuation-1",view:{...view,price_comparisons:[{...comparison,price_evidence:{...comparison.price_evidence,fingerprint:"other-evidence"}}]},failed:false}}}));
  assert.match(evidenceMismatch,/当前价格比较与精确机会报告的估值、证据指纹或报告指纹不一致/);
  const missing=renderToStaticMarkup(createElement(ReviewValuationSources,{sources:[source],lookup:{"valuation-1":{valuation_id:"valuation-1",view:{...view,facts:[],reports:[]},failed:false}}}));
  assert.match(missing,/当前正式估值未在本工作区读取到/);
  const mismatched=renderToStaticMarkup(createElement(ReviewValuationSources,{sources:[source],lookup:{"valuation-1":{valuation_id:"valuation-1",view:{...view,facts:[{kind:"publication",value:{...source.value,version:2,frozen_candidate:{...source.value.frozen_candidate,valuation_id:"other-root"}}}]},failed:false}}}));
  assert.match(mismatched,/当前估值版本、根或范围与冻结引用不一致/);
  const failed=renderToStaticMarkup(createElement(ReviewValuationSources,{sources:[source],lookup:{"valuation-1":{valuation_id:"valuation-1",view:null,failed:true}}}));
  assert.match(failed,/当前估值读取未完成/);
  const incomplete={...source,value:{id:"valuation-no-scope",confirmed_ms:0}};
  const invalid=renderToStaticMarkup(createElement(ReviewValuationSources,{sources:[incomplete],lookup:{"valuation-no-scope":{valuation_id:"valuation-no-scope",view:null,failed:false,invalid_scope:true}},onRead:()=>{}}));
  assert.match(invalid,/冻结估值缺少可读取范围/);
} finally {
  await server.close();
}

console.log("review valuation sources contract passed");
