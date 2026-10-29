package com.nanzhufeng.zhitou.poc

fun main() {
    val old = CloudCredentials("old-access", "old-refresh", 10, "same-owner")
    val next = CloudCredentials("new-access", "new-refresh", 3600, "same-owner")
    var disk = old
    var calls = 0
    val failed = runCatching {
        CloudSessionRenewal.renew(old, 20, { next }, { disk = it }, {
            calls++
            throw java.net.SocketTimeoutException("synthetic failure after rotation")
        })
    }
    check(failed.isFailure && calls == 1)
    check(disk == next) { "Rotated credentials were lost when the following account request timed out" }
    // Simulate process restart: new credentials survive; another refresh is unnecessary.
    check(disk.expires > 20 && disk.refresh == "new-refresh")
    var wrote = false
    var verified = false
    check(runCatching {
        CloudSessionRenewal.renew(old, 20, { next.copy(owner = "another-owner") }, { wrote = true }, { verified = true })
    }.exceptionOrNull()?.message == "IDENTITY_MISMATCH")
    check(!wrote && !verified)
    check(runCatching {
        CloudSessionRenewal.renew(old, 20, { next.copy(refresh = "") }, { wrote = true }, { verified = true })
    }.exceptionOrNull()?.message == "AUTH_PROTOCOL")
    check(!wrote && !verified)
    check(runCatching {
        CloudSessionRenewal.renew(old, 20, { next }, { throw java.io.IOException("synthetic disk failure") }, { verified = true })
    }.isFailure)
    check(!verified) { "Verification must not hide a failure to persist rotated credentials" }
    var successes = 0
    check(CloudSessionRenewal.renew(old, 20, { next }, { disk = it }, { successes++; "verified" }) == "verified")
    check(successes == 1 && disk == next)
    var exchanges = 0
    var checks = 0
    val clockBehind = old.copy(expires = 1000)
    check(CloudSessionRenewal.verifyOrRenew(clockBehind, 20, { exchanges++; next }, { disk = it }, {
        checks++
        if (checks == 1) throw CloudHttpFailure("SESSION_INVALID", CloudOutcome.AUTH, 401)
        "recovered"
    }) == "recovered")
    check(exchanges == 1 && checks == 2 && disk == next)
    exchanges = 0; checks = 0
    check(runCatching {
        CloudSessionRenewal.verifyOrRenew(clockBehind, 20, { exchanges++; next }, { disk = it }, {
            checks++; throw CloudHttpFailure("SESSION_INVALID", CloudOutcome.AUTH, 401)
        })
    }.exceptionOrNull()?.message == "SESSION_INVALID")
    check(exchanges == 1 && checks == 2) { "Revoked sessions must fail; never loop refresh" }
    exchanges = 0
    check(runCatching {
        CloudSessionRenewal.verifyOrRenew(clockBehind, 20, { exchanges++; next }, { disk = it }, {
            throw CloudHttpFailure("SESSION_INVALID", CloudOutcome.AUTH, 403)
        })
    }.isFailure && exchanges == 0)
    println("PASS cloud renewal: rotated-token durability, restart, owner binding, malformed reply, disk failure, single verification")
    println("PASS server expiry: one refresh for 401, second 401 fails, 403 is not retried")
}
