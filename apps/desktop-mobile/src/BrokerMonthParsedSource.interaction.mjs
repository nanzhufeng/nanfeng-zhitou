import assert from 'node:assert/strict';import {test,after} from 'node:test';import {Window} from 'happy-dom';import {createServer} from 'vite';
import {readFile} from 'node:fs/promises';
const window=new Window({url:'http://synthetic-parsed.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});for(const name of ['window','document','HTMLElement','HTMLInputElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act,StrictMode}=await import('react');const {createRoot}=await import('react-dom/client');const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});const {BrokerMonthParsedSource}=await server.ssrLoadModule('/src/BrokerMonthParsedSource.tsx');after(async()=>{await server.close();await window.happyDOM.close()});
const raw={id:'a'.repeat(64),sha256:'b'.repeat(64),account:'U_SYN_M3',period:'2026-09',version:1};const source='c'.repeat(64);const parsed={raw_id:raw.id,raw_sha256:raw.sha256,parser_version:'ibkr-flex-standard-source-v1|test',parsed_sha256:'d'.repeat(64),source:{broker:'ibkr',account:raw.account,period:raw.period,raw_sha256:raw.sha256,parser_version:'ibkr-flex-standard-source-v1',complete_numeric_schema_verified:false,trades:[{}],positions:[{}],cash_flows:[{}],dividends:[{}],fees:[{}],interest:[{}],corporate_actions:[{}],nav_snapshots:[{}]}};
async function click(c,label){const b=[...c.querySelectorAll('button')].find(b=>b.textContent===label);assert.ok(b,label);assert.equal(b.disabled,false);await act(async()=>{b.click();await new Promise(r=>setTimeout(r,0))});}

test('cash report date and older event timestamp remain separately readable without ledger actions',async()=>{
 const cash={stable_id:'8'.repeat(64),account:raw.account,source_type:'Withholding Tax',date_time_text:'20260815;143000',report_date:'20260920',money:{amount:'-0.123456789',currency:'USD'},description:'SYNTHETIC prior event correction',conid:null,symbol:null};
 const value={...parsed,source:{...parsed.source,trades:[],positions:[],cash_flows:[cash],dividends:[],fees:[],interest:[],corporate_actions:[],nav_snapshots:[]}};
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
 try{await act(async()=>root.render(h(BrokerMonthParsedSource,{raw,source,read:async()=>value,rebuild:async()=>value})));await click(c,'读取已保存解析');const family=c.querySelector('[data-source-family="cash_flows"]');assert.ok(family);const fields=Object.fromEntries([...family.querySelectorAll('dl>div')].map(e=>[e.querySelector('dt').textContent,e.querySelector('dd').textContent]));assert.equal(fields['原当地时间'],'20260815;143000');assert.equal(fields['原报表日期'],'20260920');assert.equal(fields['原金额'],'-0.123456789');assert.match(family.textContent,/不自动回写历史账务/);assert.equal(family.querySelectorAll('button').length,0)}finally{await act(async()=>root.unmount());c.remove()}
});

