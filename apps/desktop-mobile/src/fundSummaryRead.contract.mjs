import {test,after} from 'node:test';
import assert from 'node:assert/strict';
import {createServer} from 'vite';
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {fundSummaryValue,fundHoldingValue,fundHoldingSourceReport,fundHoldingNavDetails}=await server.ssrLoadModule('/src/fundSummaryRead.ts');
after(()=>server.close());
const row=(amount,state='official')=>({value:amount,nav:{state},converted:{amount,issue:null},issues:[]});
const report=rows=>({query:{currency:'CNY',fund_scope:{id:'scope'}},fund_portfolio:{scope:{id:'scope'},rows}});
test('fund market value aggregates exact source-backed values and separates estimated NAV',()=>{
 assert.equal(fundSummaryValue(report([row('10.20'),row('3.40000')]),'scope','CNY').confirmed,'13.6');
 const estimate=fundSummaryValue(report([row('10.20'),row('3.4','estimate')]),'scope','CNY');assert.equal(estimate.confirmed,null);assert.equal(estimate.estimated,'13.6');
});
test('a foreign scope, currency, empty or partial inventory never becomes a complete fund total',()=>{
 for(const [r,id,currency] of [[report([row('1')]),'other','CNY'],[report([row('1')]),'scope','USD'],[report([]),'scope','CNY'],[report([row('1'),{...row(null),issues:[{code:'missing_nav'}]}]),'scope','CNY']])assert.equal(fundSummaryValue(r,id,currency).estimated,null);
});
test('pending rights and malformed source amounts stay unknown without crashing the UI',()=>{
 for(const r of [{...row('10'),pending_distribution:{amount:'1'}},{...row('10'),pending_distribution:{amount:'not-a-decimal'}},row('invalid'),row('10','unknown')])assert.equal(fundSummaryValue(report([r]),'scope','CNY').estimated,null);
});

const holding={owner:'owner',account:'account',catalog:'catalog',fund:'fund',currency:'CNY',projection:{state:'ready',projection:{confirmed_shares:'9.00'}}};
const group={id:'group',account:'account',catalog:'catalog',fund:'fund'};
const scoped=()=>({query:{at_ms:1000,currency:'CNY',fund_scope:{id:'scope'}},fund_portfolio:{scope:{id:'scope',owner:'owner',label:'本人范围',groups:[group]},rows:[{group,currency:'CNY',confirmed_shares:'9',value:'27.000',nav:{state:'official',nav:'3',nav_date_ms:900},issues:[]}]}});
test('holding market values reuse an exact scoped valuation, not the historical order NAV or a profit',()=>{
 const value=fundHoldingValue(scoped(),holding);assert.equal(value.confirmed,'27');assert.equal(value.estimated,'27');assert.equal(value.navDate,900);assert.equal(value.latest,undefined);assert.equal(value.held,undefined);
 const estimate=scoped();estimate.query.known_ms=1200;Object.assign(estimate.fund_portfolio.rows[0],{nav:{state:'estimate',nav:'3',collected_ms:1100},value:null,issues:[{code:'estimated_nav_not_complete'}]});const e=fundHoldingValue(estimate,holding);assert.equal(e.confirmed,undefined);assert.equal(e.estimated,undefined);assert.equal(e.navDate,undefined);assert.equal(e.observedAt,1100);assert.equal(e.estimatedNav,'3');
});
test('foreign owners, accounts, shares, duplicate groups and pending rights never borrow a holding valuation',()=>{
 for(const mutate of [r=>r.fund_portfolio.scope.owner='other',r=>r.fund_portfolio.rows[0].group={...group,account:'other'},r=>r.fund_portfolio.rows[0].confirmed_shares='10',r=>r.fund_portfolio.scope.groups=[],r=>r.fund_portfolio.rows.push(r.fund_portfolio.rows[0]),r=>r.fund_portfolio.rows[0].currency='USD',r=>r.fund_portfolio.rows[0].pending_distribution={amount:'1'},r=>r.fund_portfolio.rows[0].value='bad',r=>r.fund_portfolio.rows[0].nav.nav_date_ms=1001]){const source=scoped();mutate(source);assert.deepEqual(fundHoldingValue(source,holding),{});}
 assert.deepEqual(fundHoldingValue(scoped(),{...holding,projection:{state:'unknown'}}),{});
});

