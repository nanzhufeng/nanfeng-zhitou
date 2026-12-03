package com.nanzhufeng.zhitou.poc

data class ViewportFrame(val left: Int, val top: Int, val right: Int, val bottom: Int) {
  val width: Int get() = (right - left).coerceAtLeast(0)
  val height: Int get() = (bottom - top).coerceAtLeast(0)
}
data class ViewportEdges(val left: Int, val top: Int, val right: Int, val bottom: Int)

/** Pixel overlaps still present in the parent; already-consumed insets stay zero. */
object WebViewViewportInsets {
  fun topCss(overlap: ViewportEdges, density: Double): Double =
    if (density.isFinite() && density > 0.0) overlap.top / density else 0.0
  fun contentMargins(original: ViewportEdges, overlap: ViewportEdges) = ViewportEdges(
    original.left + overlap.left, original.top, original.right + overlap.right, original.bottom + overlap.bottom)

  fun calculate(window: ViewportFrame, parent: ViewportFrame, system: ViewportEdges, imeBottom: Int): ViewportEdges {
    // The keyboard and navigation bar occlude the same window edge, so take
    // their union. Parent bounds exclude any space already consumed by Android.
    val bottomOcclusion = maxOf(system.bottom, imeBottom)
    return ViewportEdges(
      (window.left + system.left - parent.left).coerceIn(0, parent.width),
      (window.top + system.top - parent.top).coerceIn(0, parent.height),
      (parent.right - (window.right - system.right)).coerceIn(0, parent.width),
      (parent.bottom - (window.bottom - bottomOcclusion)).coerceIn(0, parent.height),
    )
  }
}
