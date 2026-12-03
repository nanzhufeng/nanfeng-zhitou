import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {after, test} from 'node:test';
import {Window} from 'happy-dom';
import {createServer} from 'vite';

const window = new Window({url:'http://fixture.local.invalid',settings:{enableJavaScriptEvaluation:false,disableJavaScriptFileLoading:true,disableCSSFileLoading:true,enableImageFileLoading:false}});
for(const name of ['window','document','HTMLElement','HTMLInputElement','HTMLSelectElement','Event','MouseEvent','Node'])globalThis[name]=name==='window'?window:window[name];
globalThis.IS_REACT_ACT_ENVIRONMENT=true;
const {createElement:h,act}=await import('react');
const {createRoot}=await import('react-dom/client');
const server=await createServer({server:{middlewareMode:true,watch:null},appType:'custom'});
const {HoldingsFlow}=await server.ssrLoadModule('/src/HoldingsFlow.tsx');
after(async()=>{await server.close();await window.happyDOM.close();});

test('uncertain holding comparison requires exact saved-history verification before another submit',async()=>{
  const source={id:'uncertain-source',name:'saved.csv',raw_sha256:'source-hash',cutoff_ms:100000,offset_minutes:0,
    document:{issues:[],rows:[{line:2,account:'U_SYN',currency:'USD',asset_class:'STK',symbol:'ABC',conid:'',report_date:'19700101',quantity:'2',cost:null,issues:[]}]}};
  const other={...source,id:'other-source',name:'other.csv',raw_sha256:'other-hash'};
  const calls=[];let historyReads=0;let submitted;
  const request=async operation=>{calls.push(operation);
    if(operation.action==='holding_sources')return {holding_sources:[source,other].map(item=>({id:item.id,name:item.name,raw_sha256:item.raw_sha256,cutoff_ms:item.cutoff_ms,offset_minutes:0,row_count:1,issue_count:0}))};
    if(operation.action==='holding_source')return {holding_source:operation.id===source.id?source:other};
    if(operation.action==='holding_compare'){submitted=operation.request;throw Error('connection interrupted after write')}
    if(operation.action==='holding_reports_page'){historyReads++;assert.equal(operation.offset,historyReads===1?0:20);return {holding_reports:historyReads===1?Array.from({length:20},(_,index)=>({id:`other-${index}`,file:source,request:index===0?submitted:{...submitted,evidence:'another review'},known_ms:index===0?Date.now()-10000:Date.now()+10000,status:'matched',issues:[],rows:[]})):[{id:'saved-exact',file:source,request:submitted,known_ms:Date.now()+10000,status:'matched',issues:[],rows:[]}]}}
    throw Error(`unexpected ${operation.action}`);
  };
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  const click=async label=>act(async()=>{const button=[...host.querySelectorAll('button')].find(item=>item.textContent.includes(label));assert.ok(button,label);button.click();await new Promise(resolve=>setTimeout(resolve,0));});
  try{
    await act(async()=>root.render(h(HoldingsFlow,{accounts:[{id:'a',label:'合成账户',currency:'USD'}],securities:[],readonly:false,request})));
    await click('读取已归档持仓来源');await click('继续核对 saved.csv');
    await act(async()=>{const account=host.querySelector('[aria-label="持仓账户 USD"]');account.value='a';account.dispatchEvent(new Event('change',{bubbles:true}));
      const basis=host.querySelector('[aria-label="来源数量口径"]');basis.value='settled';basis.dispatchEvent(new Event('change',{bubbles:true}));
      const evidence=[...host.querySelectorAll('input')].find(item=>item.parentElement?.textContent.includes('持仓映射与口径依据'));
      Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(evidence,'本次依据');evidence.dispatchEvent(new Event('input',{bubbles:true}));});
    await click('只读核对持仓');
    assert.match(host.textContent,/结果尚不确定/);
    assert.equal([...host.querySelectorAll('button')].find(item=>item.textContent.includes('只读核对持仓')).disabled,true);
    await click('读取已保存持仓对账');
    assert.match(host.textContent,/本页未找到本次精确核对/);
    assert.equal(calls.filter(call=>call.action==='holding_compare').length,1);
    await click('继续核对 other.csv');await click('丢弃草稿并切换来源');
    assert.match(host.textContent,/上一次持仓核对结果尚不确定/);
    await act(async()=>{const account=host.querySelector('[aria-label="持仓账户 USD"]');account.value='a';account.dispatchEvent(new Event('change',{bubbles:true}));
      const basis=host.querySelector('[aria-label="来源数量口径"]');basis.value='settled';basis.dispatchEvent(new Event('change',{bubbles:true}));
      const evidence=[...host.querySelectorAll('input')].find(item=>item.parentElement?.textContent.includes('持仓映射与口径依据'));
      Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(evidence,'另一来源依据');evidence.dispatchEvent(new Event('input',{bubbles:true}));});
    assert.equal([...host.querySelectorAll('button')].find(item=>item.textContent.includes('只读核对持仓')).disabled,true);
    await click('读取更多已保存持仓对账');
    assert.match(host.textContent,/已在当前身份历史核对到本次持仓报告 saved-exact/);
    assert.ok(host.querySelector('[aria-label="持仓核对结果"]')?.closest('details'),'the old report must only appear in saved history');
    assert.equal(calls.filter(call=>call.action==='holding_compare').length,1);
  }finally{await act(async()=>root.unmount());host.remove();}
});

