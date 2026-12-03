package com.nanzhufeng.zhitou.poc

// Public native lease seam, fake monotonic clock; no Android device or owner injection.
fun main() {
 var now=1000L
 val s=AssetAccessSession { now }
 s.setAutoLockMinutes(1440);s.resume();check(s.complete(s.begin()!!,true,true));val first=s.lease(true,false)
 s.pause();now+=5_000;s.detach();check(s.lease(true,false)<0);s.resume()
 check(s.lease(true,false)==first) { "24-hour device authorization must survive Activity recreation after a short background visit" }
 s.pause();now+=23*60*60_000L;s.pause();s.detach();now+=2*60*60_000L;s.resume()
 check(s.lease(true,false)<0) { "repeated lifecycle callbacks must not restart the background deadline" }
 check(s.complete(s.begin()!!,true,true));s.pause();s.detach();check(s.lease(true,true)<0);s.resume();check(s.lease(true,false)>=0) { "screen lock hides data but preserves the fixed valid window" };s.lock();check(s.lease(true,false)<0) { "explicit lock must revoke reusable authorization" }
 val request=s.begin()!!;s.pause();s.detach();s.resume();check(!s.complete(request,true,true)) { "destroyed authentication callbacks may not grant a new Activity" }
 check(s.complete(s.begin()!!,true,true));s.pause();s.detach();now-=1;s.resume();check(s.lease(true,false)<0) { "clock reversal must fail closed" }
 for(minutes in listOf(30,60,120,240,480,720,1440)) {
  var clock=1000L;val lease=AssetAccessSession {clock};lease.setAutoLockMinutes(minutes);lease.resume();check(lease.complete(lease.begin()!!,true,true));val original=lease.lease(true,false)
  lease.pause();clock+=5;lease.detach();clock+=minutes*60_000L-6;lease.resume();check(lease.lease(true,false)==original) { "fixed deadline after detach: $minutes" }
  lease.pause();lease.pause();lease.detach();clock+=1;lease.resume();check(lease.lease(true,false)<0) { "duplicate callbacks do not renew $minutes minutes" }
  check(AssetAccessSession {clock}.lease(true,false)<0) { "a new process requires a validated native sealed receipt, never implicit authorization" }
 }
 println("PASS native1440 lifecycle recreation, original deadline, lock revocation, stale callback, clock rollback")
}
