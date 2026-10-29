import assert from 'node:assert/strict';
import {test} from 'node:test';
import {exactPercent,returnRatePresentation} from './returnRatePresentation.ts';
test('frozen rates display exact percentages without binary rounding',()=>{
 for(const [input,expected] of [['0.0864025','8.64025%'],['-0.000000001234567890123456789','-0.0000001234567890123456789%'],['12','1200%'],['-0.00','0%'],['0.001','0.1%']])assert.equal(exactPercent(input),expected);
 for(const value of ['NaN','1e3','+1','', '0.1%', '1'.repeat(257)])assert.equal(exactPercent(value),null);
});
test('intervals and ambiguous or absent results retain their meaning',()=>{
 assert.equal(returnRatePresentation({status:'certified',interval:{lower:'0.01',upper:'0.02'}}),'1% 至 2%');
 assert.equal(returnRatePresentation({status:'unique',root:{lower:'-0.03',upper:'-0.03'}}),'-3%');
 assert.equal(returnRatePresentation({status:'unique',rate:'0.08'}),'近似 8%');
 assert.equal(returnRatePresentation({status:'multiple_roots',rate:'0.9'}),'存在多个结果');
 assert.equal(returnRatePresentation({status:'unknown'}),'资料不足');
 assert.equal(returnRatePresentation({status:'certified',interval:{lower:'NaN',upper:'0'}}),'数值待核对');
});