test('normal monthly review keeps structurally valid unknown trade source read only and clears it on Raw change',async()=>{
 // Representative UI-only response: never a substitute for a real Runtime DTO.
 const unknown={stable_id:'7'.repeat(64),trade_id:'SYN_UNKNOWN',account:raw.account,conid:'202',asset_category:'SYNOTHER',symbol:'SYN_UNKNOWN_ASSET',currency:'USD',date_time_text:'20260916;143000',settlement_date_text:'20260918',raw_fields:{tradeID:'SYN_UNKNOWN',accountId:raw.account,conid:'202',assetCategory:'SYNOTHER',symbol:'SYN_UNKNOWN_ASSET',currency:'USD',dateTime:'20260916;143000',settleDateTarget:'20260918',quantity:'-3',tradePrice:'5'}};
 const version='ibkr-flex-standard-source-v3-partial-trades';const value={...parsed,parser_version:version+'|ui-fixture',source:{...parsed.source,parser_version:version,unsupported_trades:[unknown]}};
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
 try{
  await act(async()=>root.render(h(BrokerMonthParsedSource,{raw,source,read:async()=>value,rebuild:async()=>value})));await click(c,'读取已保存解析');
  const gap=c.querySelector('[aria-label="不支持交易来源缺口"]');assert.ok(gap);assert.match(gap.textContent,/暂不支持的交易 1 行/);assert.match(gap.textContent,/SYNOTHER/);assert.match(gap.textContent,/金融单位未核实/);assert.match(gap.textContent,/不入账/);assert.equal(gap.querySelector('details').open,false);assert.equal(gap.querySelectorAll('button').length,0);
  assert.match(gap.querySelector('pre').textContent,/"quantity": "-3"/);assert.ok(c.textContent.includes('成交：1'));
  await act(async()=>root.render(h(BrokerMonthParsedSource,{raw:{...raw,id:'9'.repeat(64)},source,read:async()=>null,rebuild:async()=>value})));assert.equal(c.querySelector('[aria-label="不支持交易来源缺口"]'),null);
  const {validUnsupportedTrade,BrokerUnsupportedTrades}=await server.ssrLoadModule('/src/BrokerUnsupportedTrades.tsx');assert.equal(validUnsupportedTrade(unknown,raw.account),true);assert.equal(validUnsupportedTrade({...unknown,account:'FOREIGN'},raw.account),false);assert.equal(validUnsupportedTrade(null,raw.account),false);assert.equal(validUnsupportedTrade({...unknown,raw_fields:{...unknown.raw_fields,tradeID:'OTHER'}},raw.account),false);
  await act(async()=>root.render(h(BrokerUnsupportedTrades,{rows:Array.from({length:41},(_,i)=>({...unknown,stable_id:i.toString(16).padStart(64,'0')}))})));assert.equal(c.querySelectorAll('li').length,20);assert.equal(c.querySelector('details').open,false);
  await act(async()=>{const select=c.querySelector('select');select.value='2';select.dispatchEvent(new window.Event('change',{bubbles:true}));});assert.equal(c.querySelectorAll('li').length,1);
 }finally{await act(async()=>root.unmount());c.remove();}
});

