import assert from 'node:assert/strict';
import {after,test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';
const browser=new Window({settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true}});
for(const n of ['window','document','HTMLElement','Event','MouseEvent','Node'])globalThis[n]=n==='window'?browser:browser[n];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react'),{createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null,hmr:false},appType:'custom'});
const {EastmoneyAssets}=await server.ssrLoadModule('/src/EastmoneyAssets.tsx');
const {AssetLiveContext}=await server.ssrLoadModule('/src/AssetSourceContext.ts');
const {eastmoneyAnalysis}=await server.ssrLoadModule('/src/eastmoneyAnalysis.ts');
const {profitRows}=await server.ssrLoadModule('/src/accountAnalysis.ts');
after(async()=>{await server.close();await browser.happyDOM.close()});
const at=Date.parse('2026-10-20T13:50:00+08:00');
const position=(symbol,currency,profit,rate,quantity='100')=>({symbol,name:'隔离 '+symbol,currency,quantity,market_value:quantity==='0'?'0':'2000',buy_price:'19.80',profit,profit_rate:rate,daily:'-2',daily_rate:'-0.1',weight:'16',performance_ms:at-86400000});
const snapshot={version:1,broker:'eastmoney',captured_ms:at,source_hashes:['a'.repeat(64)],total_wan:'1.25',securities_wan:'0.20',available_cny:'100.00',profit_cny:'20.00',daily_cny:'-2.00',positions:[position('000001.SZ','CNY','20','1.01'),position('00002.HK','HKD','10','2.04'),position('600001.SH','CNY','-3','-1','0')]};
const record={id:'isolated-source',snapshot};
test('snapshot projection preserves reported fields and never invents interval returns, principal, cash or FX',()=>{
 const original=JSON.stringify(record),v=eastmoneyAnalysis(record);assert.equal(JSON.stringify(record),original);assert.equal(v.rows[1].profit,'10');assert.equal(v.rows[1].currency,'HKD');assert.equal(v.rows[1].rate,null);assert.equal(v.rows[1].reported_rate_percent,'2.04');assert.equal(v.rows[2].closed,true);assert.equal(v.rows[2].realized,null);assert.equal(v.rows[0].profit_date,'2026-10-19');
 for(const key of ['performance','principal_return','calendar','allocation','risk'])assert.equal(v[key],undefined);
 assert.deepEqual(profitRows(v.rows,{sign:'all',category:'',search:'',sort:'rate_desc'}).map(r=>r.symbol),['00002.HK','000001.SZ','600001.SH']);
});
test('actual Eastmoney entrance opens shared tabs, preserves source precision, privacy and return navigation without historical requests',async()=>{
 const node=document.createElement('div');document.body.append(node);const root=createRoot(node),calls=[];let ledgerOpened=0;
 const request=async op=>{calls.push(op);assert.equal(op.action,'broker_asset_snapshot_read');return {broker_asset_snapshot:record}};
 const render=async authorized=>act(async()=>root.render(h(AssetLiveContext.Provider,{value:false},h(EastmoneyAssets,{owner:'owner',request:authorized?request:undefined,onOpenLedger:()=>ledgerOpened++}))));
 const click=async label=>act(async()=>{const b=[...(node.querySelector('.account-analysis')??node).querySelectorAll('button')].find(b=>b.getAttribute('aria-label')===label||b.textContent===label);assert.ok(b,label);b.click()});
 try{await render(true);await click('账户分析');assert.ok(node.querySelector('.account-analysis[data-kind=eastmoney]'));await click('资产情况');assert.match(node.textContent,/1\.25/);assert.match(node.textContent,/可用金额/);assert.match(node.textContent,/现金余额未提供/);
 await click('收益情况');assert.match(node.textContent,/资料持仓盈亏/);assert.equal(node.querySelector('.analysis-time-strip'),null);await click('打开本地账本');assert.equal(ledgerOpened,1);
 await click('个股盈亏');assert.match(node.textContent,/来源盈亏/);assert.match(node.textContent,/已清仓/);assert.ok(!node.querySelector('.analysis-hero').textContent.includes('30'));
 await act(async()=>node.querySelector('.analysis-profit-row').click());assert.match(node.textContent,/2026-10-19/);await click('返回个股盈亏');await click('隐藏分析金额');assert.ok(!node.querySelector('.analysis-profit-list').textContent.includes('20.00'));await click('分享账户分析');await click('查看文字摘要');assert.ok(!node.querySelector('textarea').value.includes('来源盈亏 20 CNY'));assert.match(node.querySelector('textarea').value,/东方财富资料/);
 await click('返回图片预览');await click('关闭分享内容');await click('返回东方财富资产');assert.equal(node.querySelector('.account-analysis'),null);await click('账户分析');await render(false);assert.equal(node.querySelector('.account-analysis'),null);assert.equal(calls.length,1);
 }finally{await act(async()=>root.unmount());node.remove()}
});
