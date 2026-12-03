package com.nanzhufeng.zhitou.poc

/** Host JVM contracts only; these never touch or deploy to an Android device. */
fun main() {
    var passed = 0
    fun scenario(block: (AssetAccessSession) -> Unit) { block(AssetAccessSession()); passed++ }
    scenario { s -> check(s.lease(true, false) < 0); check(s.begin() == null) }
    scenario { s -> s.resume(); val r = s.begin()!!; check(s.begin() == null); check(s.complete(r, true, true)); check(s.lease(true, false) >= 0) }
    scenario { s -> s.resume(); val r = s.begin()!!; check(!s.complete(r, false, true)); check(s.lease(true, false) < 0) }
    scenario { s -> s.resume(); val r = s.begin()!!; check(!s.complete(r, true, false)); check(s.lease(false, false) < 0) }
    scenario { s -> s.resume(); val r = s.begin()!!; s.lock(); check(!s.complete(r, true, true)); check(s.lease(true, false) < 0) }
    scenario { s -> s.resume(); val r = s.begin()!!; s.pause(); check(!s.complete(r, true, true)); s.resume(); check(s.lease(true, false) < 0) }
    scenario { s -> s.resume(); check(s.complete(s.begin()!!, true, true)); val old = s.lease(true, false); s.pause(); check(s.lease(true, false) < 0); s.resume(); check(s.lease(true, false) == old) }
    scenario { s -> s.resume(); val old = s.begin()!!; s.lock(); val fresh = s.begin()!!; check(!s.complete(old, true, true)); check(s.awaiting()); check(s.complete(fresh, true, true)) }
    scenario { s -> s.resume(); check(s.complete(s.begin()!!, true, true)); val prior=s.lease(true,false);check(s.lease(true, true) < 0); check(s.lease(true, false) == prior) }
    scenario { s -> s.resume(); check(s.complete(s.begin()!!, true, true)); check(s.lease(false, false) < 0); check(s.lease(true, false) < 0) }
    // A legacy credential Activity pauses this Activity. Its successful result may
    // complete only once the app is foreground again, and never after an explicit lock.
    scenario { s -> s.resume(); val r = s.begin()!!; s.pause(); s.resume(); check(s.complete(r, true, true)) }
    scenario { s -> s.resume(); val source = s.scopeGeneration(); s.pause(); s.resume(); check(s.complete(s.begin()!!, true, true)); check(s.scopeGeneration() == source) }
    scenario { s -> s.resume(); val source = s.scopeGeneration(); s.pause(); s.lock(); s.resume(); check(s.complete(s.begin()!!, true, true)); check(s.scopeGeneration() != source) }
    run {
        var now=1000L
        val s=AssetAccessSession { now };s.resume();check(s.complete(s.begin()!!,true,true));val original=s.lease(true,false)
        s.pause();now+=1799999;check(s.lease(true,false)<0);s.resume();check(s.lease(true,false)==original);passed++
        now++;s.pause();s.resume();check(s.lease(true,false)<0);passed++ // Deadline is measured from verification.
        check(s.complete(s.begin()!!,true,true));val fresh=s.lease(true,false);now+=1799999;check(s.lease(true,false)==fresh);passed++
        now++;check(s.lease(true,false)<0);passed++ // Foreground content also expires.
        check(s.complete(s.begin()!!,true,true));s.pause();s.lock();s.resume();check(s.lease(true,false)<0);passed++
        check(s.complete(s.begin()!!,true,true));s.pause();now-=1;s.resume();check(s.lease(true,false)<0);passed++
    }
    for(minutes in listOf(30,60,120,240,480,720,1440)) {
        var now=1000L;val s=AssetAccessSession {now};s.setAutoLockMinutes(minutes);s.resume();check(s.complete(s.begin()!!,true,true));val before=s.lease(true,false)
        s.pause();now+=minutes*60_000L-1;s.resume();check(s.lease(true,false)==before)
        s.pause();now++;s.resume();check(s.lease(true,false)<0);passed++
    }
    scenario {s->for(invalid in listOf(-1,0,10,29,31,121,1441,Int.MAX_VALUE))check(runCatching{s.setAutoLockMinutes(invalid)}.isFailure)}
    scenario {s->s.setAutoLockMinutes(1440);s.resume();check(s.complete(s.begin()!!,true,true));s.pause();s.lock();s.resume();check(s.lease(true,false)<0)}
    println("AssetAccessSession: $passed host JVM contracts passed")
    financialFileCandidateContracts()
}
