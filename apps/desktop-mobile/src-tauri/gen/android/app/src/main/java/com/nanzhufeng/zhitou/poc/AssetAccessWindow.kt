package com.nanzhufeng.zhitou.poc

import java.nio.ByteBuffer
import javax.crypto.Cipher
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/** Authenticated native receipt, never a WebView-supplied grant or a plaintext preference. */
internal data class AssetAccessWindow(val verifiedAt: Long, val bootCount: Int, val minutes: Int) {
    fun valid(now: Long, boot: Int): Boolean = bootCount>=0 && bootCount==boot &&
        minutes in setOf(30,60,120,240,480,720,1440) && verifiedAt>=0 && now>=verifiedAt && now-verifiedAt<minutes*60_000L
    fun encode(): ByteArray = ByteBuffer.allocate(24).putInt(0x4e465731).putInt(1)
        .putLong(verifiedAt).putInt(bootCount).putInt(minutes).array()
    companion object {
        fun decode(bytes: ByteArray): AssetAccessWindow {
            require(bytes.size==24)
            val input=ByteBuffer.wrap(bytes);require(input.int==0x4e465731 && input.int==1)
            return AssetAccessWindow(input.long,input.int,input.int)
        }
    }
}

/** Standard AES-GCM envelope; the production key is non-exportable Android Keystore material. */
internal object AssetAccessWindowCipher {
    private val aad="com.nanzhufeng.zhitou.asset-access-window.v1".toByteArray(Charsets.UTF_8)
    fun seal(window: AssetAccessWindow, key: SecretKey): ByteArray {
        val cipher=Cipher.getInstance("AES/GCM/NoPadding");cipher.init(Cipher.ENCRYPT_MODE,key);cipher.updateAAD(aad)
        val payload=window.encode()
        return try { require(cipher.iv.size==12);cipher.iv+cipher.doFinal(payload) } finally {payload.fill(0)}
    }
    fun open(bytes: ByteArray, key: SecretKey): AssetAccessWindow {
        require(bytes.size==52)
        val cipher=Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.DECRYPT_MODE,key,GCMParameterSpec(128,bytes.copyOfRange(0,12)));cipher.updateAAD(aad)
        val plain=cipher.doFinal(bytes,12,bytes.size-12)
        return try {AssetAccessWindow.decode(plain)} finally {plain.fill(0)}
    }
}
