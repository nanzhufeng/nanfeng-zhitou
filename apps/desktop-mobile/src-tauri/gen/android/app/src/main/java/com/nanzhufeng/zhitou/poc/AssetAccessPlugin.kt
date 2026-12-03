package com.nanzhufeng.zhitou.poc

import android.app.Activity
import android.app.KeyguardManager
import android.content.Context
import android.content.Intent
import android.hardware.biometrics.BiometricManager
import android.hardware.biometrics.BiometricPrompt
import android.os.Build
import android.os.CancellationSignal
import android.os.Handler
import android.os.Looper
import android.provider.Settings
import android.webkit.WebView
import androidx.activity.result.ActivityResult
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

@InvokeArg class AssetEntryArgs { var active: Boolean = false }
@InvokeArg class AssetAutoLockArgs { var minutes: Int = 0 }
@InvokeArg class AssetPresentationArgs { var generation: String = "" }

@TauriPlugin
class AssetAccessPlugin(private val activity: Activity) : Plugin(activity) {
    private val main = Handler(Looper.getMainLooper())
    private var current: Invoke? = null
    private var request: Long? = null
    private var signal: CancellationSignal? = null
    private var credentialSuccess = false
    private var automatic = false
    private var attemptedResume = false
    private var lastReason = "locked"
    private val preferences get() = activity.getSharedPreferences("asset-access-settings", Context.MODE_PRIVATE)
    private val timeout = Runnable { finish(false, "timed_out") }
    private val keyguard get() = activity.getSystemService(Context.KEYGUARD_SERVICE) as KeyguardManager

    private fun report(reason: String = lastReason): JSObject = JSObject().apply {
        put("supported", true)
        put("autoLockMinutes", AssetAccessController.autoLockMinutes(activity))
        put("deviceSecure", keyguard.isDeviceSecure)
        put("unlocked", AssetAccessController.leaseEpoch(activity) >= 0)
        put("remainingMs", AssetAccessController.session.remainingMs())
        put("generation", AssetAccessController.session.generation().toString())
        put("scopeGeneration", AssetAccessController.session.scopeGeneration().toString())
        put("authenticating", request != null)
        put("method", if (Build.VERSION.SDK_INT >= 30) "strong_biometric_or_device_credential" else "device_credential")
        put("reason", reason)
    }
    private fun finish(success: Boolean, reason: String) {
        val ticket = request ?: return
        val invoke = current
        val wasAutomatic = automatic
        automatic = false
        current = null; request = null; credentialSuccess = false
        AssetAccessController.credentialInFlight = false
        AssetAccessController.cancelAuthentication = null
        main.removeCallbacks(timeout)
        signal?.cancel(); signal = null
        val granted = AssetAccessController.completeAuthentication(activity,ticket,success && !keyguard.isDeviceLocked,keyguard.isDeviceSecure)
        lastReason = (if (wasAutomatic) "native_auto_" else "") + if (granted) "authenticated" else reason
        invoke?.resolve(report())
    }

