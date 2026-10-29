package com.nanzhufeng.zhitou.poc

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.system.Os
import android.system.OsConstants
import java.io.File
import java.io.FileNotFoundException
import java.io.FileOutputStream
import java.io.RandomAccessFile
import java.security.KeyStore
import java.security.SecureRandom
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/** Native JNI only. Never expose this object with JavascriptInterface or a plugin command. */
object PlatformKeyStore {
    private val magic = "NFKS0001".toByteArray(Charsets.US_ASCII)
    private const val domain = "com.nanzhufeng.zhitou.keys.v1"

    @JvmStatic
    @Synchronized
    fun createRandom(context: Context, id: String): ByteArray = access(context, id, true)

    @JvmStatic
    @Synchronized
    fun load(context: Context, id: String): ByteArray = access(context, id, false)

    // Dedicated variable-length provider namespace. DatabaseKey slots are unchanged.
    @JvmStatic
    @Synchronized
    fun createProvider(context: Context, slot: String, secret: ByteArray): ByteArray {
        try { return providerAccess(context, slot, secret) } finally { secret.fill(0) }
    }

    @JvmStatic
    @Synchronized
    fun loadProvider(context: Context, slot: String): ByteArray = providerAccess(context, slot, null)

    @JvmStatic
    @Synchronized
    fun createBroker(context: Context, slot: String, secret: ByteArray): ByteArray {
        try { return providerAccess(context, slot, secret, true) } finally { secret.fill(0) }
    }

    @JvmStatic
    @Synchronized
    fun loadBroker(context: Context, slot: String): ByteArray = providerAccess(context, slot, null, true)

    @JvmStatic
    @Synchronized
    fun deleteBroker(context: Context, slot: String): Boolean {
        require(slot.matches(Regex("[0-9a-f]{64}"))) { "invalid broker slot" }
        val root = File(context.noBackupFilesDir, "wrapped-broker-keys-v1")
        val alias = "com.nanzhufeng.zhitou.broker-keys.v1.$slot"
        val store = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        if (!root.exists()) {
            if (!store.containsAlias(alias)) return false
            store.deleteEntry(alias)
            return true
        }
        if (!root.isDirectory) throw SecurityException("broker storage unavailable")
        return RandomAccessFile(File(root, ".lock"), "rw").use { lockFile ->
            lockFile.channel.lock().use {
                val envelope = File(root, "$slot.bin")
                val existed = store.containsAlias(alias) || envelope.exists()
                if (store.containsAlias(alias)) store.deleteEntry(alias)
                if (envelope.exists() && !envelope.delete()) throw SecurityException("broker deletion unavailable")
                val directory = Os.open(root.absolutePath, OsConstants.O_RDONLY, 0)
                try { Os.fsync(directory) } finally { Os.close(directory) }
                existed
            }
        }
    }