test('actual mixed Native monthly DTO exposes supported evidence and explicit unsupported gaps in the normal entry',{skip:!process.env.NANFENG_M3_MIXED_NATIVE_FIXTURE},async()=>{
 const fixture=JSON.parse(await readFile(process.env.NANFENG_M3_MIXED_NATIVE_FIXTURE,'utf8'));
 assert.equal(fixture.isolated_synthetic_only,true);assert.deepEqual(fixture.cold_parsed,fixture.parsed);assert.deepEqual(fixture.cold_nav.receipt,fixture.mixed_nav.receipt);
 assert.equal(fixture.parsed.source.positions.length,1);assert.equal(fixture.parsed.source.unsupported_positions.length,1);assert.equal(fixture.mixed_coverage.source_count,2);assert.equal(fixture.mixed_nav.receipt.status,'unknown');assert.ok(fixture.mixed_nav.receipt.gaps.includes('unsupported_source_positions'));
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
 try{
  await act(async()=>root.render(h(BrokerMonthParsedSource,{raw:fixture.raw,source,read:async()=>fixture.parsed,rebuild:async()=>{throw Error('reading must not rebuild')}})));
  await click(c,'读取已保存解析');const gap=c.querySelector('[aria-label="不支持持仓来源缺口"]');assert.ok(gap);
  assert.ok(gap.textContent.includes('暂不支持的持仓 1 行'));assert.ok(gap.textContent.includes('SYNOTHER'));assert.ok(gap.textContent.includes('SYN_UNSUPPORTED'));assert.ok(gap.textContent.includes('不记账'));assert.ok(gap.textContent.includes('Unknown'));
  assert.equal(gap.querySelector('details').open,false);assert.ok(c.textContent.includes('成交：1'));assert.ok(c.textContent.includes('持仓：1'));assert.ok(c.textContent.includes('现金流：1'));assert.ok(c.textContent.includes('净值快照：1'));
  if(fixture.parsed.source.unsupported_trades?.length){
   assert.equal(fixture.parsed.source.unsupported_trades.length,1);assert.equal(fixture.parsed.source.unsupported_trades[0].raw_fields.quantity,'-3');
   assert.ok(fixture.mixed_nav.receipt.gaps.includes('unsupported_source_trades'));assert.ok(fixture.mixed_coverage.reason.includes('暂不支持交易来源 1 行'));
   const unknown=c.querySelector('[aria-label="不支持交易来源缺口"]');assert.ok(unknown);assert.match(unknown.textContent,/暂不支持的交易 1 行/);assert.match(unknown.textContent,/SYNOTHER/);assert.match(unknown.textContent,/NATIVE_M3_UNKNOWN/);assert.match(unknown.textContent,/金融单位未核实/);assert.match(unknown.textContent,/不入账/);assert.equal(unknown.querySelector('details').open,false);assert.equal(unknown.querySelectorAll('button').length,0);
   const {gap}=await server.ssrLoadModule('/src/BrokerMonthNavSource.tsx');assert.match(gap('unsupported_source_trades'),/交易.*Unknown/);
  }
  const {gap:navGap}=await server.ssrLoadModule('/src/BrokerMonthNavSource.tsx');assert.match(navGap('unsupported_source_positions'),/暂不支持.*Unknown/);
  const {BrokerPositionCoverage}=await server.ssrLoadModule('/src/BrokerPositionCoverage.tsx');const requests=[];
  const channel={owner:fixture.mixed_coverage.owner,accounts:[fixture.financial_before.account],securities:[],request:async op=>{requests.push(op);assert.equal(op.action,'broker_position_coverage');assert.deepEqual(op.scope,fixture.mixed_coverage.scope);return {unlocked:true,readonly:false,broker_position_coverage:fixture.mixed_coverage}},onCommitted:async()=>{}};
  await act(async()=>root.render(h(BrokerPositionCoverage,{parsed:fixture.parsed,source,channel})));
  for(const [label,value] of [['覆盖账户',fixture.mixed_coverage.scope.account],['覆盖报告时刻','160000'],['覆盖UTC偏移','0'],['覆盖数量口径','settled']]){
   const field=c.querySelector(`[aria-label="${label}"]`);assert.ok(field,label);await act(async()=>{Object.getOwnPropertyDescriptor(field.tagName==='SELECT'?window.HTMLSelectElement.prototype:window.HTMLInputElement.prototype,'value').set.call(field,value);field.dispatchEvent(new window.Event(field.tagName==='SELECT'?'change':'input',{bubbles:true}));await new Promise(r=>setTimeout(r,0))});
  }
  await click(c,'审阅全部已解析持仓覆盖');const coverage=c.querySelector('[aria-label="持仓覆盖结果"]');assert.ok(coverage,'actual mixed coverage DTO must include both source rows');assert.ok(coverage.textContent.includes('暂不支持'));assert.ok(coverage.textContent.includes('SYN_UNSUPPORTED'));assert.equal(requests.length,1);
  await act(async()=>root.render(h(BrokerMonthParsedSource,{raw:{...fixture.raw,id:'0'.repeat(64)},source,read:async()=>fixture.parsed})));assert.equal(c.querySelector('[aria-label="不支持持仓来源缺口"]'),null,'switching Raw removes old private review');
 }finally{await act(async()=>root.unmount());c.remove();}
});

