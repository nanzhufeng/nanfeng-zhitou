package com.nanzhufeng.zhitou.poc

fun main() {
  var passed = 0
  fun expect(name: String, actual: ViewportEdges, expected: ViewportEdges) {
    check(actual == expected) { "$name: expected $expected, got $actual" }
    passed++
  }
  val outer = ViewportFrame(0, 0, 1080, 2092)
  val bars = ViewportEdges(0, 110, 0, 24)
  expect("outer avatar and gesture bar are outside the viewport",
    WebViewViewportInsets.calculate(outer, outer, bars, 0), ViewportEdges(0, 110, 0, 24))
  expect("platform consumed system edges are not added twice",
    WebViewViewportInsets.calculate(outer, ViewportFrame(0, 110, 1080, 2068), bars, 0), ViewportEdges(0, 0, 0, 0))
  expect("IME and gesture bar share the same bottom occlusion",
    WebViewViewportInsets.calculate(outer, outer, bars, 800), ViewportEdges(0, 110, 0, 800))
  expect("platform IME resize is not consumed twice",
    WebViewViewportInsets.calculate(outer, ViewportFrame(0, 110, 1080, 1292), bars, 800), ViewportEdges(0, 0, 0, 0))
  val inner = ViewportFrame(0, 0, 2208, 1840)
  expect("unfold applies current screen edges without an outer-screen constant",
    WebViewViewportInsets.calculate(inner, inner, ViewportEdges(0, 74, 0, 24), 0), ViewportEdges(0, 74, 0, 24))
  expect("rotated display cutout and partial parent inset",
    WebViewViewportInsets.calculate(ViewportFrame(0, 0, 2092, 1080), ViewportFrame(50, 74, 2092, 1056), ViewportEdges(110, 74, 0, 24), 0),
    ViewportEdges(60, 0, 0, 0))
  check(WebViewViewportInsets.contentMargins(ViewportEdges(1,2,3,4), ViewportEdges(5,110,6,800)) == ViewportEdges(6,2,9,804))
  check(WebViewViewportInsets.topCss(ViewportEdges(0,110,0,24),2.75) == 40.0)
  check(WebViewViewportInsets.topCss(ViewportEdges(0,0,0,0),2.75) == 0.0)
  passed += 3
  println("WebView viewport contracts: $passed passed, 0 skipped")
}
