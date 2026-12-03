package com.nanzhufeng.zhitou.poc

import android.app.Activity
import android.app.KeyguardManager
import android.content.Context
import android.content.BroadcastReceiver
import android.content.Intent
import android.content.IntentFilter
import android.os.Build
import android.os.SystemClock
import android.view.WindowManager

/** One process-wide gate for all Android sensitive aliases and native key access. */
object AssetAccessController {
    // Background intervals include device suspend, independent of wall-clock edits.
    internal val session = AssetAccessSession { SystemClock.elapsedRealtime() }
    internal var cancelAuthentication: (() -> Unit)? = null
    internal var credentialInFlight = false
    private var windowStore: AssetAccessWindowStore? = null
    private var restoreBlocked = false
    @Synchronized private fun store(context: Context): AssetAccessWindowStore =
        windowStore ?: AssetAccessWindowStore(context).also {windowStore=it}
    private var lockObserverRegistered = false
    private val screenLock = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) {
            if (intent.action == Intent.ACTION_SCREEN_OFF) suspendContext(context)
        }
    }
    @Synchronized private fun observeDeviceLock(context: Context): Boolean {
        if (lockObserverRegistered) return true
        return try {
            val app=context.applicationContext
            if (Build.VERSION.SDK_INT >= 33) app.registerReceiver(screenLock,IntentFilter(Intent.ACTION_SCREEN_OFF),Context.RECEIVER_NOT_EXPORTED)
            else app.registerReceiver(screenLock,IntentFilter(Intent.ACTION_SCREEN_OFF))
            lockObserverRegistered=true
            true
        } catch (_: Exception) { false }
    }

    @JvmStatic @Synchronized fun leaseEpoch(context: Context): Long {
        val keyguard = context.getSystemService(Context.KEYGUARD_SERVICE) as? KeyguardManager
            ?: return -1L
        return session.lease(keyguard.isDeviceSecure, keyguard.isDeviceLocked)
    }

    internal fun allowScreenshots(activity: Activity) {
        activity.window.clearFlags(WindowManager.LayoutParams.FLAG_SECURE)
    }
    internal fun autoLockMinutes(context: Context): Int {
        val value=runCatching {context.getSharedPreferences("asset-access-settings",Context.MODE_PRIVATE).getInt("auto-lock-minutes",30)}.getOrDefault(30)
        return if(value in setOf(30,60,120,240,480,720,1440)) value else 30
    }
    @Synchronized internal fun setAutoLockMinutes(context: Context, minutes: Int): Boolean {
        if(minutes !in setOf(30,60,120,240,480,720,1440) || leaseEpoch(context)<0) return false
        val issued=session.verifiedAt() ?: return false
        val storage=store(context)
        val previous=try {storage.snapshot()} catch (_: Exception) {return false}
        try {storage.save(AssetAccessWindow(issued,storage.bootCount(),minutes))} catch (_: Exception) {return false}
        if(!context.getSharedPreferences("asset-access-settings",Context.MODE_PRIVATE).edit().putInt("auto-lock-minutes",minutes).commit()) {
            try {storage.replace(previous)} catch (_: Exception) {forgetWindow(context);session.lock()}
            return false
        }
        session.setAutoLockMinutes(minutes);return true
    }
    @Synchronized internal fun prepareAuthentication(context: Context): Boolean = try {
        // Reached only after begin() accepted a foreground authentication ticket.
        // A fresh attempt replaces invalidated aliases and corrupt/expired receipts.
        val storage=store(context);storage.revoke();storage.prepareAuthentication();true
    } catch (_: Exception) {false}
    @Synchronized internal fun completeAuthentication(context: Context, ticket: Long, success: Boolean, deviceSecure: Boolean): Boolean {
        if(!session.complete(ticket,success,deviceSecure)) return false
        return try {
            val storage=store(context)
            storage.save(AssetAccessWindow(session.verifiedAt()!!,storage.bootCount(),autoLockMinutes(context)))
            restoreBlocked=false;true
        } catch (_: Exception) {session.lock();runCatching {forgetWindow(context)};false}
    }
    @Synchronized internal fun resume(activity: Activity) {
        if (!observeDeviceLock(activity)) { lock(activity);return }
        session.setAutoLockMinutes(autoLockMinutes(activity))
        session.resume()
        val keyguard=activity.getSystemService(Context.KEYGUARD_SERVICE) as? KeyguardManager
        if(!restoreBlocked && !session.awaiting() && keyguard?.isDeviceSecure==true && !keyguard.isDeviceLocked) {
            val saved=runCatching {store(activity).restore(SystemClock.elapsedRealtime(),autoLockMinutes(activity))}.getOrNull()
            if(saved!=null) session.restoreSealed(saved.verifiedAt)
            else if(session.reusable()) session.lock()
        }
        if (leaseEpoch(activity) < 0) NativeIdentitySession.lock()
    }
    internal fun pause(activity: Activity) {
        session.pause()
        runCatching { LocalNotificationController.stop(activity) }
        // No native lease is usable in background. The fixed authentication
        // window survives both an ordinary visit away and device screen lock.
        if (!session.reusable()) NativeIdentitySession.lock()
        // The legacy system credential Activity necessarily pauses our Activity.
        if (!credentialInFlight) cancelAuthentication?.invoke()
    }
    internal fun lock(activity: Activity) { lockContext(activity) }
    @Synchronized internal fun forgetWindow(context: Context) {
        restoreBlocked=true
        store(context).revoke()
    }
    @Synchronized private fun lockContext(context: Context) {
        session.lock()
        runCatching { LocalNotificationController.stop(context) }
        NativeIdentitySession.lock()
        cancelAuthentication?.invoke()
        forgetWindow(context)
    }
    @Synchronized private fun suspendContext(context: Context) {
        session.pause()
        runCatching {LocalNotificationController.stop(context)}
        NativeIdentitySession.lock()
        cancelAuthentication?.invoke()
    }
    // Compatibility acknowledgement for the page-local asset gate; never grants data access.
    // Public pages must remain usable after pause, screen lock or cancelled authentication.
    internal fun acknowledgeLocked(activity: Activity, generation: Long): Boolean {
        return session.generation() == generation && leaseEpoch(activity) < 0
    }
    internal fun destroy(activity: Activity) {
        session.detach()
        runCatching { LocalNotificationController.stop(activity) }
        if (!session.reusable()) NativeIdentitySession.lock()
        cancelAuthentication?.invoke()
    }
}
