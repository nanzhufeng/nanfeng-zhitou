import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {statementArchives,validateStatement,sumStatementAmounts} from './brokerStatement.ts';
const {raw,display}=JSON.parse(readFileSync('../../.runtime/ibkr-read/display-fixture.json','utf8'));
assert.equal(validateStatement(display,raw).positions[0].position_value,'246.913578');
assert.equal(validateStatement(display,raw).nav.ending.amount,'1099.876543219');
assert.equal(sumStatementAmounts(['0.123456789','2.000000001','-1']),'1.123456790');
const view={source:'a'.repeat(64),jobs:[],raw:[raw],has_more:false};
assert.equal(statementArchives(view)[0].id,raw.id);
for(const mutate of [v=>v.source.account='OTHER',v=>v.source.positions[0].report_date='20260929',v=>v.source.positions[0].position_value=null,v=>v.source.nav_snapshots[0].ending.currency='EUR',v=>v.cash_balances=[{currency:'USD',ending:'NaN'}],v=>v.source.trades=null]){
 const wrong=structuredClone(display);mutate(wrong);assert.throws(()=>validateStatement(wrong,raw));
}
assert.throws(()=>statementArchives({...view,raw:[raw,raw]}));
console.log('PASS native report DTO, precision, owner/date/currency/duplicate/missing-field rejection');
