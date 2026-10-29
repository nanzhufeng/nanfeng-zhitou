import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {matchesMeetingReturn,matchingMeetingReviews} from './meetingWorkflowRead.ts';
const actual=JSON.parse(readFileSync('../../.runtime/g10-general-entitlement-native-actual-01.json','utf8'));
for(const c of actual.cases){
 const f=c.frozen,q=f.report.draft.query;
 assert.equal(q.summary.valuation_policy,'fund_entitlements_v4');
 const match={fromMs:q.from_ms,toMs:q.summary.at_ms,currency:q.summary.currency,scopeId:q.summary.fund_scope.id};
 assert.equal(matchesMeetingReturn(f,match),true,'actual full independently frozen entitlement report must be reachable by meeting reuse');
 assert.equal(matchesMeetingReturn(f,{...match,scopeId:'other-exact-scope'}),false);
 assert.equal(matchesMeetingReturn(f,{...match,toMs:match.toMs+1}),false);
 const review={id:'synthetic-wrapper',sources:{returns:f}};
 assert.deepEqual(matchingMeetingReviews([review],f.id,match),[review]);
}
console.log('actual independent entitlement frozen return meeting reuse contract passed');
