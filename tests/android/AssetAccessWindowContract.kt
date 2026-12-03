package com.nanzhufeng.zhitou.poc

// Native domain seam only: no device, owner, system credential or authorization injection.
fun main() {
    var now=1_000L
    val session=AssetAccessSession { now }
    session.setAutoLockMinutes(1440);session.resume()
    check(session.complete(session.begin()!!,true,true))
    val original=session.lease(true,false)
    session.pause();now+=5_000
    check(session.lease(true,true)<0) { "locked device cannot read private data" }
    session.resume()
    check(session.lease(true,false)==original) { "24h from successful verification must survive screen lock and return" }
    now=1_000L+24*60*60_000L
    check(session.lease(true,false)<0) { "the fixed verification window expires even in foreground" }
    for(minutes in listOf(30,60,120,240,480,720,1440)) {
        var time=1_000L
        val access=AssetAccessSession { time };access.setAutoLockMinutes(minutes);access.resume()
        check(access.complete(access.begin()!!,true,true));val lease=access.lease(true,false)
        time+=minutes*60_000L-1;access.pause();access.detach();access.pause();access.resume()
        check(access.lease(true,false)==lease) { "lifecycle callbacks do not move the original $minutes minute deadline" }
        time++;check(access.lease(true,false)<0)
        check(access.complete(access.begin()!!,true,true));access.lock();access.resume()
        check(access.lease(true,false)<0) { "manual lock still revokes immediately" }
    }
    val key=javax.crypto.KeyGenerator.getInstance("AES").apply {init(256)}.generateKey()
    val record=AssetAccessWindow(1_000L,42,1440)
    val sealed=AssetAccessWindowCipher.seal(record,key)
    check(!sealed.contentEquals(record.encode()))
    val reopened=AssetAccessWindowCipher.open(sealed,key)
    check(reopened==record && reopened.valid(6_000L,42))
    now=6_000L
    val restarted=AssetAccessSession {now};restarted.setAutoLockMinutes(reopened.minutes);restarted.resume()
    check(restarted.lease(true,false)<0) { "process startup alone grants nothing" }
    check(restarted.restoreSealed(reopened.verifiedAt))
    check(restarted.lease(true,false)>=0) { "a valid authenticated native receipt restores the original fixed window after process death" }
    check(restarted.remainingMs()==86_395_000L)
    now=86_401_000L;check(restarted.lease(true,false)<0)
    check(!reopened.valid(now,42) && !reopened.valid(6_000,43) && !reopened.valid(999,42))
    check(!AssetAccessWindow(Long.MAX_VALUE,42,1440).valid(Long.MIN_VALUE,42))
    for(index in listOf(0,12,sealed.lastIndex)) {
        val tampered=sealed.copyOf();tampered[index]=(tampered[index].toInt() xor 1).toByte()
        check(runCatching {AssetAccessWindowCipher.open(tampered,key)}.isFailure) { "tampered IV/ciphertext/tag grants nothing" }
    }
    val other=javax.crypto.KeyGenerator.getInstance("AES").apply {init(256)}.generateKey()
    check(runCatching {AssetAccessWindowCipher.open(sealed,other)}.isFailure) { "a different installation/key cannot replay the receipt" }
    check(runCatching {AssetAccessWindowCipher.open(ByteArray(52),key)}.isFailure)
    check(runCatching {AssetAccessWindow.decode(ByteArray(24))}.isFailure)
    println("PASS fixed authentication window: lock-screen return, foreground expiry, seven durations, lifecycle deadline, explicit lock")
    println("PASS native sealed receipt: process reconstruction, original deadline, tamper/wrong key/boot/clock/expiry rejected; host JCE only, not Android system authentication")
}
