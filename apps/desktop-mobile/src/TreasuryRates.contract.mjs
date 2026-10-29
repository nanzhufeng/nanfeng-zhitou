import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {parseTreasuryRates,parseFredTreasuryRates} from './treasuryRates.ts';
const body=readFileSync(new URL('./fixtures/public-treasury/2026.csv',import.meta.url),'utf8');
const rates=parseTreasuryRates(body,'2026-10-22');
assert.equal(rates.ust2y.value,4.81);assert.equal(rates.ust10y.value,5.13);
assert.equal(rates.ust2y.date,'2026-10-21');assert.equal(rates.ust2y.changeBp,2);assert.equal(rates.ust10y.changeBp,1);
const custom='Date,"10 Yr","2 Yr"\n01/05/2026,4.2,3.1\n01/02/2026,4.1,N/A\n01/01/2026,4.0,3.0\n01/06/2026,99,99';
const a=parseTreasuryRates(custom,'2026-01-05');assert.equal(a.ust2y.changeBp,10);assert.equal(a.ust10y.changeBp,10);
assert.equal(a.ust2y.previousDate,'2026-01-01');
assert.deepEqual(parseTreasuryRates('Date,"2 Yr","10 Yr"\n02/30/2026,3,4\n12/31/2027,3,4','2026-10-22'),{});
assert.throws(()=>parseTreasuryRates('<html>Forbidden</html>','2026-10-22'));
assert.throws(()=>parseTreasuryRates('Date,"2 Yr","2 Yr","10 Yr"\n01/01/2026,3,3,4','2026-10-22'));
assert.equal(parseTreasuryRates('Date,"2 Yr","10 Yr"\n01/01/2026,,4','2026-10-22').ust2y,undefined);
assert.equal(parseTreasuryRates('Date,"2 Yr","10 Yr"\n01/01/2026,3,4','2026-10-22').ust2y.changeBp,null);
console.log('PASS official Treasury snapshot, column names, date order, missing observations, future and invalid dates, units, basis-point changes');

const fred=parseFredTreasuryRates(readFileSync(new URL('./fixtures/public-treasury/fred-DGS2-DGS10.csv',import.meta.url),'utf8'),'2026-10-22');assert.equal(fred.ust2y.value,4.79);assert.equal(fred.ust2y.date,'2026-10-20');assert.equal(fred.ust10y.value,5.12);assert.equal(fred.ust10y.changeBp,-3);assert.throws(()=>parseFredTreasuryRates('Date,DGS10,DGS2\n2026-10-20,5,4'));
console.log('PASS independent H.15 source, date, units, missing holiday rows and source header validation');