test('activity holding comparison reuses the previously confirmed cash source owner',async()=>{
  const source={id:'holding-owner',name:'activity.csv',raw_sha256:'owner-hash',cutoff_ms:100000,offset_minutes:0,
    document:{version:'ibkr-chinese-activity-positions-csv-v1',issues:[],rows:[{line:8,account:'U_SYN',currency:'USD',asset_class:'STK',symbol:'ABC',conid:'',report_date:'19700101',quantity:'2',cost:null,issues:[]}]}};
  const calls=[];const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  try{
    await act(async()=>root.render(h(HoldingsFlow,{accounts:[{id:'a',label:'原账户',currency:'USD'},{id:'b',label:'另一账户',currency:'USD'}],securities:[],readonly:false,
      request:async operation=>{calls.push(operation);if(operation.action==='holding_sources')return {holding_sources:[{id:source.id,name:source.name,raw_sha256:source.raw_sha256,cutoff_ms:source.cutoff_ms,offset_minutes:0,row_count:1,issue_count:0}]};if(operation.action==='holding_source')return {holding_source:source};if(operation.action==='activity_cash_mapping')return {activity_cash_mapping:{source_account:'U_SYN',currency:'USD',account:'a'}};throw Error(`unexpected ${operation.action}`)}})));
    await act(async()=>{[...host.querySelectorAll('button')].find(button=>button.textContent.includes('读取已归档持仓来源')).click();});
    await act(async()=>{[...host.querySelectorAll('button')].find(button=>button.textContent.includes('继续核对 activity.csv')).click();await new Promise(resolve=>setTimeout(resolve,0));});
    assert.deepEqual(calls.filter(call=>call.action==='activity_cash_mapping'),[{action:'activity_cash_mapping',source_account:'U_SYN',currency:'USD'}]);
    assert.equal(host.querySelector('[aria-label="持仓账户 USD"]').value,'a');
    assert.match(host.textContent,/已确认券商来源归属：原账户/);
  }finally{await act(async()=>root.unmount());host.remove();}
});

test('archived activity handoff opens exact file without selecting CSV again',async()=>{
  const source={id:'source-activity',name:'activity.csv',raw_sha256:'activity-hash',cutoff_ms:1790503200000,offset_minutes:0,document:{version:'ibkr-chinese-activity-positions-csv-v1',issues:[],rows:[]}};
  const calls=[];
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  try{
    await act(async()=>root.render(h(HoldingsFlow,{accounts:[],securities:[],readonly:false,requestedActivitySource:{fileId:'activity-1',rawSha256:'activity-hash',name:'activity.csv',revision:1},request:async operation=>{calls.push(operation);return {holding_source:source};}})));
    for(const [label,value] of [['持仓来源当地截止时点','2026-09-27T10:00'],['持仓来源 UTC 偏移（分钟）','0']]){
      await act(async()=>{const input=[...host.querySelectorAll('input')].find(item=>item.closest('label')?.textContent.includes(label));assert.ok(input,label);Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(input,value);input.dispatchEvent(new Event('input',{bubbles:true}));});
    }
    await act(async()=>{const button=[...host.querySelectorAll('button')].find(item=>item.textContent.includes('使用已归档活动报表'));assert.ok(button);button.click();});
    assert.deepEqual(calls,[{action:'holding_archive_from_file',file_id:'activity-1',cutoff_ms:1790503200000,offset_minutes:0}]);
    assert.match(host.textContent,/已归档来源 SHA-256 activity-hash/);
    assert.equal(host.querySelector('input[type="file"]')?.files?.length,0);
  }finally{await act(async()=>root.unmount());host.remove();}
});

test('activity holding handoff rejects a receipt with another UTC offset',async()=>{
  const source={id:'wrong-offset',name:'activity.csv',raw_sha256:'activity-hash',cutoff_ms:1790503200000,offset_minutes:60,document:{version:'ibkr-chinese-activity-positions-csv-v1',issues:[],rows:[]}};
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  try{
    await act(async()=>root.render(h(HoldingsFlow,{accounts:[],securities:[],readonly:false,requestedActivitySource:{fileId:'activity-1',rawSha256:'activity-hash',name:'activity.csv',revision:1},request:async operation=>({holding_source:source})})));
    await act(async()=>{const cutoff=host.querySelector('input[type="datetime-local"]');Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(cutoff,'2026-09-27T10:00');cutoff.dispatchEvent(new Event('input',{bubbles:true}));
      const offset=host.querySelector('input[type="number"]');Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(offset,'0');offset.dispatchEvent(new Event('input',{bubbles:true}));});
    await act(async()=>{[...host.querySelectorAll('button')].find(button=>button.textContent.includes('使用已归档活动报表')).click();});
    assert.equal(host.querySelector('h3'),null);
    assert.match(host.querySelector('[role="alert"]')?.textContent??'',/UTC 偏移.*不匹配/);
  }finally{await act(async()=>root.unmount());host.remove();}
});

