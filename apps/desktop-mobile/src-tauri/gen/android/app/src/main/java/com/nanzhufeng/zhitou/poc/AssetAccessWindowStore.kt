package com.nanzhufeng.zhitou.poc

import android.content.Context
import android.os.Build
import android.provider.Settings
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.AtomicFile
import java.io.File
import java.security.KeyStore
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey

/** Excluded from Android backup. Only ciphertext survives an ordinary process restart. */
internal class AssetAccessWindowStore(context: Context) {
    private val app=context.applicationContext
    private val file=AtomicFile(File(app.noBackupFilesDir,"asset-access-window-v1"))
    private val alias="nanfeng.zhitou.asset-access-window.v1"
    fun bootCount(): Int = Settings.Global.getInt(app.contentResolver,Settings.Global.BOOT_COUNT,-1)
    private fun keys()=KeyStore.getInstance("AndroidKeyStore").apply {load(null)}
    private fun existingKey(): SecretKey?=keys().getKey(alias,null) as? SecretKey

    @Synchronized fun prepareAuthentication() {
        require(bootCount()>=0)
        if(existingKey()!=null) return
        val builder=KeyGenParameterSpec.Builder(alias,KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
            .setBlockModes(KeyProperties.BLOCK_MODE_GCM).setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
            .setUserAuthenticationRequired(true)
        if(Build.VERSION.SDK_INT>=30) builder.setUserAuthenticationParameters(86_400,
            KeyProperties.AUTH_BIOMETRIC_STRONG or KeyProperties.AUTH_DEVICE_CREDENTIAL)
        else { @Suppress("DEPRECATION") builder.setUserAuthenticationValidityDurationSeconds(86_400) }
        // Android 12–14 have documented unlock/re-authorization bugs for this flag.
        // Those versions still require the native Keyguard + foreground lease on every read.
        if(Build.VERSION.SDK_INT>=35) builder.setUnlockedDeviceRequired(true)
        KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES,"AndroidKeyStore").apply {init(builder.build());generateKey()}
    }
    @Synchronized fun snapshot(): ByteArray? = try {
        file.openRead().use {input->require(input.channel.size() in 1..128);input.readBytes()}
    } catch (_: java.io.FileNotFoundException) {null}
    @Synchronized fun replace(bytes: ByteArray?) {
        if(bytes==null) {file.delete();check(!file.baseFile.exists());return}
        val stream=file.startWrite()
        try {stream.write(bytes);file.finishWrite(stream)} catch(error:Exception) {file.failWrite(stream);throw error}
    }
    @Synchronized fun save(window: AssetAccessWindow) {
        require(window.bootCount==bootCount())
        val key=existingKey() ?: throw IllegalStateException("AUTHENTICATION_KEY_UNAVAILABLE")
        replace(AssetAccessWindowCipher.seal(window,key))
    }
    @Synchronized fun restore(now: Long, minutes: Int): AssetAccessWindow? {
        val bytes=snapshot() ?: return null
        val key=existingKey() ?: return null
        val window=AssetAccessWindowCipher.open(bytes,key)
        if(window.minutes!=minutes || !window.valid(now,bootCount())) {replace(null);return null}
        return window
    }
    @Synchronized fun revoke() {
        // Either deletion prevents ciphertext replay, even if the other operation fails.
        var failure: Exception?=null
        try {replace(null)} catch(error:Exception) {failure=error}
        try {keys().deleteEntry(alias)} catch(error:Exception) {if(failure!=null) throw error}
        if(failure!=null && file.baseFile.exists() && existingKey()!=null) throw failure
    }
}
