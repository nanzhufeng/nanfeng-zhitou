import assert from 'node:assert/strict';
import {test} from 'node:test';
import {marketTimezoneOptions} from './marketTimezoneOptions.ts';
test('major market timezone choices are explicit IANA identities without MIC inference',()=>{
 const zones=marketTimezoneOptions.map(item=>item.zone);
 assert.deepEqual(zones,['UTC','America/New_York','America/Chicago','America/Toronto','America/Mexico_City','America/Sao_Paulo','Europe/London','Europe/Paris','Europe/Zurich','Africa/Johannesburg','Asia/Dubai','Asia/Kolkata','Asia/Shanghai','Asia/Hong_Kong','Asia/Singapore','Asia/Tokyo','Asia/Seoul','Australia/Sydney','Pacific/Auckland']);
 assert.equal(new Set(zones).size,zones.length);
 for(const item of marketTimezoneOptions){
  assert.deepEqual(Object.keys(item).sort(),['label','zone']);
  assert(item.label.trim()&&item.zone.trim()===item.zone);
  assert.doesNotThrow(()=>new Intl.DateTimeFormat('en-US',{timeZone:item.zone}).format(0));
 }
});
