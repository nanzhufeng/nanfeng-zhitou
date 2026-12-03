package com.nanzhufeng.zhitou.poc

import android.graphics.Color
import android.webkit.JavascriptInterface

/** Cosmetic-only bridge: accepts an opaque RGB color and exposes no app data. */
class SystemSurfaceBridge(private val apply: (Int) -> Unit, private val inset: () -> Double) {
  @JavascriptInterface fun topInsetCss(): Double = inset()
  @JavascriptInterface
  fun setColor(value: String) {
    if (value.matches(Regex("^#[0-9a-fA-F]{6}$"))) apply(Color.parseColor(value))
  }
}