test('actual mixed trade Runtime cold DTO remains partial in the normal monthly consumer, separate from legacy position fixture',{skip:!process.env.NANFENG_M3_MIXED_TRADES_NATIVE_FIXTURE},async()=>{
 const fixture=JSON.parse(await readFile(process.env.NANFENG_M3_MIXED_TRADES_NATIVE_FIXTURE,'utf8'));
 assert.equal(fixture.isolated_synthetic_only,true);assert.deepEqual(fixture.cold_parsed,fixture.parsed);assert.deepEqual(fixture.cold_nav.receipt,fixture.mixed_nav.receipt);
 assert.equal(fixture.parsed.source.parser_version,'ibkr-flex-standard-source-v3-partial-trades');assert.ok(fixture.parsed.parser_version.includes('ibkr-flex-source-trades-v2-partial-review'));
 // Runtime exported these two snapshots after excluding only its read clock.
 assert.equal(Object.hasOwn(fixture.financial_before,'as_of_ms'),false);assert.equal(Object.hasOwn(fixture.financial_after,'as_of_ms'),false);assert.deepEqual(fixture.financial_before,fixture.financial_after);assert.equal(fixture.financial_after.view.cash,'1000');assert.ok(Number.isSafeInteger(fixture.fee_financial_after.as_of_ms));
 const fee=fixture.explicit_fee_receipt.provenance.record;assert.equal(fee.stable_id,fixture.parsed.source.fees[0].stable_id);assert.equal(fee.account,'U_SYN_M3');assert.equal(fee.money.currency,'USD');assert.equal(fee.money.amount,'0.25');assert.equal(fixture.fee_financial_after.view.cash,'1000.25');assert.equal(fixture.fee_financial_after.cash_events.length,1);assert.equal(fixture.fee_financial_after.trades.length,0);
 assert.equal(fixture.parsed.source.trades.length,1);assert.equal(fixture.parsed.source.unsupported_trades.length,1);assert.equal(fixture.parsed.source.unsupported_trades[0].raw_fields.quantity,'-3');assert.equal(fixture.parsed.raw_sha256,fixture.raw.sha256);
 assert.equal(fixture.mixed_coverage.status,'partial');assert.equal(fixture.mixed_coverage.source_scope_complete,false);assert.match(fixture.mixed_coverage.reason,/暂不支持交易来源 1 行/);assert.equal(fixture.mixed_nav.receipt.status,'unknown');assert.ok(fixture.mixed_nav.receipt.gaps.includes('unsupported_source_trades'));assert.ok(fixture.mixed_nav.receipt.gaps.includes('unsupported_source_positions'));
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
 try{
  await act(async()=>root.render(h(BrokerMonthParsedSource,{raw:fixture.raw,source,read:async()=>fixture.cold_parsed,rebuild:async()=>{throw Error('cold read must not rebuild')}})));await click(c,'读取已保存解析');
  const unknown=c.querySelector('[aria-label="不支持交易来源缺口"]');assert.ok(unknown);assert.match(unknown.textContent,/暂不支持的交易 1 行/);assert.match(unknown.textContent,/NATIVE_M3_UNKNOWN/);assert.match(unknown.textContent,/金融单位未核实/);assert.equal(unknown.querySelector('details').open,false);assert.equal(unknown.querySelectorAll('button').length,0);assert.match(unknown.querySelector('pre').textContent,/"quantity": "-3"/);assert.ok(c.textContent.includes('成交：1'));assert.ok(c.textContent.includes('现金流：1'));
  const {gap}=await server.ssrLoadModule('/src/BrokerMonthNavSource.tsx');assert.match(gap('unsupported_source_trades'),/交易.*Unknown/);
 }finally{await act(async()=>root.unmount());c.remove();}
});

