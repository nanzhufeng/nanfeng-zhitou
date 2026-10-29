import {test} from 'node:test';
import assert from 'node:assert/strict';
import {parseEvidenceUtc,archivedSelectionOffset} from './researchEvidenceUtc.ts';
test('UTC precision is retained and invalid dates never roll over',()=>{
 assert.equal(parseEvidenceUtc('2026-09-12T08:09'),Date.UTC(2026,8,12,8,9));
 assert.equal(parseEvidenceUtc('2026-09-12T08:09:10.123'),Date.UTC(2026,8,12,8,9,10,123));
 assert.equal(parseEvidenceUtc('2026-09-12T08:09:10.1'),Date.UTC(2026,8,12,8,9,10,100));
 for(const bad of ['2026-02-30T08:09','2026-09-12T24:00','2026-09-12T08:09Z','1969-12-31T23:59','','2026-09-12T08:09:10.1234'])assert.throws(()=>parseEvidenceUtc(bad));
});
test('textarea CRLF offsets retain archived bytes and emoji positions',()=>{
 const text='甲\r\n乙😀\r丙\n丁';
 assert.equal(archivedSelectionOffset(text,2),3);
 assert.equal(text.slice(archivedSelectionOffset(text,2),archivedSelectionOffset(text,5)),'乙😀');
 assert.equal(archivedSelectionOffset(text,text.replace(/\r\n?/g,'\n').length),text.length);
 for(const bad of [-1,0.5,100])assert.throws(()=>archivedSelectionOffset(text,bad));
});