test('late activity handoff cannot open an earlier file after the target changes at the same revision',async()=>{
  const source={id:'earlier-file-holding',name:'activity.csv',raw_sha256:'same-bytes',cutoff_ms:1790503200000,offset_minutes:0,document:{version:'ibkr-chinese-activity-positions-csv-v1',issues:[],rows:[]}};
  let answer;const response=new Promise(resolve=>{answer=resolve});const calls=[];
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  const props={accounts:[],securities:[],readonly:false,request:async operation=>{calls.push(operation);return response}};
  try{
    await act(async()=>root.render(h(HoldingsFlow,{...props,requestedActivitySource:{fileId:'file-a',rawSha256:'same-bytes',name:'activity.csv',revision:1}})));
    await act(async()=>{const cutoff=host.querySelector('input[type="datetime-local"]');Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(cutoff,'2026-09-27T10:00');cutoff.dispatchEvent(new Event('input',{bubbles:true}));
      const offset=host.querySelector('input[type="number"]');Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(offset,'0');offset.dispatchEvent(new Event('input',{bubbles:true}));});
    await act(async()=>{[...host.querySelectorAll('button')].find(button=>button.textContent.includes('使用已归档活动报表')).click();await new Promise(resolve=>setTimeout(resolve,0));});
    assert.equal(calls[0]?.file_id,'file-a');
    await act(async()=>root.render(h(HoldingsFlow,{...props,requestedActivitySource:{fileId:'file-b',rawSha256:'same-bytes',name:'activity.csv',revision:1}})));
    await act(async()=>{answer({holding_source:source});await new Promise(resolve=>setTimeout(resolve,0));});
    assert.equal(host.querySelector('h3'),null);
  }finally{await act(async()=>root.unmount());host.remove();}
});

test('activity positions are shown as a limited source comparison with cost disabled',async()=>{
  const source={id:'activity-source',name:'activity.csv',raw_sha256:'activity-hash',cutoff_ms:100000,offset_minutes:0,
    document:{version:'ibkr-chinese-activity-positions-csv-v1',issues:['中文活动报表未提供逐行合约编号'],
      rows:[{line:8,account:'U_SYN',currency:'USD',asset_class:'STK',symbol:'ABC',conid:'',report_date:'19700101',quantity:'2',cost:null,issues:[]}]}};
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  try{
    await act(async()=>root.render(h(HoldingsFlow,{accounts:[{id:'account-1',label:'合成账户',currency:'USD'}],securities:[],readonly:false,
      request:async operation=>operation.action==='holding_sources'?{holding_sources:[{id:source.id,name:source.name,raw_sha256:source.raw_sha256,cutoff_ms:source.cutoff_ms,offset_minutes:0,row_count:1,issue_count:1}]}:operation.action==='holding_source'?{holding_source:source}:Promise.reject(new Error('unexpected'))})));
    await act(async()=>{[...host.querySelectorAll('button')].find(button=>button.textContent.includes('读取已归档持仓来源')).click();});
    await act(async()=>{[...host.querySelectorAll('button')].find(button=>button.textContent.includes('继续核对 activity.csv')).click();});
    assert.match(host.textContent,/中文活动报表.*仅比较.*数量/);
    assert.match(host.textContent,/Conid 未提供/);
    const cost=[...host.querySelectorAll('input[type="checkbox"]')].find(input=>input.parentElement?.textContent.includes('来源成本'));
    assert.equal(cost?.disabled,true);
  }finally{await act(async()=>root.unmount());host.remove();}
});

test('reopen archived holding source and finish comparison without reuploading',async()=>{
  const source={id:'source-1',name:'saved-holdings.csv',raw_sha256:'source-hash',cutoff_ms:100000,offset_minutes:0,
    document:{issues:[],rows:[{line:2,account:'U_SYN',currency:'USD',asset_class:'STK',symbol:'AAPL',conid:'123',report_date:'19700101',quantity:'2',cost:'201',issues:[]}]}};
  const calls=[];
  const request=async operation=>{
    calls.push(operation);
    if(operation.action==='holding_sources')return {holding_sources:[{id:source.id,name:source.name,raw_sha256:source.raw_sha256,cutoff_ms:source.cutoff_ms,offset_minutes:0,row_count:1,issue_count:0}]};
    if(operation.action==='holding_source')return {holding_source:source};
    if(operation.action==='holding_compare')return {holding_report:{id:'report-1',file:source,request:operation.request,status:'matched',issues:[],rows:[]}};
    throw Error(`unexpected ${operation.action}`);
  };
  const host=document.createElement('div');document.body.append(host);
  const root=createRoot(host);
  await act(async()=>root.render(h(HoldingsFlow,{accounts:[{id:'account-1',label:'合成账户',currency:'USD'}],
    securities:[{listing:'listing-1',symbol:'AAPL',name:'AAPL',currency:'USD',venue:'XNAS',kind:'stock'}],readonly:false,request})));
  const click=async label=>act(async()=>{const button=[...host.querySelectorAll('button')].find(item=>item.textContent.includes(label));assert.ok(button,label);button.click();await new Promise(resolve=>setTimeout(resolve,0));});
  const select=async(label,value)=>act(async()=>{const control=host.querySelector(`[aria-label="${label}"]`);assert.ok(control,label);control.value=value;control.dispatchEvent(new Event('change',{bubbles:true}));});
  await click('读取已归档持仓来源');
  await click('继续核对 saved-holdings.csv');
  assert.match(host.textContent,/saved-holdings.csv/);
  await select('持仓账户 USD','account-1');
  await select('持仓证券 2','listing-1');
  await select('来源数量口径','settled');
  await act(async()=>{const input=[...host.querySelectorAll('input')].find(item=>item.parentElement?.textContent.includes('持仓映射与口径依据'));
    Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(input,'合成来源范围已核对');
    input.dispatchEvent(new Event('input',{bubbles:true}));});
  await click('只读核对持仓');
  assert.deepEqual(calls.map(call=>call.action),['holding_sources','holding_source','holding_compare']);
  assert.equal(calls[1].id,source.id);
  assert.equal(calls[2].request.file_id,source.id);
  assert.match(host.textContent,/持仓核对：matched/);
  await select('来源数量口径','trade_date');
  assert.equal(Boolean(host.querySelector('[aria-label="持仓核对结果"]')),false,'changing the comparison basis must invalidate the prior result');
  await act(async()=>{const input=host.querySelector('input[type="datetime-local"]');
    Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(input,'2026-09-27T10:00');
    input.dispatchEvent(new Event('input',{bubbles:true}));});
  assert.equal(host.querySelector('h3')?.textContent,source.name,'editing the next upload policy must retain the opened archived source');
  await act(async()=>root.unmount());host.remove();
});

