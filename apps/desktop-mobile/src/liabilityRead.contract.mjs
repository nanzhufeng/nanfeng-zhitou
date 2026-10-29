import assert from "node:assert/strict";
import {test} from "node:test";
import {makeLiabilityCashPairDraft,makeLiabilityCashRevokeDraft,makeLiabilityHistory,makeLiabilityHistoryDraft,makeLiabilityHistoryWithdrawDraft,makeLiabilityRecordDraft} from "./liabilityRead.ts";

test("explicit zero-liability history keeps exact time and evidence bytes",()=>{
 const now=new Date("2026-09-12T12:00:00+08:00").getTime();
 const history=makeLiabilityHistory("a".repeat(32),"2026-09-01T09:30","  本人核对开户资料  ",true,now);
 assert.equal(history.flat_at.effective_ms,String(new Date("2026-09-01T09:30").getTime()));
 assert.equal(history.recorded_ms,String(now));
 assert.equal(new TextDecoder().decode(new Uint8Array(history.evidence.raw)),"本人核对开户资料");
 assert.equal(history.evidence.source,"human-liability-history-v1");
});

test("missing confirmation, future time, and blank evidence fail closed",()=>{
 const now=2_000_000_000_000;
 assert.throws(()=>makeLiabilityHistory("a".repeat(32),"2026-01-01T00:00","依据",false,now),/先确认/);
 assert.throws(()=>makeLiabilityHistory("a".repeat(32),"2099-01-01T00:00","依据",true,now),/当前时点或更早/);
 assert.throws(()=>makeLiabilityHistory("a".repeat(32),"2026-01-01T00:00","   ",true,now),/填写/);
});

test("liability record draft keeps Decimal text and explicit business ordering",()=>{
 const now=new Date("2026-09-12T12:00:00+08:00").getTime();
 const draft=makeLiabilityRecordDraft("principal_repayment"," 250.00 ","2026-09-12T09:30","7"," signed statement ",now);
 assert.deepEqual(draft,{kind:"principal_repayment",amount:"250.00",effective_ms:new Date("2026-09-12T09:30").getTime(),order:7,evidence:"signed statement"});
});

test("future record time, invalid order, and multiline evidence fail before IPC",()=>{
 const now=new Date("2026-09-12T12:00:00+08:00").getTime();
 assert.throws(()=>makeLiabilityRecordDraft("borrow","1","2099-01-01T00:00","1","source",now),/当前时点或更早/);
 assert.throws(()=>makeLiabilityRecordDraft("borrow","1","2026-09-12T09:30","0","source",now),/业务顺序/);
 assert.throws(()=>makeLiabilityRecordDraft("borrow","1","2026-09-12T09:30","1","line1\nline2",now),/单行/);
});

test("persistent zero history drafts distinguish declaration revision and withdrawal",()=>{
 const now=new Date("2026-09-12T12:00:00+08:00").getTime();
 const first=makeLiabilityHistoryDraft("2026-09-01T09:30","1"," signed statement ",true,null,"",now);
 assert.deepEqual(first,{effective_ms:new Date("2026-09-01T09:30").getTime(),order:1,evidence:"signed statement",target:null,reason:null});
 const revision=makeLiabilityHistoryDraft("2026-09-02T09:30","2","replacement statement",true,"a".repeat(32)," closes later date ",now);
 assert.equal(revision.target,"a".repeat(32));
 assert.equal(revision.reason,"closes later date");
 assert.deepEqual(makeLiabilityHistoryWithdrawDraft("b".repeat(32)," wrong account "),{target:"b".repeat(32),reason:"wrong account"});
 assert.throws(()=>makeLiabilityHistoryDraft("2026-09-02T09:30","2","source",true,"a".repeat(32),"",now),/修订/);
 assert.throws(()=>makeLiabilityHistoryWithdrawDraft("","reason"),/没有可撤回/);
});

test("cash pairing drafts require two explicit targets and single-line evidence",()=>{
 assert.deepEqual(makeLiabilityCashPairDraft("a".repeat(32),"b".repeat(32)," same statement "),{liability_event:"a".repeat(32),cash_root:"b".repeat(32),evidence:"same statement"});
 assert.deepEqual(makeLiabilityCashRevokeDraft("c".repeat(32)," wrong association "),{target:"c".repeat(32),reason:"wrong association"});
 assert.throws(()=>makeLiabilityCashPairDraft("","b".repeat(32),"source"),/请选择/);
 assert.throws(()=>makeLiabilityCashRevokeDraft("c".repeat(32),"line1\nline2"),/单行/);
});