test('normal archived FS source exposes original corporate review without guessing ratio or posting a trade',async()=>{
 const value={...parsed,source:{...parsed.source,trades:[],positions:[],cash_flows:[],dividends:[],fees:[],interest:[],nav_snapshots:[],corporate_actions:[{stable_id:'ibkr-action-test',external_id:'SYN_FS_1',account:raw.account,conid:'101',symbol:'SYN',asset_category:'STK',source_type:'FS',report_date:'20260910',date_time_text:'20260910;120000',description:'Synthetic explicit source',currency:'USD',quantity:'2',amount:null,proceeds:null,value:null}]}};
 const calls=[];const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
 try{
  await act(async()=>root.render(h(BrokerMonthParsedSource,{raw,source,read:async()=>value,economic:{owner:'1'.repeat(32),accounts:[],securities:[],request:async o=>{calls.push(o);return {}},onCommitted:async()=>{}}})));
  await click(c,'读取已保存解析');
  assert.ok(c.querySelector('[aria-label="本月公司行为来源审阅"]'),'normalized corporate source needs its normal original review entry');
  assert.ok(c.textContent.includes('FS'));assert.ok(c.textContent.includes('不得从相关数量或描述推算比率'));
  assert.equal(c.querySelector('[aria-label="公司行为比率分子"]').value,'');
  assert.equal(c.querySelector('[aria-label="公司行为比率分母"]').value,'');
  assert.deepEqual(calls,[],'merely reading a source never creates a proposal or writes finance');
 }finally{await act(async()=>root.unmount());c.remove();}
});
test('existing monthly parsed source requires explicit rebuild and shows eight unconfirmed source families',async()=>{const c=document.createElement('div');document.body.append(c);const root=createRoot(c);const calls=[];try{await act(async()=>root.render(h(StrictMode,null,h(BrokerMonthParsedSource,{raw,source,read:async(...args)=>{calls.push(['read',...args]);return null},rebuild:async(...args)=>{calls.push(['rebuild',...args]);return parsed}}))));assert.equal(calls.length,0);await click(c,'读取已保存解析');assert.match(c.textContent,/尚无当前版本解析/);const rebuild=[...c.querySelectorAll('button')].find(b=>b.textContent==='从原件重建解析');assert.equal(rebuild.disabled,true);await act(async()=>c.querySelector('[aria-label="确认仅重建来源解析"]').click());await click(c,'从原件重建解析');assert.deepEqual(calls.at(-1),['rebuild',raw.id,source,true]);for(const label of ['成交','持仓','现金流','分红','费用','利息','公司行为','净值快照'])assert.ok(c.textContent.includes(label+'：1'),label);assert.match(c.textContent,/账务提交状态未核验/);assert.ok(!c.querySelector('[aria-label="月档来源与解析版本"]').textContent.includes('尚未确认入账'));assert.match(c.textContent,/完整数字结构尚未核对/);}finally{await act(async()=>root.unmount());c.remove()}});
test('late parsed result cannot enter a different monthly source scope',async()=>{const c=document.createElement('div');document.body.append(c);const root=createRoot(c);let release;const props={raw,source,read:()=>new Promise(r=>{release=r}),rebuild:async()=>parsed};try{await act(async()=>root.render(h(BrokerMonthParsedSource,props)));await click(c,'读取已保存解析');await act(async()=>root.render(h(BrokerMonthParsedSource,{...props,source:'e'.repeat(64)})));await act(async()=>{release(parsed);await new Promise(r=>setTimeout(r,0))});assert.ok(!c.textContent.includes('成交：1'));assert.ok(!c.textContent.includes('来源已解析'));}finally{release?.(parsed);await act(async()=>root.unmount());c.remove()}});
test('unknown rebuild result revokes human confirmation before any retry',async()=>{const c=document.createElement('div');document.body.append(c);const root=createRoot(c);try{await act(async()=>root.render(h(BrokerMonthParsedSource,{raw,source,read:async()=>null,rebuild:async()=>{throw Error('synthetic unknown')}})));await act(async()=>c.querySelector('[aria-label="确认仅重建来源解析"]').click());await click(c,'从原件重建解析');assert.equal(c.querySelector('[aria-label="确认仅重建来源解析"]').checked,false);assert.equal([...c.querySelectorAll('button')].find(b=>b.textContent==='从原件重建解析').disabled,true);assert.match(c.textContent,/请先读取已保存解析/);}finally{await act(async()=>root.unmount());c.remove()}});
test('untyped verification flag and mismatched parser identity cannot display a verified source',async()=>{const c=document.createElement('div');document.body.append(c);const root=createRoot(c);try{for(const bad of [{...parsed,source:{...parsed.source,complete_numeric_schema_verified:'true'}},{...parsed,source:{...parsed.source,parser_version:'wrong-parser'}}]){await act(async()=>root.render(h(BrokerMonthParsedSource,{key:bad.source.parser_version+bad.source.complete_numeric_schema_verified,raw,source,read:async()=>bad,rebuild:async()=>parsed})));await click(c,'读取已保存解析');assert.match(c.textContent,/解析状态未核实/);assert.ok(!c.textContent.includes('成交：1'));}}finally{await act(async()=>root.unmount());c.remove()}});

