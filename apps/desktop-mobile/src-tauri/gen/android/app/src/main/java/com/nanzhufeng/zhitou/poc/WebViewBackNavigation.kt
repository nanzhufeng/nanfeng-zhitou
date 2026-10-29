package com.nanzhufeng.zhitou.poc

object WebViewBackNavigation {
  // A single UI owner cancels the event. No owner means normal platform Back.
  const val DISPATCH = "window.dispatchEvent(new Event('nanfeng:android-back', { cancelable: true })) === false"
}
