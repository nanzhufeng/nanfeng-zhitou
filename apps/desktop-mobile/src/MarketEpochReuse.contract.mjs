import assert from 'node:assert/strict';
import {marketEpoch} from './publicMarket.ts';

// Independent UTC expectations preserve market identity and both New York offsets.
const cases=[
 ['2026-10-30','15:00:00',false,'2026-10-30T07:00:00Z'],
 ['2026-01-30','16:00:00',true,'2026-01-30T21:00:00Z'],
 ['2026-07-30','16:00:00',true,'2026-07-30T20:00:00Z'],
 ['2026-10-30','16:00:00',true,'2026-10-30T20:00:00Z'],
 ['2026-11-02','16:00:00',true,'2026-11-02T21:00:00Z'],
];
const original=Intl.DateTimeFormat.prototype.formatToParts;let conversions=0;
Intl.DateTimeFormat.prototype.formatToParts=function(...args){conversions++;return original.apply(this,args)};
try{
 for(const [date,time,us,utc] of cases)assert.equal(marketEpoch(date,time,us),Date.parse(utc)/1000);
 const baseline=conversions;
 for(let i=0;i<100;i++)for(const [date,time,us,utc] of cases)assert.equal(marketEpoch(date,time,us),Date.parse(utc)/1000);
 assert.ok(conversions-baseline<10,`identical market wall times must avoid repeated timezone work across fresh public receipts; repeated ${conversions-baseline} Intl conversions`);
 assert.equal(marketEpoch('20261030','1500',false),Date.parse('2026-10-30T07:00:00Z')/1000);
 assert.equal(marketEpoch('20261030','150000',true),Date.parse('2026-10-30T19:00:00Z')/1000);
 for(const [d,t] of [['20260230','150000'],['20261030','240000'],['20261030','156000'],['20261330','150000'],['bad','150000']])assert.ok(Number.isNaN(marketEpoch(d,t,true)));
 // A long-lived process must still return the right instant after many distinct inputs.
 for(let i=0;i<5000;i++){const hh=String(Math.floor(i/60)%24).padStart(2,'0'),mm=String(i%60).padStart(2,'0'),day=String(1+Math.floor(i/1440)).padStart(2,'0');assert.equal(marketEpoch('202601'+day,hh+mm+'00',false),Date.parse(`2026-01-${day}T${hh}:${mm}:00+08:00`)/1000);}
 for(const [date,time,us,utc] of cases)assert.equal(marketEpoch(date,time,us),Date.parse(utc)/1000);
 console.log('PASS repeated public market wall-time conversion, market separation, winter/summer offset, invalid inputs and long-lived churn');
}finally{Intl.DateTimeFormat.prototype.formatToParts=original}
