import assert from 'node:assert/strict';
import {parseChart} from './publicMarket.ts';
const csv='DATE,OPEN,HIGH,LOW,CLOSE\r\n10/19/2026,18,19,17,18\r\n10/20/2026,18,19,17,17.31\r\n';
const q=parseChart(csv,'^VIX',Date.parse('2026-10-21T08:00:00Z'),'1mo');assert.equal(q.price,'17.31');assert.equal(q.change,'-3.83%');assert.equal(q.series.length,2);assert.equal(q.source,'Cboe · 官方日收盘指数');assert.equal(q.currency,'指数点');
assert.throws(()=>parseChart(csv,'MSFT',Date.parse('2026-10-21T08:00:00Z'),'1mo'));assert.throws(()=>parseChart(csv,'^VXN',Date.parse('2026-10-21T08:00:00Z'),'1d'));assert.throws(()=>parseChart(csv.replace('17.31','NaN'),'^VIX',Date.parse('2026-10-21T08:00:00Z'),'1mo'));
console.log('PASS Cboe official daily close, range, identity, invalid numeric and unavailable intraday rejection');
