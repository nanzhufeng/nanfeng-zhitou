import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {test} from 'node:test';
import {parseChart,parsePublicSessionReceipt} from './publicMarket.ts';
const receipt=name=>readFileSync(new URL(`./fixtures/extended-market-20261101/NVDA-${name}.json`,import.meta.url),'utf8');
import {selectPublicQuote} from './publicQuoteSelection.ts';
const fetched=Date.parse('2026-11-01T13:00:00Z');
test('real Tencent Friday postmarket survives a DST weekend fetch',()=>{
 const chart=parseChart(receipt('tencent'),'NVDA',fetched,'1d');
 assert.equal(chart.price,'204.64');
 assert.equal(chart.sessions?.post?.price,'205.25');
 assert.equal(chart.sessions.post.time,Date.parse('2026-10-31T00:01:00Z')/1000);
 assert.equal(chart.sessions.post.change,'+0.30%');
});

test('Yahoo includePrePost receipt supplies genuine postmarket bars independently of DST metadata',()=>{
 const {regular,sessions}=parsePublicSessionReceipt(receipt('yahoo'),'NVDA',fetched);
 assert.equal(regular.price,'204.64');
 assert.equal(sessions.post.price,'205.2499');
 assert.equal(sessions.post.referencePrice,'204.64');
 assert.equal(sessions.post.change,'+0.30%');
 assert.equal(sessions.post.time,Date.parse('2026-10-30T23:59:57Z')/1000);
 const chart=parseChart(receipt('yahoo'),'NVDA',fetched,'1d');assert.deepEqual(chart.sessions,sessions);
});
test('lightweight Tencent parsing does not require or trust a historical chart',()=>{
 const raw=JSON.parse(receipt('tencent'));delete raw.data.usNVDA.data;
 const result=parsePublicSessionReceipt(JSON.stringify(raw),'NVDA',fetched);
 assert.equal(result.sessions.post.price,'205.25');
 raw.data.usNVDA.pandata.last='800';assert.equal(parsePublicSessionReceipt(JSON.stringify(raw),'NVDA',fetched).sessions.post,undefined);
 raw.data.usNVDA.pandata=JSON.parse(receipt('tencent')).data.usNVDA.pandata;raw.data.usNVDA.pandata.season='BAD';assert.equal(parsePublicSessionReceipt(JSON.stringify(raw),'NVDA',fetched).sessions.post,undefined);
 assert.throws(()=>parsePublicSessionReceipt(receipt('tencent'),'MSFT',fetched));
});

test('the same postmarket selection carries a full-day comparison and a distinct segment comparison',()=>{
 const {regular,sessions}=parsePublicSessionReceipt(receipt('tencent'),'NVDA',fetched);
 const selected=selectPublicQuote(regular,sessions,fetched);
 assert.equal(selected.price,'205.25');assert.equal(selected.session,'post');assert.equal(selected.regular.price,'204.64');
 assert.equal(selected.previousClose,'213.66');assert.equal(selected.change,'-3.94%');assert.equal(selected.sessionChange,'+0.30%');
 assert.equal(selected.time,'20261030200100');
 const opened={...regular,price:'210',time:'20261102100000'};
 assert.equal(selectPublicQuote(opened,sessions,Date.parse('2026-11-02T15:01:00Z')).price,'210','prior postmarket cannot replace a newer regular trade');
 assert.equal(selectPublicQuote(regular,sessions,Date.parse('2026-11-06T15:01:00Z')).price,'204.64','expired extended quote does not become live through a new fetch');
 const pre={pre:{session:'pre',price:'208',change:'+1.64%',referencePrice:'204.64',time:Date.parse('2026-11-02T14:00:00Z')/1000,source:'fixture',fetchedMs:Date.parse('2026-11-02T14:01:00Z')}};
 const before=selectPublicQuote(regular,pre,Date.parse('2026-11-02T14:01:00Z'));
 assert.equal(before.previousClose,'204.64');assert.equal(before.change,'+1.64%');assert.equal(before.session,'pre');
 assert.equal(selectPublicQuote(regular,sessions,fetched).session,'post','weekend postmarket is never relabeled overnight');
});