test('a comparison for another archived holding source is never shown as the current result',async()=>{
  const source={id:'source-a',name:'current.csv',raw_sha256:'sha-a',cutoff_ms:100000,offset_minutes:0,
    document:{issues:[],rows:[{line:2,account:'U_SYN',currency:'USD',asset_class:'STK',symbol:'AAPL',conid:'123',report_date:'19700101',quantity:'2',cost:'201',issues:[]}]}};
  const other={...source,id:'source-b',name:'other.csv',raw_sha256:'sha-b'};
  const calls=[];
  const request=async operation=>{calls.push(operation.action);
    if(operation.action==='holding_sources')return {holding_sources:[{id:source.id,name:source.name,raw_sha256:source.raw_sha256,cutoff_ms:source.cutoff_ms,offset_minutes:0,row_count:1,issue_count:0}]};
    if(operation.action==='holding_source')return {holding_source:source};
    if(operation.action==='holding_compare')return {holding_report:{id:'wrong-report',file:other,status:'matched',issues:[],rows:[]}};
    throw Error(`unexpected ${operation.action}`);
  };
  const host=document.createElement('div');document.body.append(host);
  const root=createRoot(host);
  try{
    await act(async()=>root.render(h(HoldingsFlow,{accounts:[{id:'account-1',label:'合成账户',currency:'USD'}],securities:[],readonly:false,request})));
    const click=async label=>act(async()=>{const button=[...host.querySelectorAll('button')].find(item=>item.textContent.includes(label));assert.ok(button,label);button.click();await new Promise(resolve=>setTimeout(resolve,0));});
    const select=async(label,value)=>act(async()=>{const control=host.querySelector(`[aria-label="${label}"]`);assert.ok(control,label);control.value=value;control.dispatchEvent(new Event('change',{bubbles:true}));});
    await click('读取已归档持仓来源');
    await click('继续核对 current.csv');
    await select('持仓账户 USD','account-1');
    await select('来源数量口径','settled');
    await act(async()=>{const input=[...host.querySelectorAll('input')].find(item=>item.parentElement?.textContent.includes('持仓映射与口径依据'));
      Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(input,'合成来源已核对');input.dispatchEvent(new Event('input',{bubbles:true}));});
    await click('只读核对持仓');
    assert.deepEqual(calls,['holding_sources','holding_source','holding_compare']);
    assert.equal(Boolean(host.querySelector('[aria-label="持仓核对结果"]')),false);
    assert.match(host.querySelector('[role="alert"]')?.textContent??'',/来源.*不匹配/);
  }finally{await act(async()=>root.unmount());host.remove();}
});

test('a comparison for another account mapping of the same source is never shown as the current result',async()=>{
  const source={id:'source-a',name:'current.csv',raw_sha256:'sha-a',cutoff_ms:100000,offset_minutes:0,
    document:{issues:[],rows:[{line:2,account:'U_SYN',currency:'USD',asset_class:'STK',symbol:'AAPL',conid:'123',report_date:'19700101',quantity:'2',cost:'201',issues:[]}]}};
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  const request=async operation=>{
    if(operation.action==='holding_sources')return {holding_sources:[{id:source.id,name:source.name,raw_sha256:source.raw_sha256,cutoff_ms:source.cutoff_ms,offset_minutes:0,row_count:1,issue_count:0}]};
    if(operation.action==='holding_source')return {holding_source:source};
    assert.equal(operation.action,'holding_compare');
    return {holding_report:{id:'wrong-scope-report',file:source,request:{...operation.request,scopes:[{source_account:'U_SYN',account:'account-2',complete:false}]},status:'matched',issues:[],rows:[]}};
  };
  const click=async label=>act(async()=>{[...host.querySelectorAll('button')].find(item=>item.textContent.includes(label)).click();await new Promise(resolve=>setTimeout(resolve,0));});
  const select=async(label,value)=>act(async()=>{const control=host.querySelector(`[aria-label="${label}"]`);control.value=value;control.dispatchEvent(new Event('change',{bubbles:true}));});
  try{
    await act(async()=>root.render(h(HoldingsFlow,{accounts:[{id:'account-1',label:'本次账户',currency:'USD'},{id:'account-2',label:'另一账户',currency:'USD'}],securities:[],readonly:false,request})));
    await click('读取已归档持仓来源');await click('继续核对 current.csv');
    await select('持仓账户 USD','account-1');await select('来源数量口径','settled');
    await act(async()=>{const input=[...host.querySelectorAll('input')].find(item=>item.parentElement?.textContent.includes('持仓映射与口径依据'));Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(input,'本人核对账户归属');input.dispatchEvent(new Event('input',{bubbles:true}));});
    await click('只读核对持仓');
    assert.equal(Boolean(host.querySelector('[aria-label="持仓核对结果"]')),false);
    assert.match(host.querySelector('[role="alert"]')?.textContent??'',/映射|口径/);
  }finally{await act(async()=>root.unmount());host.remove();}
});

