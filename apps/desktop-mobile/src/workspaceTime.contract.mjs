import assert from 'node:assert/strict';
import {test} from 'node:test';
import {readFileSync} from 'node:fs';
import {stripTypeScriptTypes} from 'node:module';
const {formatWorkspaceTime}=await import('data:text/javascript;base64,'+Buffer.from(stripTypeScriptTypes(readFileSync(new URL('./workspaceTime.ts',import.meta.url),'utf8'))).toString('base64'));
test('workspace dates preserve exact UTC milliseconds, compact consistently and reject missing or corrupt times',()=>{
 assert.equal(formatWorkspaceTime(0),'1970-01-01 00:00:00.000 UTC');
 assert.equal(formatWorkspaceTime('1792195200095'),'2026-10-17 00:00:00.095 UTC');
 assert.equal(formatWorkspaceTime(1792195200095,true),'2026-10-17 00:00 UTC');
 for(const value of [null,undefined,'','bad',NaN,Infinity,8640000000000001])assert.equal(formatWorkspaceTime(value),'时间待核对');
});