const cash=(type,amount,id)=>({stable_id:id.repeat(64),account:raw.account,source_type:type,date_time_text:'20260902;120000',money:{currency:'USD',amount},description:'ISOLATED SYNTHETIC source only',conid:type==='Dividends'?'101':null,symbol:type==='Dividends'?'SYNM3':null});
test('unknown monthly rebuild requires readback before renewed human authorization',async()=>{
 const fixturePath=process.env.NANFENG_M3_STANDARD_NATIVE_FIXTURE;
 const fixture=fixturePath?JSON.parse(await readFile(fixturePath,'utf8')):null;
 const selected=fixture?.raw??raw,value=fixture?.parsed??parsed;
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);const calls=[];let readFails=true;
 try{
  await act(async()=>root.render(h(BrokerMonthParsedSource,{raw:selected,source,
   read:async()=>{calls.push('read');if(readFails)throw Error('read unavailable');return value},
   rebuild:async()=>{calls.push('rebuild');throw Error('saved response unknown')}})));
  await act(async()=>c.querySelector('[aria-label="确认仅重建来源解析"]').click());await click(c,'从原件重建解析');
  assert.equal(c.querySelector('[aria-label="确认仅重建来源解析"]').disabled,true,'unknown saved result must be read before new authorization');
  await act(async()=>c.querySelector('[aria-label="确认仅重建来源解析"]').click());
  assert.equal([...c.querySelectorAll('button')].find(b=>b.textContent==='从原件重建解析').disabled,true);
  assert.deepEqual(calls,['rebuild']);
  await click(c,'读取已保存解析');assert.equal(c.querySelector('[aria-label="确认仅重建来源解析"]').disabled,true,'failed read cannot resolve unknown save');assert.deepEqual(calls,['rebuild','read']);
  readFails=false;await click(c,'读取已保存解析');assert.equal(c.querySelector('[aria-label="确认仅重建来源解析"]').disabled,false);
  assert.equal(c.querySelector('[aria-label="确认仅重建来源解析"]').checked,false);assert.deepEqual(calls,['rebuild','read','read']);
  assert.ok(c.querySelector('[aria-label="八类来源审阅"]'));assert.equal([...c.querySelectorAll('button')].find(b=>b.textContent==='从原件重建解析').disabled,true,'readback never renews human authorization');
 }finally{await act(async()=>root.unmount());c.remove();}
});
const readable={...parsed,source:{...parsed.source,
 trades:[{stable_id:'1'.repeat(64),account:raw.account,conid:'101',symbol:'SYNM3',asset_category:'STK',exchange:'NASDAQ',side:'BUY',currency:'USD',quantity:'2',price:'100.123456789',commission:{currency:'USD',amount:'-1'},taxes:'0',date_time_text:'20260915;143000',settlement_date_text:'20260917'}],
 positions:[{stable_id:'2'.repeat(64),account:raw.account,conid:'101',symbol:'SYNM3',asset_category:'STK',currency:'USD',side:'Long',report_date:'20260930',quantity:'2',multiplier:'1',cost_basis_money:'201.246913578',mark_price:'123.456789',position_value:'246.913578',unrealized_pnl:'45.666664422'}],
 cash_flows:[{...cash('Deposits/Withdrawals','100.123456789','3'),money:{currency:'EUR',amount:'100.123456789'}}],dividends:[cash('Dividends','-1.25','4')],fees:[cash('Other Fees','0.25','5')],interest:[cash('Broker Interest Paid','-0.5','6')],
 corporate_actions:[{stable_id:'7'.repeat(64),account:raw.account,conid:'101',symbol:'SYNM3',asset_category:'STK',source_type:'FS',report_date:'20260930',date_time_text:'20260929;120000',description:'synthetic split',currency:'USD',quantity:'0.5',amount:null,proceeds:null,value:null}],
 nav_snapshots:[{stable_id:'8'.repeat(64),account:raw.account,base_currency:'USD',from_date:'20260901',to_date:'20260930',starting:{currency:'USD',amount:'1000'},ending:{currency:'USD',amount:'1099.876543219'},components:{}}]}};