test('opening an archived holding source rejects a response for another file',async()=>{
  const summary={id:'source-a',name:'current.csv',raw_sha256:'sha-a',cutoff_ms:100000,offset_minutes:0,row_count:1,issue_count:0};
  const other={id:'source-b',name:'other.csv',raw_sha256:'sha-b',cutoff_ms:100000,
    document:{issues:[],rows:[{line:2,account:'U_SYN',currency:'USD',asset_class:'STK',symbol:'AAPL',conid:'123',report_date:'19700101',quantity:'2',cost:'201',issues:[]}]}};
  const request=async operation=>{
    if(operation.action==='holding_sources')return {holding_sources:[summary]};
    if(operation.action==='holding_source')return {holding_source:other};
    throw Error(`unexpected ${operation.action}`);
  };
  const host=document.createElement('div');document.body.append(host);
  const root=createRoot(host);
  try{
    await act(async()=>root.render(h(HoldingsFlow,{accounts:[],securities:[],readonly:false,request})));
    const click=async label=>act(async()=>{const button=[...host.querySelectorAll('button')].find(item=>item.textContent.includes(label));assert.ok(button,label);button.click();await new Promise(resolve=>setTimeout(resolve,0));});
    await click('读取已归档持仓来源');
    await click('继续核对 current.csv');
    assert.equal(Boolean(host.querySelector('[aria-label="来源数量口径"]')),false);
    assert.match(host.querySelector('[role="alert"]')?.textContent??'',/来源.*不匹配/);
  }finally{await act(async()=>root.unmount());host.remove();}
});

test('a failed local holding-file read keeps the opened source and allows the same file to be retried',async()=>{
  const previousTimezone=process.env.TZ;process.env.TZ='Asia/Shanghai';
  const current={id:'source-a',name:'current.csv',raw_sha256:'sha-a',cutoff_ms:100000,
    document:{issues:[],rows:[]}};
  const next={...current,id:'source-b',name:'retry.csv',raw_sha256:createHash('sha256').update(Buffer.from([1,2,3])).digest('hex'),cutoff_ms:Date.parse('2026-09-27T10:00:00Z'),offset_minutes:0};
  const calls=[];
  const request=async operation=>{calls.push(operation.action);
    if(operation.action==='holding_sources')return {holding_sources:[{id:current.id,name:current.name,raw_sha256:current.raw_sha256,cutoff_ms:current.cutoff_ms,offset_minutes:0,row_count:0,issue_count:0}]};
    if(operation.action==='holding_source')return {holding_source:current};
    if(operation.action==='holding_archive')return {holding_source:next};
    throw Error(`unexpected ${operation.action}`);
  };
  const host=document.createElement('div');document.body.append(host);
  const root=createRoot(host);
  try{
    await act(async()=>root.render(h(HoldingsFlow,{accounts:[],securities:[],readonly:false,request})));
    const click=async label=>act(async()=>{const button=[...host.querySelectorAll('button')].find(item=>item.textContent.includes(label));assert.ok(button,label);button.click();await new Promise(resolve=>setTimeout(resolve,0));});
    await click('读取已归档持仓来源');
    await click('继续核对 current.csv');
    await act(async()=>{const input=host.querySelector('input[type="datetime-local"]');
      Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(input,'2026-09-27T10:00');input.dispatchEvent(new Event('input',{bubbles:true}));
      const offset=host.querySelector('input[type="number"]');Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(offset,'0');offset.dispatchEvent(new Event('input',{bubbles:true}));});
    const file=new window.File(['synthetic'],'retry.csv',{type:'text/csv'});
    let reads=0;
    Object.defineProperty(file,'arrayBuffer',{value:async()=>{if(++reads===1)throw new Error('synthetic read failure');return new Uint8Array([1,2,3]).buffer;}});
    const input=host.querySelector('[aria-label="选择持仓 CSV"]');
    Object.defineProperty(input,'files',{configurable:true,value:[file]});
    Object.defineProperty(input,'value',{configurable:true,writable:true,value:'selected-file'});
    await act(async()=>{input.dispatchEvent(new Event('change',{bubbles:true}));await new Promise(resolve=>setTimeout(resolve,0));});
    assert.equal(host.querySelector('h3')?.textContent,current.name);
    assert.match(host.querySelector('[role="alert"]')?.textContent??'',/读取.*失败.*重新选择/);
    assert.equal(input.value,'','the same file must be selectable again');
    assert.deepEqual(calls,['holding_sources','holding_source']);
    await act(async()=>{input.dispatchEvent(new Event('change',{bubbles:true}));for(let attempt=0;attempt<100&&!calls.includes('holding_archive');attempt++)await new Promise(resolve=>setTimeout(resolve,10));});
    assert.deepEqual(calls,['holding_sources','holding_source','holding_archive']);
    assert.equal(calls.length,3);
    assert.equal(host.querySelector('h3')?.textContent,next.name);
  }finally{await act(async()=>root.unmount());host.remove();process.env.TZ=previousTimezone;}
});

