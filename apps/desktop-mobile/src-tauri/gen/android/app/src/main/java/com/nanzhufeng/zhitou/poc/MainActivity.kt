package com.nanzhufeng.zhitou.poc

import android.os.Bundle
import android.content.Intent
import android.content.res.Configuration
import android.graphics.Color
import android.os.Build
import android.view.View
import android.view.ViewGroup
import android.webkit.WebView
import androidx.annotation.Keep
import androidx.activity.enableEdgeToEdge
import androidx.activity.SystemBarStyle
import androidx.activity.OnBackPressedCallback
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import androidx.lifecycle.Lifecycle
import kotlin.math.roundToInt

class MainActivity : TauriActivity() {
  @Keep fun packagedVersionName(): String = BuildConfig.VERSION_NAME
  @Keep fun packagedVersionCode(): Int = BuildConfig.VERSION_CODE

  private var contentWebView: WebView? = null
  private var systemSurfaceColor = Color.rgb(247,247,247)
  @Volatile private var headerTopInsetCss = -1.0
  private var backRequestEpoch = 0L
  private var pendingBackRequest: Long? = null
  override fun onCreate(savedInstanceState: Bundle?) {
    AssetAccessController.allowScreenshots(this)
    enableEdgeToEdge(statusBarStyle = SystemBarStyle.light(Color.TRANSPARENT, Color.TRANSPARENT))
    super.onCreate(savedInstanceState)
    applySystemSurface()
    onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
      private fun platformBack() {
        if (isFinishing || isDestroyed) return
        isEnabled = false
        try { onBackPressedDispatcher.onBackPressed() } finally { isEnabled = true }
      }
      override fun handleOnBackPressed() {
        if (pendingBackRequest != null) return
        val webView = contentWebView
        if (webView == null) { platformBack(); return }
        if (ViewCompat.getRootWindowInsets(webView)?.isVisible(WindowInsetsCompat.Type.ime()) == true) {
          WindowInsetsControllerCompat(window, webView).hide(WindowInsetsCompat.Type.ime())
          return
        }
        val request = ++backRequestEpoch
        pendingBackRequest = request
        webView.evaluateJavascript(WebViewBackNavigation.DISPATCH) { consumed ->
          if (pendingBackRequest != request || backRequestEpoch != request) return@evaluateJavascript
          pendingBackRequest = null
          if (contentWebView === webView && lifecycle.currentState.isAtLeast(Lifecycle.State.RESUMED) && consumed != "true") platformBack()
        }
      }
    })
  }
  override fun onResume() {
    AssetAccessController.resume(this)
    super.onResume()
    applySystemSurface()
    contentWebView?.let { ViewCompat.requestApplyInsets(it) }
    contentWebView?.post { contentWebView?.evaluateJavascript("window.dispatchEvent(new Event('nanfeng:app-resume'))", null) }
  }
  override fun onWebViewCreate(webView: WebView) {
    super.onWebViewCreate(webView)
    backRequestEpoch++; pendingBackRequest = null
    contentWebView = webView
    headerTopInsetCss = -1.0
    webView.setBackgroundColor(systemSurfaceColor)
    webView.addJavascriptInterface(SystemSurfaceBridge({ color ->
      runOnUiThread { if (contentWebView === webView) { systemSurfaceColor = color; applySystemSurface() } }
    }, { headerTopInsetCss }), "NanfengSystemSurface")
    webView.addJavascriptInterface(SkinHapticsBridge {
      runOnUiThread { if (contentWebView === webView && webView.hasWindowFocus()) webView.performHapticFeedback(android.view.HapticFeedbackConstants.CLOCK_TICK) }
    }, "NanfengSkinHaptics")
    // Charts own their zoom range. WebView must not scale the whole application;
    // system accessibility text size remains independently applied below.
    webView.settings.setSupportZoom(false)
    webView.settings.builtInZoomControls = false
    webView.settings.displayZoomControls = false
    applySystemFontScale(resources.configuration)
    installViewportInsets(webView)
  }
  override fun onConfigurationChanged(newConfig: Configuration) {
    super.onConfigurationChanged(newConfig)
    headerTopInsetCss = -1.0
    contentWebView?.evaluateJavascript("document.documentElement.dataset.nativeInsetsReady='false'", null)
    applySystemSurface()
    // Keep the same task and renderer, while applying the actual accessibility size.
    applySystemFontScale(newConfig)
    contentWebView?.let { ViewCompat.requestApplyInsets(it) }
  }
  private fun applySystemFontScale(configuration: Configuration) {
    val webView = contentWebView ?: return
    val textZoom = (configuration.fontScale * 100).roundToInt().coerceAtLeast(1)
    if (webView.settings.textZoom != textZoom) webView.settings.textZoom = textZoom
  }
  private fun applySystemSurface() {
    // One stable draw-through canvas for every route. CSS owns the top safe
    // viewport; Android consumes only left/right/bottom overlap.
    window.decorView.setBackgroundColor(systemSurfaceColor)
    findViewById<View>(android.R.id.content)?.setBackgroundColor(systemSurfaceColor)
    (contentWebView?.parent as? View)?.setBackgroundColor(systemSurfaceColor)
    WindowInsetsControllerCompat(window, window.decorView).isAppearanceLightStatusBars = androidx.core.graphics.ColorUtils.calculateLuminance(systemSurfaceColor) > 0.5
  }
  override fun onWindowFocusChanged(hasFocus: Boolean) {
    super.onWindowFocusChanged(hasFocus)
    if (hasFocus) applySystemSurface()
  }
  private fun installViewportInsets(webView: WebView) {
    webView.post {
      if (contentWebView !== webView) return@post
      val original = webView.layoutParams as? ViewGroup.MarginLayoutParams ?: return@post
      val originalEdges = ViewportEdges(original.leftMargin, original.topMargin, original.rightMargin, original.bottomMargin)
      ViewCompat.setOnApplyWindowInsetsListener(webView) { view, insets ->
        val params = view.layoutParams as? ViewGroup.MarginLayoutParams
        val parent = view.parent as? View
        parent?.setBackgroundColor(systemSurfaceColor)
        if (params != null && parent != null && parent.width > 0 && parent.height > 0) {
          val system = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout())
          val ime = if (insets.isVisible(WindowInsetsCompat.Type.ime())) insets.getInsets(WindowInsetsCompat.Type.ime()).bottom else 0
          val location = IntArray(2)
          parent.getLocationOnScreen(location)
          val windowFrame = if (Build.VERSION.SDK_INT >= 30) {
            windowManager.currentWindowMetrics.bounds.let { ViewportFrame(it.left, it.top, it.right, it.bottom) }
          } else {
            val decorLocation = IntArray(2)
            window.decorView.getLocationOnScreen(decorLocation)
            ViewportFrame(decorLocation[0], decorLocation[1],
              decorLocation[0] + window.decorView.width, decorLocation[1] + window.decorView.height)
          }
          // Consume only the overlap still present in this parent. A platform
          // resize may already have removed it; do not shrink the viewport twice.
          // CSS reserves the measured top once around the entire scroll viewport;
          // page/header styles never opt in/out of native edge ownership.
          val overlap = WebViewViewportInsets.calculate(windowFrame,
            ViewportFrame(location[0] + parent.paddingLeft, location[1] + parent.paddingTop,
              location[0] + parent.width - parent.paddingRight, location[1] + parent.height - parent.paddingBottom),
            ViewportEdges(system.left, system.top, system.right, system.bottom), ime)
          val safeTop = WebViewViewportInsets.topCss(overlap, resources.displayMetrics.density.toDouble())
          if (headerTopInsetCss != safeTop) {
            headerTopInsetCss = safeTop
            webView.evaluateJavascript("document.documentElement.style.setProperty('--native-header-top','${safeTop}px');window.dispatchEvent(new Event('nanfeng-viewport-insets'))", null)
          }
          val edges = WebViewViewportInsets.contentMargins(originalEdges, overlap)
          if (params.leftMargin != edges.left || params.topMargin != edges.top ||
              params.rightMargin != edges.right || params.bottomMargin != edges.bottom) {
            params.setMargins(edges.left, edges.top, edges.right, edges.bottom)
            view.layoutParams = params
          }
        }
        insets
      }
      webView.addOnLayoutChangeListener { view, left, top, right, bottom, oldLeft, oldTop, oldRight, oldBottom ->
        if (contentWebView === webView && (right-left != oldRight-oldLeft || bottom-top != oldBottom-oldTop)) ViewCompat.requestApplyInsets(view)
      }
      ViewCompat.requestApplyInsets(webView)
    }
  }
  override fun onNewIntent(intent: Intent) {
    super.onNewIntent(intent)
    LocalNotificationController.clicked(this, intent)
  }
  override fun onPause() {
    backRequestEpoch++; pendingBackRequest = null
    AssetAccessController.pause(this)
    super.onPause()
  }
  override fun onDestroy() {
    backRequestEpoch++; pendingBackRequest = null
    contentWebView?.let { ViewCompat.setOnApplyWindowInsetsListener(it, null) }
    contentWebView = null
    AssetAccessController.destroy(this)
    super.onDestroy()
  }
}