    @Command fun setAutoLock(invoke: Invoke) { main.post {
        val minutes=try {invoke.parseArgs(AssetAutoLockArgs::class.java).minutes} catch (_:Exception) {invoke.reject("invalid_auto_lock");return@post}
        if(!AssetAccessController.setAutoLockMinutes(activity,minutes)) {invoke.reject("auto_lock_not_saved");return@post}
        invoke.resolve(report())
    } }
    @Command fun status(invoke: Invoke) { main.post { invoke.resolve(report()) } }
    @Command fun lock(invoke: Invoke) { main.post {
        try {AssetAccessController.lock(activity);invoke.resolve(report())}
        catch (_:Exception) {invoke.reject("asset_lock_not_saved")}
    } }
    @Command fun forgetWindow(invoke: Invoke) { main.post {
        try {AssetAccessController.forgetWindow(activity);invoke.resolve(report())}
        catch (_:Exception) {invoke.reject("asset_lock_not_saved")}
    } }
    @Command fun acknowledge(invoke: Invoke) { main.post {
        val generation = try { invoke.parseArgs(AssetPresentationArgs::class.java).generation.toLong() }
            catch (_: Exception) { invoke.reject("invalid_generation"); return@post }
        if (!AssetAccessController.acknowledgeLocked(activity, generation)) {
            invoke.reject("presentation_changed"); return@post
        }
        invoke.resolve(report())
    } }
    @Command fun configure(invoke: Invoke) { main.post {
        AssetAccessController.lock(activity)
        try { activity.startActivity(Intent(Settings.ACTION_SECURITY_SETTINGS)); invoke.resolve(report()) }
        catch (_: Exception) { invoke.reject("security_settings_unavailable") }
    } }
    @Command fun setEntryActive(invoke: Invoke) { main.post {
        val active = try { invoke.parseArgs(AssetEntryArgs::class.java).active } catch (_: Exception) { invoke.reject("invalid_entry"); return@post }
        preferences.edit().putBoolean("asset-entry-active", active).apply()
        invoke.resolve(report())
    } }
    private fun resumePrompt() {
        if (Build.VERSION.SDK_INT < 30 || attemptedResume || request != null || !preferences.getBoolean("asset-entry-active", false)
            || !keyguard.isDeviceSecure || keyguard.isDeviceLocked || AssetAccessController.leaseEpoch(activity) >= 0) return
        beginUnlock(null)
    }
    override fun load(webView: WebView) { main.post { resumePrompt() } }
    override fun onPause() { if (request == null) attemptedResume = false }
    @Command fun unlock(invoke: Invoke) { main.post {
        if (request != null) { if (current == null) current = invoke else invoke.reject("authentication_busy"); return@post }
        beginUnlock(invoke)
    } }
    private fun beginUnlock(invoke: Invoke?) {
        if (AssetAccessController.leaseEpoch(activity) >= 0) { invoke?.resolve(report("authenticated")); return }
        if (!keyguard.isDeviceSecure) { invoke?.resolve(report("device_not_secure")); return }
        if (keyguard.isDeviceLocked) {invoke?.resolve(report("device_locked"));return}
        val ticket = AssetAccessController.session.begin()
        if (ticket == null) { invoke?.resolve(report("not_foreground")); return }
        automatic = invoke == null; attemptedResume = true
        current = invoke; request = ticket
        AssetAccessController.cancelAuthentication = { finish(false, "cancelled") }
        if (!AssetAccessController.prepareAuthentication(activity)) {finish(false,"secure_window_unavailable");return}
        main.postDelayed(timeout, 120_000)
        try {
            if (Build.VERSION.SDK_INT >= 30) {
                val authenticators = BiometricManager.Authenticators.BIOMETRIC_STRONG or BiometricManager.Authenticators.DEVICE_CREDENTIAL
                val manager = activity.getSystemService(BiometricManager::class.java)
                if (manager == null || manager.canAuthenticate(authenticators) != BiometricManager.BIOMETRIC_SUCCESS) {
                    finish(false, "unavailable"); return
                }
                signal = CancellationSignal()
                BiometricPrompt.Builder(activity).setTitle("解锁私人资产")
                    .setSubtitle("验证指纹、面容或手机锁屏密码")
                    .setAllowedAuthenticators(authenticators).build()
                    .authenticate(signal!!, activity.mainExecutor, object : BiometricPrompt.AuthenticationCallback() {
                        override fun onAuthenticationSucceeded(result: BiometricPrompt.AuthenticationResult) {
                            if (request == ticket) finish(true, "failed")
                        }
                        override fun onAuthenticationError(code: Int, message: CharSequence) {
                            if (request == ticket) finish(false, "cancelled_or_failed")
                        }
                        // A non-match never grants access; the system can offer another attempt.
                        override fun onAuthenticationFailed() { }
                    })
            } else {
                @Suppress("DEPRECATION")
                val intent = keyguard.createConfirmDeviceCredentialIntent("解锁私人资产", "验证系统锁屏图案、PIN 或密码")
                if (intent == null) { finish(false, "unavailable"); return }
                AssetAccessController.credentialInFlight = true
                if (invoke == null) { finish(false, "unavailable"); return }
                startActivityForResult(invoke, intent, "credentialResult")
            }
        } catch (_: Exception) { finish(false, "unavailable") }
    }
    @ActivityCallback fun credentialResult(invoke: Invoke, result: ActivityResult) {
        if (current !== invoke) return
        if (result.resultCode != Activity.RESULT_OK) { finish(false, "cancelled"); return }
        credentialSuccess = true
        // Result delivery precedes onResume on some Android versions.
        main.post { if (credentialSuccess && activity.hasWindowFocus()) finish(true, "failed") }
    }
    override fun onResume() {
        main.post { if (credentialSuccess) finish(true, "failed") else resumePrompt() }
    }
    override fun onDestroy() { finish(false, "destroyed") }
}
