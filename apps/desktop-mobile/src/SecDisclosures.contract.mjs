import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {test} from 'node:test';
import {readSecAnnualDisclosure,readSecDecimalAnnualDisclosure,readSecInstantDisclosure} from './secDisclosures.ts';
const submissions=readFileSync(new URL('./fixtures/sec-disclosures-20261102/microsoft-submissions.json',import.meta.url),'utf8');
const concept=readFileSync(new URL('./fixtures/sec-disclosures-20261102/microsoft-operating-cashflow.json',import.meta.url),'utf8');
const expected={tag:'NetCashProvidedByUsedInOperatingActivities',unit:'USD'},now=Date.parse('2026-11-02T07:05:22Z');
const read=(s=submissions,c=concept,t='MSFT')=>readSecAnnualDisclosure(s,c,t,expected,now);
test('real official Microsoft receipts retain the reported annual cash amount and the report period',()=>{
 const r=read();assert.equal(r.cik,'0000789019');assert.equal(r.ticker,'MSFT');assert.equal(r.exchange,'Nasdaq');assert.equal(r.unit,'USD');const p=r.annual.find(p=>p.end==='2026-06-30');assert.ok(p,'latest actual disclosed annual interval');assert.equal(p.start,'2025-07-01');assert.equal(p.value,'182935000000');assert.equal(p.accession,'0001193125-26-323660');
 const comparative=r.annual.find(p=>p.end==='2025-06-30');assert.equal(comparative.value,'136162000000');assert.equal(comparative.fiscalLabel,'期末2025-06-30','a comparative republished in FY2026 is still a 2025 reporting period');
});
test('official EPS takes the separate lossless decimal route and balance sheets retain an actual endpoint',()=>{
 const eps=readFileSync(new URL('./fixtures/sec-disclosures-20261102/microsoft-diluted-eps.json',import.meta.url),'utf8');
 const result=readSecDecimalAnnualDisclosure(submissions,eps,'MSFT',{tag:'EarningsPerShareDiluted',unit:'USD/shares'},now);
 assert.equal(result.annual.find(p=>p.end==='2026-06-30').value,'17.95');assert.throws(()=>readSecAnnualDisclosure(submissions,eps,'MSFT',{tag:'EarningsPerShareDiluted',unit:'USD/shares'},now),/小数|整数/);
 const assets=readFileSync(new URL('./fixtures/sec-disclosures-20261102/microsoft-assets.json',import.meta.url),'utf8');
 const balance=readSecInstantDisclosure(submissions,assets,'MSFT',{tag:'Assets',unit:'USD'},now);const current=balance.points.find(p=>p.end==='2026-06-30');assert.equal(current.value,'758376000000');assert.ok(!('start' in current));
});
test('a decimal tail cannot be rounded away or reinterpreted as a floating-point EPS',()=>{
 const raw='{"cik":789019,"taxonomy":"us-gaap","tag":"EarningsPerShareDiluted","units":{"USD/shares":[{"start":"2025-07-01","end":"2026-06-30","val":17.9500000000000001,"filed":"2026-07-29","form":"10-K","accn":"0001193125-26-323660"}]}}';
 const read=c=>readSecDecimalAnnualDisclosure(submissions,c,'MSFT',{tag:'EarningsPerShareDiluted',unit:'USD/shares'},now);
 assert.equal(read(raw).annual[0].value,'17.9500000000000001');assert.throws(()=>read(raw.replace('17.9500000000000001','1.795e1')),/小数|精度/);assert.throws(()=>read(raw.replace('17.9500000000000001','0.00000000000000000000000000001')),/精度/);
});
test('a decimal that JSON numbers round to an integer cannot become an exact cash disclosure',()=>{
 const altered=concept.replace(/"val"\s*:\s*182935000000/g,'"val":123.0000000000000001');assert.notEqual(altered,concept);assert.throws(()=>read(submissions,altered),/整数|小数|精度/);
});
test('a different ticker, CIK, taxonomy, or unit never becomes the selected company financial source',()=>{
 assert.throws(()=>read(submissions,concept,'AAPL'),/上市代码/);const mismatch=JSON.parse(concept);mismatch.cik=320193;assert.throws(()=>read(submissions,JSON.stringify(mismatch)),/公司/);mismatch.cik=789019;mismatch.taxonomy='ifrs-full';assert.throws(()=>read(submissions,JSON.stringify(mismatch)),/会计分类/);mismatch.taxonomy='us-gaap';mismatch.units={shares:mismatch.units.USD};assert.throws(()=>read(submissions,JSON.stringify(mismatch)),/单位/);
});
