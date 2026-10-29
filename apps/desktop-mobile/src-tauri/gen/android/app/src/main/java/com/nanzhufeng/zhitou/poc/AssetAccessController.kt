package com.nanzhufeng.zhitou.poc

import android.app.Activity
import android.app.KeyguardManager
import android.content.Context
import android.view.WindowManager

/** One process-wide gate for all Android sensitive aliases and native key access. */
object AssetAccessController {
    internal val session = AssetAccessSession()
    internal var cancelAuthentication: (() -> Unit)? = null
    internal var credentialInFlight = false

    @JvmStatic fun leaseEpoch(context: Context): Long {
        val keyguard = context.getSystemService(Context.KEYGUARD_SERVICE) as? KeyguardManager
            ?: return -1L
        return session.lease(keyguard.isDeviceSecure, keyguard.isDeviceLocked)
    }

    internal fun allowScreenshots(activity: Activity) {
        activity.window.clearFlags(WindowManager.LayoutParams.FLAG_SECURE)
    }
    internal fun autoLockMinutes(context: Context): Int {
        val value=context.getSharedPreferences("asset-access-settings",Context.MODE_PRIVATE).getInt("auto-lock-minutes",30)
        return if(value in setOf(30,60,120,240,480,720,1440)) value else 30
    }
    internal fun setAutoLockMinutes(context: Context, minutes: Int): Boolean {
        if(minutes !in setOf(30,60,120,240,480,720,1440) || leaseEpoch(context)<0) return false
        if(!context.getSharedPreferences("asset-access-settings",Context.MODE_PRIVATE).edit().putInt("auto-lock-minutes",minutes).commit()) return false
        session.setAutoLockMinutes(minutes);return true
    }
    internal fun resume(activity: Activity) {
        session.setAutoLockMinutes(autoLockMinutes(activity))
        session.resume()
        if (leaseEpoch(activity) < 0) NativeIdentitySession.lock()
    }
    internal fun pause(activity: Activity) {
        session.pause()
        runCatching { LocalNotificationController.stop(activity) }
        // No native lease is usable in background. Reuse the same foreground
        // authorization only on return within the configured duration; screen lock still revokes it.
        if (!session.reusable()) NativeIdentitySession.lock()
        // The legacy system credential Activity necessarily pauses our Activity.
        if (!credentialInFlight) cancelAuthentication?.invoke()
    }
    internal fun lock(activity: Activity) {
        session.lock()
        runCatching { LocalNotificationController.stop(activity) }
        NativeIdentitySession.lock()
        cancelAuthentication?.invoke()
    }
    // Compatibility acknowledgement for the page-local asset gate; never grants data access.
    // Public pages must remain usable after pause, screen lock or cancelled authentication.
    internal fun acknowledgeLocked(activity: Activity, generation: Long): Boolean {
        return session.generation() == generation && leaseEpoch(activity) < 0
    }
    internal fun destroy(activity: Activity) {
        lock(activity)
    }
}