test('estimated NAV keeps collection time separate and cannot invent a confirmed market value',()=>{
 const source=scoped();source.query.known_ms=1200;const row=source.fund_portfolio.rows[0];row.nav={state:'estimate',nav:'3',collected_ms:1100};row.value=null;row.issues=[{code:'estimated_nav_not_complete'}];
 assert.equal(fundHoldingValue(source,holding).observedAt,1100);
 for(const time of [undefined,-1,1201,1.5,NaN]){row.nav.collected_ms=time;assert.deepEqual(fundHoldingValue(source,holding),{});}
 row.nav.collected_ms=1100;row.issues.push({code:'conflicting_currency'});assert.deepEqual(fundHoldingValue(source,holding),{});
});

test('holding calculation orders bind the exact owner, group, currency, prefix and two cutoffs',()=>{
 const make=()=>{const s=scoped();s.fingerprint='a'.repeat(64);s.query.known_ms=1200;return s};const source=make();assert.equal(fundHoldingSourceReport(source,holding)?.summary===source,true);assert.equal(fundHoldingSourceReport(source,holding)?.groupId,group.id);
 for(const mutate of [r=>r.fund_portfolio.scope.owner='other',r=>r.query.fund_scope.id='other',r=>r.fingerprint='bad',r=>r.query.at_ms=-1,r=>r.query.known_ms=NaN,r=>r.fund_portfolio.rows[0].currency='USD',r=>r.fund_portfolio.rows[0].group={...group,account:'other'},r=>r.fund_portfolio.rows.push(structuredClone(r.fund_portfolio.rows[0])),r=>r.fund_portfolio.scope.groups=[],r=>r.fund_portfolio.scope.groups.push(structuredClone(group)),r=>r.fund_portfolio.scope.groups=undefined,r=>r.fund_portfolio.rows=undefined]){const value=make();mutate(value);assert.equal(fundHoldingSourceReport(value,holding),null);}
});

const navSource=()=>{const value=scoped();value.fingerprint='a'.repeat(64);value.query.known_ms=1200;value.query.currency='USD';const row=value.fund_portfolio.rows[0];row.sources=['1'.repeat(32)];row.nav={state:'official',observation_id:'1'.repeat(32),nav:'3.000000000000000003',nav_date_ms:600,disclosure_date_ms:900};row.converted={amount:'3.78',rate:'0.140000000000000001',issue:null};return value;};
test('holding NAV details reuse exact scoped disclosure dates and FX without inferring fund type',()=>{
 const report=navSource(),before=JSON.stringify(report),value=fundHoldingNavDetails(report,{...holding,fund_name:'参考QDII基金'});
 assert.equal(value.state,'official');assert.equal(value.nav,'3.000000000000000003');assert.equal(value.disclosedAt,900);assert.equal(value.navDate,600);assert.equal(value.rate,'0.140000000000000001');assert.equal(value.currency,'CNY');assert.equal(value.reportCurrency,'USD');assert.equal(value.qdii,undefined);assert.equal(value.fundType,undefined);assert.equal(JSON.stringify(report),before);
});
test('NAV metadata rejects foreign identity, missing source binding and invalid or future dates',()=>{
 for(const change of [r=>r.fund_portfolio.scope.owner='other',r=>r.fund_portfolio.rows[0].currency='HKD',r=>r.fund_portfolio.rows[0].sources=[],r=>r.fund_portfolio.rows[0].sources.push('1'.repeat(32)),r=>r.fund_portfolio.rows[0].nav.disclosure_date_ms=1001,r=>r.fund_portfolio.rows[0].nav.disclosure_date_ms=500,r=>r.query.known_ms=999,r=>r.fund_portfolio.rows[0].nav.nav='NaN']){const report=navSource();change(report);assert.equal(fundHoldingNavDetails(report,holding),null);}
});
test('estimated NAV retains collection time and unavailable FX stays unknown',()=>{
 const report=navSource(),row=report.fund_portfolio.rows[0];row.nav={state:'estimate',observation_id:'1'.repeat(32),nav:'3',collected_ms:950};row.converted={amount:null,rate:'0.14',issue:'stale_fx'};const value=fundHoldingNavDetails(report,holding);assert.equal(value.collectedAt,950);assert.equal(value.navDate,undefined);assert.equal(value.disclosedAt,undefined);assert.equal(value.rate,undefined);assert.equal(value.rateIssue,'stale_fx');row.nav.collected_ms=1001;assert.equal(fundHoldingNavDetails(report,holding),null);
});