test('a holding archive response for different bytes cannot replace the opened source',async()=>{
  const current={id:'source-a',name:'current.csv',raw_sha256:'old-hash',cutoff_ms:100000,document:{issues:[],rows:[]}};
  const cutoffMs=Date.parse('2026-09-27T10:00:00Z');
  const wrong={...current,id:'wrong-bytes',name:'same.csv',raw_sha256:'0'.repeat(64),cutoff_ms:cutoffMs};
  const request=async operation=>{
    if(operation.action==='holding_sources')return {holding_sources:[{id:current.id,name:current.name,raw_sha256:current.raw_sha256,cutoff_ms:current.cutoff_ms,offset_minutes:0,row_count:0,issue_count:0}]};
    if(operation.action==='holding_source')return {holding_source:current};
    assert.equal(operation.action,'holding_archive');return {holding_source:wrong};
  };
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  try{
    await act(async()=>root.render(h(HoldingsFlow,{accounts:[],securities:[],readonly:false,request})));
    await act(async()=>{[...host.querySelectorAll('button')].find(item=>item.textContent.includes('读取已归档持仓来源')).click();await new Promise(resolve=>setTimeout(resolve,0));});
    await act(async()=>{[...host.querySelectorAll('button')].find(item=>item.textContent.includes('继续核对 current.csv')).click();await new Promise(resolve=>setTimeout(resolve,0));});
    await act(async()=>{const cutoff=host.querySelector('input[type="datetime-local"]');Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(cutoff,'2026-09-27T10:00');cutoff.dispatchEvent(new Event('input',{bubbles:true}));const offset=host.querySelector('input[type="number"]');Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(offset,'0');offset.dispatchEvent(new Event('input',{bubbles:true}));});
    await act(async()=>{const input=host.querySelector('[aria-label="选择持仓 CSV"]');Object.defineProperty(input,'files',{configurable:true,value:[new window.File(['first bytes'],'same.csv',{type:'text/csv'})]});input.dispatchEvent(new Event('change',{bubbles:true}));await new Promise(resolve=>setTimeout(resolve,0));});
    await act(async()=>{for(let attempt=0;attempt<50&&!host.querySelector('[role="alert"]');attempt++)await new Promise(resolve=>setTimeout(resolve,10));});
    assert.equal(host.querySelector('h3')?.textContent,current.name);
    assert.match(host.querySelector('[role="alert"]')?.textContent??'',/原文哈希不匹配/);
  }finally{await act(async()=>root.unmount());host.remove();}
});

test('switching a holding source asks before discarding an edited comparison draft',async()=>{
  const first={id:'source-a',name:'first.csv',raw_sha256:'hash-a',cutoff_ms:100000,
    document:{issues:[],rows:[{line:2,account:'U_SYN',currency:'USD',asset_class:'STK',symbol:'ABC',conid:'',report_date:'19700101',quantity:'2',cost:null,issues:[]}]}};
  const second={...first,id:'source-b',name:'second.csv',raw_sha256:'hash-b'};
  const calls=[];
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  const click=async label=>act(async()=>{const button=[...host.querySelectorAll('button')].find(item=>item.textContent.includes(label));assert.ok(button,label);button.click();await new Promise(resolve=>setTimeout(resolve,0));});
  try{
    await act(async()=>root.render(h(HoldingsFlow,{accounts:[{id:'account-1',label:'合成账户',currency:'USD'}],securities:[],readonly:false,
      request:async operation=>{calls.push(operation);if(operation.action==='holding_sources')return {holding_sources:[first,second].map(source=>({id:source.id,name:source.name,raw_sha256:source.raw_sha256,cutoff_ms:source.cutoff_ms,offset_minutes:0,row_count:1,issue_count:0}))};if(operation.action==='holding_source')return {holding_source:operation.id===first.id?first:second};throw Error(`unexpected ${operation.action}`);}})));
    await click('读取已归档持仓来源');
    await click('继续核对 first.csv');
    await act(async()=>{const control=host.querySelector('[aria-label="持仓账户 USD"]');control.value='account-1';control.dispatchEvent(new Event('change',{bubbles:true}));});
    await click('继续核对 second.csv');
    assert.equal(host.querySelector('h3')?.textContent,'first.csv');
    assert.equal(calls.filter(call=>call.action==='holding_source').length,1);
    assert.match(host.textContent,/当前持仓映射草稿尚未保存/);
    await click('继续审阅当前来源');
    assert.equal(host.querySelector('[aria-label="持仓账户 USD"]').value,'account-1');
    await click('继续核对 second.csv');
    await click('丢弃草稿并切换来源');
    assert.equal(host.querySelector('h3')?.textContent,'second.csv');
    assert.equal(host.querySelector('[aria-label="持仓账户 USD"]').value,'');
    assert.deepEqual(calls.filter(call=>call.action==='holding_source').map(call=>call.id),['source-a','source-b']);
  }finally{await act(async()=>root.unmount());host.remove();}
});

