import assert from "node:assert/strict";
import {matchesMeetingReturn,matchingMeetingReviews} from "./meetingWorkflowRead.ts";

const match={fromMs:10,toMs:20,currency:"USD",scopeId:"scope-1"};
const frozen={id:"return-1",report:{draft:{query:{from_ms:10,summary:{at_ms:20,currency:"USD",fund_scope:{id:"scope-1"},valuation_policy:"fund_assets_v3"}}}}};
assert.equal(matchesMeetingReturn(frozen,match),true);
assert.equal(matchesMeetingReturn({...frozen,report:{draft:{query:{...frozen.report.draft.query,summary:{...frozen.report.draft.query.summary,fund_scope:{id:"other"}}}}}},match),false);
const valid={id:"review-1",sources:{returns:frozen}};
const wrongId={id:"review-2",sources:{returns:{...frozen,id:"return-2"}}};
const wrongPeriod={id:"review-3",sources:{returns:{...frozen,report:{draft:{query:{...frozen.report.draft.query,from_ms:11}}}}}};
assert.deepEqual(matchingMeetingReviews([valid,wrongId,wrongPeriod],"return-1",match),[valid]);
console.log("meeting workflow return reuse contract passed");
