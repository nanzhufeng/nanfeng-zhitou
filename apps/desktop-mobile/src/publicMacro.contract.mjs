import assert from 'node:assert/strict';
import {parseCreditSpread,parsePutCall} from './publicMacro.ts';
const now=Date.parse('2026-10-22T12:00:00Z');
const csv='observation_date,BAMLH0A0HYM2\n2026-10-19,3.29\n2026-10-20,3.33\n2026-10-21,.\n';
const credit=parseCreditSpread(csv,now);assert.equal(credit.value,3.33);assert.equal(credit.date,'2026-10-20');assert.equal(credit.change,'+4.0 bp');assert.equal(credit.unit,'%');
assert.throws(()=>parseCreditSpread(csv.replace('BAMLH0A0HYM2','DGS10'),now));assert.throws(()=>parseCreditSpread(csv.replace('2026-10-20','2026-11-20'),now));assert.throws(()=>parseCreditSpread(csv.replace('3.33','NaN'),now));
const data={optionsData:{ratios:[{name:'TOTAL PUT/CALL RATIO',value:'0.87'}],'SUM OF ALL PRODUCTS':[{name:'VOLUME',call:6831027,put:5916502,total:12747529}]},selectedDate:'2026-10-21'};
function html(data){const text='25:'+JSON.stringify(['$','$L33',null,{data}])+'\n',split=70;return [text.slice(0,split),text.slice(split)].map(part=>'<script>self.__next_f.push('+JSON.stringify([1,part])+')</script>').join('')}
const pc=parsePutCall(html(data),now);assert.equal(pc.value,.87);assert.equal(pc.date,'2026-10-21');assert.match(pc.scope,/不是持仓量/);
assert.throws(()=>parsePutCall(html({...data,selectedDate:'2026-11-01'}),now));data.optionsData.ratios[0].value='1.2';assert.throws(()=>parsePutCall(html(data),now));assert.throws(()=>parsePutCall('<script>throw Error("must never execute")</script>',now));
console.log('PASS macro source identity, dates, missing days, basis points, chunked JSON-only parsing and volume-to-ratio verification');
