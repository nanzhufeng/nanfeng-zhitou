package com.nanzhufeng.zhitou.poc
fun main() {
 val reference="nanfeng-google-v1:"+"a".repeat(32)
 check(GoogleSessionPolicy.select(true,reference)==reference)
 check(GoogleSessionPolicy.select(true,"")==null)
 check(GoogleSessionPolicy.select(true,null)==null)
 check(GoogleSessionPolicy.select(false,reference)==null)
 check(GoogleSessionPolicy.select(true,"https://untrusted.invalid/token")==null)
 println("PASS remembered Google selection: 5 cases; logout tombstone and missing pointer never select an old account")
}