test('eight source families expose exact source values and retain unresolved dividend and corporate meaning',async()=>{
 const nativePath=process.env.NANFENG_M3_STANDARD_NATIVE_FIXTURE;
 const fixture=nativePath?JSON.parse(await readFile(nativePath,'utf8')):null;
 const value=fixture?.parsed??readable,selected=fixture?.raw??raw;
 const original=structuredClone(value),calls=[];const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
 try{await act(async()=>root.render(h(BrokerMonthParsedSource,{raw:selected,source,read:async()=>{calls.push('read');return value},rebuild:async()=>{calls.push('rebuild');return value}})));await click(c,'读取已保存解析');
  const audit=c.querySelector('[aria-label="八类来源审阅"]');assert.ok(audit,'actual monthly entry exposes source rows, not only counts');
  assert.equal(audit.querySelectorAll('details[data-source-family]').length,8);
  for(const literal of ['100.123456789','201.246913578','-1.25','0.25','-0.5','0.5','1099.876543219'])assert.ok(audit.textContent.includes(literal),literal);
  assert.match(audit.textContent,/负普通股息.*更正/);assert.match(audit.textContent,/不推断.*比例/);assert.match(audit.textContent,/未提供/);assert.match(audit.textContent,/不是已确认账务/);
  assert.deepEqual(calls,['read']);assert.deepEqual(value,original);assert.equal(audit.querySelectorAll('button').length,0,'source audit adds no financial write or permanent action');
 }finally{await act(async()=>root.unmount());c.remove();}
});
test('source audit with mismatched account or numeric type shows unknown without coercing values',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
 const bad={...readable,source:{...readable.source,corporate_actions:[{...readable.source.corporate_actions[0],account:'OTHER_ACCOUNT',quantity:'999999'}],nav_snapshots:[{...readable.source.nav_snapshots[0],ending:{currency:'USD',amount:999998}}]}};
 try{await act(async()=>root.render(h(BrokerMonthParsedSource,{raw,source,read:async()=>bad,rebuild:async()=>bad})));await click(c,'读取已保存解析');const audit=c.querySelector('[aria-label="八类来源审阅"]');assert.ok(audit);assert.match(audit.textContent,/来源行未核实/);assert.ok(!audit.textContent.includes('999999'));assert.ok(!audit.textContent.includes('999998'));}
 finally{await act(async()=>root.unmount());c.remove();}
});
test('source audit pages large families without hiding totals and resets the page on Raw scope change',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
 const rows=Array.from({length:41},(_,index)=>({...readable.source.corporate_actions[0],stable_id:(index+1).toString(16).padStart(64,'0')}));
 const value={...readable,source:{...readable.source,corporate_actions:rows}};
 try{
  const props={raw,source,read:async()=>value,rebuild:async()=>value};await act(async()=>root.render(h(BrokerMonthParsedSource,props)));await click(c,'读取已保存解析');
  let family=c.querySelector('[data-source-family="corporate_actions"]');assert.match(family.textContent,/公司行为：41/);assert.equal(family.querySelectorAll('article').length,20);
  await act(async()=>{const select=family.querySelector('select');select.value='2';select.dispatchEvent(new window.Event('change',{bubbles:true}));});
  assert.equal(family.querySelectorAll('article').length,1);assert.match(family.textContent,/公司行为来源 · 41/);
  const nextRaw={...raw,id:'e'.repeat(64),sha256:'f'.repeat(64)};const next={...value,raw_id:nextRaw.id,raw_sha256:nextRaw.sha256,source:{...value.source,raw_sha256:nextRaw.sha256}};
  await act(async()=>root.render(h(BrokerMonthParsedSource,{...props,raw:nextRaw,read:async()=>next})));assert.equal(c.querySelector('[aria-label="八类来源审阅"]'),null);await click(c,'读取已保存解析');
  family=c.querySelector('[data-source-family="corporate_actions"]');assert.equal(family.querySelector('select').value,'0');assert.equal(family.querySelectorAll('article').length,20);
 }finally{await act(async()=>root.unmount());c.remove();}
});
test('source audit optional dividend identifiers remain missing without hiding signed source cash',async()=>{
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
 const value={...readable,source:{...readable.source,dividends:[{...readable.source.dividends[0],conid:null,symbol:null}]}};
 try{await act(async()=>root.render(h(BrokerMonthParsedSource,{raw,source,read:async()=>value,rebuild:async()=>value})));await click(c,'读取已保存解析');const family=c.querySelector('[data-source-family="dividends"]');assert.ok(family.textContent.includes('-1.25'));assert.match(family.textContent,/负普通股息.*更正/);const missing=Object.fromEntries([...family.querySelectorAll('dl>div')].map(e=>[e.querySelector('dt').textContent,e.querySelector('dd').textContent]));assert.equal(missing['代码'],'未提供');assert.equal(missing['Conid'],'未提供');assert.equal(missing['原报表日期'],'未提供');assert.ok(!family.textContent.includes('来源行未核实'));assert.equal(family.querySelectorAll('button').length,0);}
 finally{await act(async()=>root.unmount());c.remove();}
});
test('monthly original version and parser receipt stay inspectable without implying ledger replacement',async()=>{
 const fixturePath=process.env.NANFENG_M3_STANDARD_NATIVE_FIXTURE;
 const fixture=fixturePath?JSON.parse(await readFile(fixturePath,'utf8')):null;
 const selected=fixture?.raw??raw,value=fixture?.parsed??parsed;
 const c=document.createElement('div');document.body.append(c);const root=createRoot(c);
 try{
  await act(async()=>root.render(h(BrokerMonthParsedSource,{raw:selected,source,read:async()=>value,rebuild:async()=>value})));await click(c,'读取已保存解析');
  let identity=c.querySelector('[aria-label="月档来源与解析版本"]');assert.ok(identity,'each parsed section identifies its own original version');
  assert.ok(identity.textContent.includes(selected.period));assert.ok(identity.textContent.includes('原件 v1'));assert.ok(identity.textContent.includes(selected.sha256));assert.ok(identity.textContent.includes(value.parser_version));assert.ok(identity.textContent.includes(value.parsed_sha256));
  const revised={...selected,id:'e'.repeat(64),sha256:'f'.repeat(64),version:3,source_changed:true};const next={...value,raw_id:revised.id,raw_sha256:revised.sha256,source:{...value.source,raw_sha256:revised.sha256}};
  await act(async()=>root.render(h(BrokerMonthParsedSource,{raw:revised,source,read:async()=>next,rebuild:async()=>next})));
  identity=c.querySelector('[aria-label="月档来源与解析版本"]');assert.ok(identity.textContent.includes('原件 v3'));assert.match(identity.textContent,/原件已改版/);assert.match(identity.textContent,/不替换已确认账务/);assert.ok(!identity.textContent.includes(value.parsed_sha256),'old parser result is removed when selecting a different Raw');
  await click(c,'读取已保存解析');assert.ok(identity.textContent.includes(next.parsed_sha256));
 }finally{await act(async()=>root.unmount());c.remove();}
});
