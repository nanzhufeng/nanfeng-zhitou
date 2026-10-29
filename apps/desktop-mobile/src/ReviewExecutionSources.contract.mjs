import assert from "node:assert/strict";
import {createElement} from "react";
import {renderToStaticMarkup} from "react-dom/server";
import {createServer} from "vite";

const body={currency:"CNY",listing:"listing-1",listing_revision:1,title:"基金执行复盘",stage:"decision",action:"buy",planned_price:null,planned_quantity:null,planned_amount:null,target_weight:null,missing_values:"",reason:"",assumptions:"",risks:"",invalidation:"",alternatives:"",opportunity_cost:"",validation_ms:0,validation_metric:"",confidence:50,revision_reason:""};
const decision={id:"decision-1",root:"decision-root",version:1,created_ms:0,author:"本人",draft:{parent:null,account:"account-1",catalog:"catalog-1",instrument:"fund-1",decision_ms:null,research_ids:[],valuation_ids:[],snapshot_policy:{market_offset:0,market_max_age:0,fx_max_age:0},body},sources:{financial:{query:{at_ms:0,known_ms:0,market_offset:0,market_max_age:0,fx_max_age:0},rows:[]},listing:{id:"listing-1",catalog:"catalog-1",instrument:"fund-1",revision:1,currency:"CNY",timezone:"Asia/Shanghai",venue:"FUND",periods:[]},position:null,trades:[],research:[],valuations:[],fingerprint:"fingerprint"}};
const snapshot={algorithm:"decision-execution-review-v5-fund-coverage",prefix:{decisions:1,links:0,trades:0,known_ms:0,fund:{links:1}},decision,links:[],execution:{decision_id:"decision-1",current:null,current_trade_ids:[],issues:[]},coverage:null,fund_links:[{saved:{id:"fund-link-1",created_ms:0,preview:{token:"token",prepared_ms:0,draft:{decision_id:"decision-1",kind:{kind:"attach",confirmation_ids:["confirmation-1"]},retrospective:false,reason:"人工关联"},sources:[]}},withdrawn:false,confirmations:[],original:null,current:null,issues:["基金确认来源冲突"]}],fund_execution:{decision_id:"decision-1",current:null,current_confirmation_ids:[],issues:["基金确认已撤回"]},fund_coverage:{decision_id:"decision-1",shares:{planned:"10",actual:null,status:"unavailable"},value:{planned:"20",actual:null,status:"unavailable"},unallocated_active_confirmation_ids:["confirmation-unlinked-1"]},from_ms:0,to_ms:0,account_in_scope:true,decision_recorded_after_period:false,period_execution:null,period_trade_ids:[],outside_period_trade_ids:[],issues:[]};
const currentView={decisions:[decision],links:[],summaries:[{decision_id:"decision-1",current:null,current_trade_ids:[],issues:["证券成交关联已撤回"]}],coverage:[],fund_links:[{...snapshot.fund_links[0],withdrawn:true,issues:["基金确认已失效"]}],fund_summaries:[{decision_id:"decision-1",current:null,current_confirmation_ids:[],issues:["基金确认已撤回"]}],fund_coverage:[]};

const server=await createServer({server:{middlewareMode:true,watch:null},appType:"custom"});
try {
  const {ReviewExecutionSources}=await server.ssrLoadModule("/src/ReviewExecutionSources.tsx");
  const html=renderToStaticMarkup(createElement(ReviewExecutionSources,{snapshots:[snapshot],onReadCurrentDecision:()=>{},onOpenDecision:()=>{},currentDecisionLookup:{decision_id:"decision-1",view:currentView,failed:false}}));
  assert.match(html,/冻结基金确认状态提示/);
  assert.match(html,/基金确认已撤回/);
  assert.match(html,/关联 fund-link-1：基金确认来源冲突/);
  assert.match(html,/不纳入证券成交、收益或归因/);
  assert.match(html,/confirmation-unlinked-1/);
  assert.match(html,/不自动关联或认定计划完成/);
  assert.match(html,/读取当前决定与关联状态/);
  assert.match(html,/打开原决定版本 decision-1/);
  assert.match(html,/当前类型化决定读取（只读）/);
  assert.match(html,/证券成交关联已撤回/);
  assert.match(html,/基金确认已失效/);
  const oldHtml=renderToStaticMarkup(createElement(ReviewExecutionSources,{snapshots:[{...snapshot,algorithm:"decision-execution-review-v3"}],onReadCurrentDecision:()=>{},currentDecisionLookup:{decision_id:"decision-1",view:currentView,failed:false}}));
  assert.match(oldHtml,/此复盘快照版本较早/);
  const missingHtml=renderToStaticMarkup(createElement(ReviewExecutionSources,{snapshots:[snapshot],onReadCurrentDecision:()=>{},currentDecisionLookup:{decision_id:"decision-1",view:{...currentView,decisions:[]},failed:false}}));
  assert.match(missingHtml,/当前决定未在本工作区读取到/);
  const mismatchedVersion=renderToStaticMarkup(createElement(ReviewExecutionSources,{snapshots:[snapshot],onReadCurrentDecision:()=>{},currentDecisionLookup:{decision_id:"decision-1",view:{...currentView,decisions:[{...decision,root:"other-root",version:2}]},failed:false}}));
  assert.match(mismatchedVersion,/当前决定版本与冻结复盘不一致/);
  const mismatchedScope=renderToStaticMarkup(createElement(ReviewExecutionSources,{snapshots:[snapshot],onReadCurrentDecision:()=>{},currentDecisionLookup:{decision_id:"decision-1",view:{...currentView,decisions:[{...decision,draft:{...decision.draft,account:"other-account"}}]},failed:false}}));
  assert.match(mismatchedScope,/当前决定范围或冻结来源指纹不一致/);
  const mismatchedFingerprint=renderToStaticMarkup(createElement(ReviewExecutionSources,{snapshots:[snapshot],onReadCurrentDecision:()=>{},currentDecisionLookup:{decision_id:"decision-1",view:{...currentView,decisions:[{...decision,sources:{...decision.sources,fingerprint:"other-fingerprint"}}]},failed:false}}));
  assert.match(mismatchedFingerprint,/当前决定范围或冻结来源指纹不一致/);
  const failedHtml=renderToStaticMarkup(createElement(ReviewExecutionSources,{snapshots:[snapshot],onReadCurrentDecision:()=>{},currentDecisionLookup:{decision_id:"decision-1",view:null,failed:true}}));
  assert.match(failedHtml,/当前决定读取未完成/);
} finally {
  await server.close();
}

console.log("review execution sources contract passed");