test('uploading another holding CSV waits for explicit draft discard',async()=>{
  const current={id:'source-a',name:'first.csv',raw_sha256:'hash-a',cutoff_ms:100000,
    document:{issues:[],rows:[{line:2,account:'U_SYN',currency:'USD',asset_class:'STK',symbol:'ABC',conid:'',report_date:'19700101',quantity:'2',cost:null,issues:[]}]}};
  const bytes=new Uint8Array([1,2,3]);
  const uploaded={...current,id:'source-b',name:'next.csv',raw_sha256:createHash('sha256').update(bytes).digest('hex'),cutoff_ms:Date.parse('2026-09-27T10:00:00Z'),offset_minutes:0};
  const calls=[];const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  try{
    await act(async()=>root.render(h(HoldingsFlow,{accounts:[{id:'account-1',label:'合成账户',currency:'USD'}],securities:[],readonly:false,
      request:async operation=>{calls.push(operation.action);if(operation.action==='holding_sources')return {holding_sources:[{id:current.id,name:current.name,raw_sha256:current.raw_sha256,cutoff_ms:current.cutoff_ms,offset_minutes:0,row_count:1,issue_count:0}]};if(operation.action==='holding_source')return {holding_source:current};if(operation.action==='holding_archive')return {holding_source:uploaded};throw Error(`unexpected ${operation.action}`);}})));
    await act(async()=>{[...host.querySelectorAll('button')].find(item=>item.textContent.includes('读取已归档持仓来源')).click();});
    await act(async()=>{[...host.querySelectorAll('button')].find(item=>item.textContent.includes('继续核对 first.csv')).click();});
    await act(async()=>{const control=host.querySelector('[aria-label="持仓账户 USD"]');control.value='account-1';control.dispatchEvent(new Event('change',{bubbles:true}));
      const cutoff=host.querySelector('input[type="datetime-local"]');Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(cutoff,'2026-09-27T10:00');cutoff.dispatchEvent(new Event('input',{bubbles:true}));
      const offset=host.querySelector('input[type="number"]');Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(offset,'0');offset.dispatchEvent(new Event('input',{bubbles:true}));});
    const file=new window.File(['synthetic'],'next.csv',{type:'text/csv'});Object.defineProperty(file,'arrayBuffer',{value:async()=>bytes.buffer});
    await act(async()=>{const input=host.querySelector('[aria-label="选择持仓 CSV"]');Object.defineProperty(input,'files',{configurable:true,value:[file]});input.dispatchEvent(new Event('change',{bubbles:true}));});
    assert.deepEqual(calls,['holding_sources','holding_source']);
    assert.equal(host.querySelector('h3')?.textContent,'first.csv');
    assert.match(host.textContent,/当前持仓映射草稿尚未保存/);
    await act(async()=>{[...host.querySelectorAll('button')].find(item=>item.textContent.includes('丢弃草稿并切换来源')).click();for(let attempt=0;attempt<100&&!calls.includes('holding_archive');attempt++)await new Promise(resolve=>setTimeout(resolve,10));});
    assert.deepEqual(calls,['holding_sources','holding_source','holding_archive']);
    assert.equal(host.querySelector('h3')?.textContent,'next.csv');
  }finally{await act(async()=>root.unmount());host.remove();}
});

test('lost holding archive receipt is recovered through an exact archived source without another upload',async()=>{
  const bytes=new Uint8Array([1,2,3]);const cutoffMs=Date.parse('2026-09-27T10:00:00Z');
  const source={id:'saved-after-loss',name:'source.csv',raw_sha256:createHash('sha256').update(bytes).digest('hex'),cutoff_ms:cutoffMs,offset_minutes:0,document:{issues:[],rows:[]}};
  const summary={id:source.id,name:source.name,raw_sha256:source.raw_sha256,cutoff_ms:source.cutoff_ms,offset_minutes:0,row_count:0,issue_count:0};
  let inventoryReads=0;const calls=[];const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  const click=async label=>act(async()=>{const button=[...host.querySelectorAll('button')].find(item=>item.textContent.includes(label));assert.ok(button,label);button.click();await new Promise(resolve=>setTimeout(resolve,0));});
  try{
    await act(async()=>root.render(h(HoldingsFlow,{accounts:[],securities:[],readonly:false,request:async operation=>{calls.push(operation);
      if(operation.action==='holding_sources')return {holding_sources:++inventoryReads===1?[]:[summary]};
      if(operation.action==='holding_archive')return {};
      if(operation.action==='holding_source')return {holding_source:source};
      throw Error(`unexpected ${operation.action}`);
    }})));
    await act(async()=>{const cutoff=host.querySelector('input[type="datetime-local"]');Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(cutoff,'2026-09-27T10:00');cutoff.dispatchEvent(new Event('input',{bubbles:true}));
      const offset=host.querySelector('input[type="number"]');Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(offset,'0');offset.dispatchEvent(new Event('input',{bubbles:true}));});
    const file=new window.File(['synthetic'],'source.csv',{type:'text/csv'});Object.defineProperty(file,'arrayBuffer',{value:async()=>bytes.buffer});
    await act(async()=>{const input=host.querySelector('[aria-label="选择持仓 CSV"]');Object.defineProperty(input,'files',{configurable:true,value:[file]});input.dispatchEvent(new Event('change',{bubbles:true}));for(let attempt=0;attempt<100&&!host.textContent.includes('归档结果尚不确定');attempt++)await new Promise(resolve=>setTimeout(resolve,10));});
    assert.match(host.textContent,/归档结果尚不确定/);
    assert.equal(host.querySelector('[aria-label="选择持仓 CSV"]').disabled,true);
    await click('读取已归档持仓来源');
    assert.match(host.textContent,/最近 20 条.*未找到/);
    assert.ok([...host.querySelectorAll('button')].some(button=>button.textContent.includes('已核对完整来源目录，重新允许上传')));
    await click('读取已归档持仓来源');
    assert.match(host.textContent,/已找到同一原文和截止时点/);
    assert.equal([...host.querySelectorAll('button')].some(button=>button.textContent.includes('已核对完整来源目录，重新允许上传')),false);
    await click('继续核对 source.csv');
    assert.equal(host.querySelector('h3')?.textContent,'source.csv');
    assert.equal(host.querySelector('[aria-label="选择持仓 CSV"]').disabled,false);
    assert.equal(calls.filter(call=>call.action==='holding_archive').length,1);
  }finally{await act(async()=>root.unmount());host.remove();}
});

