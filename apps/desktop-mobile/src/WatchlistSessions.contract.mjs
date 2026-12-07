import assert from 'node:assert/strict';
import {currentWatchlistSession,selectWatchlistSession} from './watchlistSessions.ts';
const at=Date.parse;
const q=(session,time,change='+0.34%')=>({session,time:at(time)/1000,change,price:'100',source:'fixture'});
const positive=[['pre','2026-11-02T13:00:00Z'],['post','2026-11-02T22:00:00Z'],['overnight','2026-11-03T01:05:00Z'],['overnight','2026-11-03T07:00:00Z']];
for(const [session,time] of positive)assert.equal(selectWatchlistSession({[session]:q(session,time)},at(time))?.session,session);
assert.equal(selectWatchlistSession({overnight:q('overnight','2026-11-03T01:05:00Z')},at('2026-11-03T07:00:00Z'))?.session,'overnight','same overnight window crosses midnight');
assert.equal(selectWatchlistSession({overnight:q('overnight','2026-11-03T07:00:00Z')},at('2026-11-04T01:05:00Z')),undefined,'earlier overnight window is not current');
assert.equal(selectWatchlistSession({pre:q('pre','2026-11-02T22:00:00Z')},at('2026-11-02T13:00:00Z')),undefined,'declared session and timestamp must agree');
let failed=0;
for(const [name,check] of [
 ['regular trading has no extra premarket marker',()=>assert.equal(selectWatchlistSession({pre:q('pre','2026-11-02T13:00:00Z')},at('2026-11-02T16:00:00Z')),undefined)],
 ['night time never borrows another stock postmarket phase',()=>{const now=at('2026-11-03T01:10:00Z');assert.equal(selectWatchlistSession({post:q('post','2026-11-02T22:00:00Z')},now),undefined);assert.equal(selectWatchlistSession({overnight:q('overnight','2026-11-03T01:05:00Z')},now)?.session,'overnight');}],
 ['premarket never carries prior Friday postmarket',()=>assert.equal(selectWatchlistSession({post:q('post','2026-10-30T21:00:00Z')},at('2026-11-02T13:00:00Z')),undefined)],
 ['closed weekend is not an active postmarket phase',()=>assert.equal(selectWatchlistSession({post:q('post','2026-10-30T21:00:00Z')},at('2026-10-31T12:00:00Z')),undefined)],
 ['scheduled early close moves postmarket to 13:00–17:00 ET',()=>{
  assert.equal(currentWatchlistSession(at('2026-11-27T17:59:59Z')),undefined);
  assert.equal(selectWatchlistSession({post:q('post','2026-11-27T18:00:00Z','0.00%')},at('2026-11-27T18:00:00Z'))?.change,'0.00%');
  assert.equal(currentWatchlistSession(at('2026-11-27T22:00:00Z')),undefined);
  assert.equal(currentWatchlistSession(at('2026-12-25T01:00:00Z')),undefined,'no Thursday night preceding the Christmas closure');
 }],
 ['missing current receipt has no empty marker',()=>assert.equal(selectWatchlistSession(undefined,at('2026-11-03T01:10:00Z')),undefined)],
]){try{check();console.log('PASS '+name);}catch(e){failed++;console.log('FAIL '+name+': '+e.message.split('\n')[0]);}}
if(failed)process.exitCode=1;
