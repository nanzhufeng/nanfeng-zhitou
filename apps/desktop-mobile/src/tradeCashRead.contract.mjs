import assert from "node:assert/strict";
import {test} from "node:test";
import {makeTradeCashFxPairDraft,makeTradeCashPairDraft,makeTradeCashRevokeDraft} from "./tradeCashRead.ts";

test("trade cash pairing drafts require both immutable targets and single-line evidence",()=>{
 assert.deepEqual(makeTradeCashPairDraft("a".repeat(32),"b".repeat(32)," same settlement "),{trade_event:"a".repeat(32),cash_root:"b".repeat(32),evidence:"same settlement"});
 assert.deepEqual(makeTradeCashRevokeDraft("c".repeat(32)," wrong association "),{target:"c".repeat(32),reason:"wrong association"});
 assert.deepEqual(makeTradeCashFxPairDraft("a".repeat(32),"b".repeat(32),"86400"," eur, usd "," confirmed fx "),{trade_event:"a".repeat(32),cash_root:"b".repeat(32),evidence:"confirmed fx",max_age_ms:86400000,currency_path:["EUR","USD"]});
 assert.throws(()=>makeTradeCashPairDraft("","b".repeat(32),"source"),/请选择/);
 assert.throws(()=>makeTradeCashRevokeDraft("c".repeat(32),"line1\nline2"),/单行/);
 assert.throws(()=>makeTradeCashFxPairDraft("a","b","1.5","EUR,USD","source"),/整秒/);
 assert.throws(()=>makeTradeCashFxPairDraft("a","b","1","EUR,EUR","source"),/不重复/);
});
