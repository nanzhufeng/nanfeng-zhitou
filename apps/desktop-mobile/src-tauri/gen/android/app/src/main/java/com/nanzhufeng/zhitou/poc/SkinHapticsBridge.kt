package com.nanzhufeng.zhitou.poc

import android.os.SystemClock
import android.webkit.JavascriptInterface

/** Semantic snap only; View.performHapticFeedback respects the system setting. */
class SkinHapticsBridge(private val feedback: () -> Unit) {
  private var lastTick = 0L
  @Synchronized @JavascriptInterface
  fun tick() {
    val now = SystemClock.elapsedRealtime()
    if (now - lastTick < 50) return
    lastTick = now
    feedback()
  }
}