    private fun providerAccess(context: Context, slot: String, secret: ByteArray?, broker: Boolean = false): ByteArray {
        require(slot.matches(Regex("[0-9a-f]{64}"))) { "invalid provider slot" }
        require(secret == null || secret.size in 1..4096) { "invalid provider length" }
        val providerDomain = if (broker) "com.nanzhufeng.zhitou.broker-keys.v1" else "com.nanzhufeng.zhitou.provider-keys.v1"
        val format = if (broker) "NFBK0001" else "NFPK0001"
        val providerMagic = format.toByteArray(Charsets.US_ASCII)
        val root = File(context.noBackupFilesDir, if (broker) "wrapped-broker-keys-v1" else "wrapped-provider-keys-v1")
        if (!root.isDirectory && !root.mkdirs()) throw SecurityException("provider storage unavailable")
        return RandomAccessFile(File(root, ".lock"), "rw").use { lockFile ->
            lockFile.channel.lock().use {
                val store = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
                val alias = "$providerDomain.$slot"
                val envelope = File(root, "$slot.bin")
                val aad = "$providerDomain\u0000$format\u0000${context.packageName}\u0000$slot".toByteArray(Charsets.UTF_8)
                if (secret != null) {
                    if (store.containsAlias(alias) || envelope.exists()) throw IllegalStateException("provider slot exists")
                    val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
                    generator.init(KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                        .setKeySize(256).setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                        .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE).setRandomizedEncryptionRequired(true).build())
                    val cipher = Cipher.getInstance("AES/GCM/NoPadding")
                    cipher.init(Cipher.ENCRYPT_MODE, generator.generateKey()); cipher.updateAAD(aad)
                    val ciphertext = cipher.doFinal(secret)
                    if (cipher.iv.size != 12 || ciphertext.size != secret.size + 16) throw SecurityException("invalid provider envelope")
                    val temporary = File.createTempFile("provider-", ".tmp", root)
                    try {
                        FileOutputStream(temporary).use { stream ->
                            stream.write(providerMagic); stream.write(cipher.iv); stream.write(ciphertext); stream.fd.sync()
                        }
                        if (envelope.exists()) throw IllegalStateException("provider slot exists")
                        Os.rename(temporary.absolutePath, envelope.absolutePath)
                        val directory = Os.open(root.absolutePath, OsConstants.O_RDONLY, 0)
                        try { Os.fsync(directory) } finally { Os.close(directory) }
                    } finally { temporary.delete() }
                }
                if (!store.containsAlias(alias) && !envelope.exists()) throw FileNotFoundException("provider slot missing")
                if (!store.containsAlias(alias) || envelope.length() !in 37L..4132L) throw SecurityException("provider slot unavailable")
                val bytes = envelope.readBytes()
                if (bytes.size !in 37..4132 || !bytes.copyOfRange(0,8).contentEquals(providerMagic)) throw SecurityException("invalid provider envelope")
                val key = store.getKey(alias, null) as? SecretKey ?: throw SecurityException("provider key unavailable")
                val cipher = Cipher.getInstance("AES/GCM/NoPadding")
                cipher.init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(128, bytes, 8, 12)); cipher.updateAAD(aad)
                val actual = cipher.doFinal(bytes, 20, bytes.size-20)
                if (actual.size !in 1..4096 || secret != null && !actual.contentEquals(secret)) {
                    actual.fill(0); throw SecurityException("provider readback failed")
                }
                actual // Rust validates UTF-8 and zeroes this array before returning a reference.
            }
        }
    }

    private fun access(context: Context, id: String, create: Boolean): ByteArray {
        require(id.matches(Regex("[0-9a-f]{32}"))) { "invalid key identifier" }
        var plaintext: ByteArray? = null
        var returned = false
        try {
            val root = File(context.noBackupFilesDir, "wrapped-keys-v1")
            if (!root.isDirectory && !root.mkdirs()) throw SecurityException("key storage unavailable")
            val result = RandomAccessFile(File(root, ".lock"), "rw").use { lockFile ->
                lockFile.channel.lock().use {
                    val store = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
                    val alias = "$domain.$id"
                    val envelope = File(root, "$id.bin")
                    val hasKey = store.containsAlias(alias)
                    val hasFile = envelope.exists()
                    val aad = "$domain\u0000NFKS0001\u0000${context.packageName}\u0000$id"
                        .toByteArray(Charsets.UTF_8)
                    if (create) {
                        if (hasKey || hasFile) throw IllegalStateException("key slot exists")
                        val generator = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
                        generator.init(KeyGenParameterSpec.Builder(alias,
                            KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                            .setKeySize(256)
                            .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                            .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                            .setRandomizedEncryptionRequired(true)
                            .build())
                        // Do not delete aliases on uncertain publication; an incomplete slot fails closed.
                        val key = generator.generateKey()
                        val raw = ByteArray(32).also { plaintext = it; SecureRandom().nextBytes(it) }
                        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
                        cipher.init(Cipher.ENCRYPT_MODE, key)
                        cipher.updateAAD(aad)
                        val ciphertext = cipher.doFinal(raw)
                        if (cipher.iv.size != 12 || ciphertext.size != 48) throw SecurityException("invalid envelope")
                        val temporary = File.createTempFile("wrapped-", ".tmp", root)
                        try {
                            FileOutputStream(temporary).use { stream ->
                                stream.write(magic)
                                stream.write(cipher.iv)
                                stream.write(ciphertext)
                                stream.fd.sync()
                            }
                            // All writers hold both locks; no existing slot is ever replaced.
                            if (envelope.exists()) throw IllegalStateException("key slot exists")
                            Os.rename(temporary.absolutePath, envelope.absolutePath)
                            val directory = Os.open(root.absolutePath, OsConstants.O_RDONLY, 0)
                            try { Os.fsync(directory) } finally { Os.close(directory) }
                        } finally {
                            temporary.delete()
                        }
                        raw
                    } else {
                        if (!hasKey && !hasFile) throw FileNotFoundException("key slot missing")
                        if (!hasKey || !hasFile || envelope.length() != 68L) throw SecurityException("key slot unavailable")
                        val bytes = envelope.readBytes()
                        if (bytes.size != 68 || !bytes.copyOfRange(0, 8).contentEquals(magic)) {
                            throw SecurityException("invalid envelope")
                        }
                        val key = store.getKey(alias, null) as? SecretKey ?: throw SecurityException("key unavailable")
                        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
                        cipher.init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(128, bytes, 8, 12))
                        cipher.updateAAD(aad)
                        cipher.doFinal(bytes, 20, 48).also {
                            plaintext = it
                            if (it.size != 32) throw SecurityException("invalid key length")
                        }
                    }
                }
            }
            returned = true
            return result // Rust copies to a zeroizing buffer, then clears this array.
        } finally {
            if (!returned) plaintext?.fill(0)
        }
    }
}