test('an absent holding archive can be explicitly retried only after the full saved-source list is checked',async()=>{
  const bytes=new Uint8Array([4,5,6]);const cutoffMs=Date.parse('2026-09-27T10:00:00Z');let archives=0;
  const source={id:'on-retry',name:'retry.csv',raw_sha256:createHash('sha256').update(bytes).digest('hex'),cutoff_ms:cutoffMs,offset_minutes:0,document:{issues:[],rows:[]}};
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  try{
    await act(async()=>root.render(h(HoldingsFlow,{accounts:[],securities:[],readonly:false,request:async operation=>{
      if(operation.action==='holding_archive')return ++archives===1?{}:{holding_source:source};
      if(operation.action==='holding_sources')return {holding_sources:[]};
      throw Error(`unexpected ${operation.action}`);
    }})));
    await act(async()=>{const cutoff=host.querySelector('input[type="datetime-local"]');Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(cutoff,'2026-09-27T10:00');cutoff.dispatchEvent(new Event('input',{bubbles:true}));
      const offset=host.querySelector('input[type="number"]');Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(offset,'0');offset.dispatchEvent(new Event('input',{bubbles:true}));});
    const file=new window.File(['synthetic'],'retry.csv',{type:'text/csv'});Object.defineProperty(file,'arrayBuffer',{value:async()=>bytes.buffer});
    const choose=async()=>act(async()=>{const before=archives;const input=host.querySelector('[aria-label="选择持仓 CSV"]');Object.defineProperty(input,'files',{configurable:true,value:[file]});input.dispatchEvent(new Event('change',{bubbles:true}));for(let attempt=0;attempt<100&&archives===before;attempt++)await new Promise(resolve=>setTimeout(resolve,10));});
    await choose();assert.equal(archives,1);assert.equal(host.querySelector('[aria-label="选择持仓 CSV"]').disabled,true);
    await act(async()=>{[...host.querySelectorAll('button')].find(button=>button.textContent.includes('读取已归档持仓来源')).click();});
    await act(async()=>{[...host.querySelectorAll('button')].find(button=>button.textContent.includes('已核对完整来源目录，重新允许上传')).click();});
    assert.equal(host.querySelector('[aria-label="选择持仓 CSV"]').disabled,false);
    await choose();assert.equal(archives,2);assert.equal(host.querySelector('h3')?.textContent,'retry.csv');
  }finally{await act(async()=>root.unmount());host.remove();}
});

test('an already open exact holding source can resolve a lost archive receipt',async()=>{
  const bytes=new Uint8Array([7,8,9]);const cutoffMs=Date.parse('2026-09-27T10:00:00Z');
  const source={id:'already-open',name:'same.csv',raw_sha256:createHash('sha256').update(bytes).digest('hex'),cutoff_ms:cutoffMs,offset_minutes:0,document:{issues:[],rows:[]}};
  const summary={id:source.id,name:source.name,raw_sha256:source.raw_sha256,cutoff_ms:source.cutoff_ms,offset_minutes:0,row_count:0,issue_count:0};
  const host=document.createElement('div');document.body.append(host);const root=createRoot(host);
  const click=async label=>act(async()=>{const button=[...host.querySelectorAll('button')].find(item=>item.textContent.includes(label));assert.ok(button,label);button.click();await new Promise(resolve=>setTimeout(resolve,0));});
  try{
    await act(async()=>root.render(h(HoldingsFlow,{accounts:[],securities:[],readonly:false,request:async operation=>{
      if(operation.action==='holding_sources')return {holding_sources:[summary]};
      if(operation.action==='holding_source')return {holding_source:source};
      if(operation.action==='holding_archive')return {};
      throw Error(`unexpected ${operation.action}`);
    }})));
    await click('读取已归档持仓来源');await click('继续核对 same.csv');
    await act(async()=>{const cutoff=host.querySelector('input[type="datetime-local"]');Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(cutoff,'2026-09-27T10:00');cutoff.dispatchEvent(new Event('input',{bubbles:true}));
      const offset=host.querySelector('input[type="number"]');Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype,'value').set.call(offset,'0');offset.dispatchEvent(new Event('input',{bubbles:true}));});
    const file=new window.File(['synthetic'],'same.csv',{type:'text/csv'});Object.defineProperty(file,'arrayBuffer',{value:async()=>bytes.buffer});
    await act(async()=>{const input=host.querySelector('[aria-label="选择持仓 CSV"]');Object.defineProperty(input,'files',{configurable:true,value:[file]});input.dispatchEvent(new Event('change',{bubbles:true}));for(let attempt=0;attempt<100&&!host.textContent.includes('归档结果尚不确定');attempt++)await new Promise(resolve=>setTimeout(resolve,10));});
    assert.equal(host.querySelector('[aria-label="选择持仓 CSV"]').disabled,true);
    await click('读取已归档持仓来源');await click('继续核对 same.csv');
    assert.equal(host.querySelector('[aria-label="选择持仓 CSV"]').disabled,false);
  }finally{await act(async()=>root.unmount());host.remove();}
});
