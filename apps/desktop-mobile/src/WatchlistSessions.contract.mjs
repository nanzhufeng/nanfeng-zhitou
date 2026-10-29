import assert from 'node:assert/strict';
import {selectWatchlistSession} from './watchlistSessions.ts';
const at=Date.parse;
const quote=(session,time,change='+0.34%')=>({session,time:at(time)/1000,change,price:'100',source:'fixture'});
for(const [now,session,label] of [['2026-10-23T12:00:00Z','pre','盘前'],['2026-10-23T15:00:00Z','pre','盘前'],['2026-10-22T21:00:00Z','post','盘后'],['2026-10-23T01:00:00Z','overnight','夜盘'],['2026-11-03T14:00:00Z','pre','盘前'],['2026-11-03T22:00:00Z','post','盘后']]){
 const result=selectWatchlistSession({[session]:quote(session,now)},at(now));assert.equal(result.label,label);assert.equal(result.change,'+0.34%');
}
assert.deepEqual(selectWatchlistSession({post:quote('post','2026-10-22T23:59:00Z')},at('2026-10-23T01:00:00Z')),{session:'overnight',label:'夜盘',change:'—'});
assert.equal(selectWatchlistSession({pre:quote('pre','2026-10-22T12:00:00Z')},at('2026-10-23T12:00:00Z')).change,'—');
assert.equal(selectWatchlistSession({pre:quote('pre','2026-10-23T13:00:00Z')},at('2026-10-23T12:00:00Z')).change,'—');
assert.equal(selectWatchlistSession({overnight:quote('overnight','2026-10-23T01:00:00Z')},at('2026-10-23T06:00:00Z')).change,'+0.34%');
assert.equal(selectWatchlistSession({post:quote('post','2026-10-24T00:01:00Z')},at('2026-10-25T10:00:00Z')).change,'+0.34%');
console.log('PASS session transitions, DST, overnight midnight, weekend, missing/future/stale quotes; post never relabeled as overnight');
