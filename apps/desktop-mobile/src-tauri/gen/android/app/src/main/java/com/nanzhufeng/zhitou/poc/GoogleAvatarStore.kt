package com.nanzhufeng.zhitou.poc

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.util.AtomicFile
import android.util.Base64
import org.json.JSONObject
import java.io.ByteArrayOutputStream
import java.io.File
import java.net.HttpURLConnection
import java.net.URI
import java.security.MessageDigest

/** App-private, account + URL isolated cache. Images never enter business backups. */
internal class GoogleAvatarStore(context: Context) {
    private val root = File(context.noBackupFilesDir, "google-avatars-v1")
    private val cacheFiles = GoogleAvatarCache(root) { bytes ->
        BitmapFactory.decodeByteArray(bytes, 0, bytes.size)?.let { it.recycle(); true } ?: false
    }

    companion object {
        const val MAX_BYTES = 2 * 1024 * 1024
        fun validSource(value: String): Boolean = runCatching {
            val uri = URI(value)
            val host = uri.host?.lowercase().orEmpty()
            value.length <= 4096 && uri.scheme == "https" && uri.userInfo == null &&
                uri.port in listOf(-1, 443) && uri.rawFragment == null &&
                (host == "googleusercontent.com" || host.endsWith(".googleusercontent.com"))
        }.getOrDefault(false)

    }

    fun clear(account: String) = cacheFiles.clear(account)
    fun activate(account: String) = cacheFiles.activate(account)

    @Synchronized
    fun read(account: String, source: String?, cloudBase: String, jwt: String, refresh: Boolean = true): String? {
        val cached = cacheFiles.read(account, source)
        // Missing/changed metadata must not discard a verified owner's private image.
        if (source == null || !validSource(source) || !refresh) return cached?.bytes?.let(::data)
        if (cached?.exact == true && System.currentTimeMillis() - cached.modified < 86400000) return data(cached.bytes)
        val cache = AtomicFile(cacheFiles.file(account, source))
        val refreshed = runCatching {
            val proxy = runCatching { download(cloudBase + "/functions/v1/google-avatar", jwt, source) }.getOrNull()
            val input = proxy ?: download(source)
            thumbnail(input)
        }.getOrNull()
        if (refreshed != null) {
            runCatching {
                check(root.isDirectory || root.mkdirs())
                val stream = cache.startWrite()
                try { stream.write(refreshed); cache.finishWrite(stream) }
                catch (error: Exception) { cache.failWrite(stream); throw error }
                cacheFiles.prune(account, cache.baseFile)
            }
        }
        return (refreshed ?: cached?.bytes)?.let(::data)
    }

    private fun data(bytes: ByteArray) = "data:image/png;base64," + Base64.encodeToString(bytes, Base64.NO_WRAP)

    private fun download(url: String, jwt: String? = null, source: String? = null): ByteArray {
        val connection = URI(url).toURL().openConnection() as HttpURLConnection
        val deadline = System.nanoTime() + 8_000_000_000L
        try {
            connection.instanceFollowRedirects = false
            connection.connectTimeout = 4000
            connection.readTimeout = 4000
            connection.setRequestProperty("Accept", "image/png,image/jpeg,image/webp")
            if (jwt != null && source != null) {
                connection.requestMethod = "POST"
                connection.setRequestProperty("Authorization", "Bearer $jwt")
                connection.setRequestProperty("apikey", BuildConfig.NANFENG_CLOUD_PUBLISHABLE_KEY)
                connection.setRequestProperty("Content-Type", "application/json")
                val body = JSONObject().put("url", source).toString().toByteArray()
                connection.doOutput = true
                connection.setFixedLengthStreamingMode(body.size)
                connection.outputStream.use { it.write(body) }
            }
            require(connection.responseCode in 200..299)
            require(connection.contentType?.substringBefore(';')?.trim()?.lowercase() in
                listOf("image/png", "image/jpeg", "image/webp"))
            require(connection.contentLengthLong <= MAX_BYTES)
            return connection.inputStream.use { input ->
                val output = ByteArrayOutputStream()
                val chunk = ByteArray(8192)
                while (true) {
                    check(System.nanoTime() < deadline)
                    val count = input.read(chunk)
                    if (count < 0) break
                    require(output.size() + count <= MAX_BYTES)
                    output.write(chunk, 0, count)
                }
                output.toByteArray()
            }
        } finally { connection.disconnect() }
    }

    private fun thumbnail(bytes: ByteArray): ByteArray {
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        BitmapFactory.decodeByteArray(bytes, 0, bytes.size, bounds)
        require(bounds.outWidth in 1..4096 && bounds.outHeight in 1..4096)
        val options = BitmapFactory.Options().apply {
            inSampleSize = Integer.highestOneBit((maxOf(bounds.outWidth, bounds.outHeight) / 96).coerceAtLeast(1))
        }
        val bitmap = requireNotNull(BitmapFactory.decodeByteArray(bytes, 0, bytes.size, options))
        val scaled = Bitmap.createScaledBitmap(bitmap, 96, 96, true)
        return try {
            ByteArrayOutputStream().use { output ->
                check(scaled.compress(Bitmap.CompressFormat.PNG, 100, output))
                output.toByteArray().also { require(it.size <= 40960) }
            }
        } finally { if (scaled !== bitmap) scaled.recycle(); bitmap.recycle() }
    }
}

/** File policy is host-testable; raster fetching/normalization remains Android-owned. */
internal class GoogleAvatarCache(private val root: File, private val decodable: (ByteArray) -> Boolean = { true }) {
    data class Cached(val bytes: ByteArray, val exact: Boolean, val modified: Long)
    private fun hash(value: String) = MessageDigest.getInstance("SHA-256")
        .digest(value.toByteArray()).joinToString("") { "%02x".format(it) }
    fun file(account: String, source: String) = File(root, hash(account) + "-" + hash(source) + ".png")
    fun clear(account: String) { val prefix = hash(account) + "-"; root.listFiles()?.filter { it.name.startsWith(prefix) }?.forEach { it.delete() } }
    fun activate(account: String) { val prefix = hash(account) + "-"; root.listFiles()?.filter { !it.name.startsWith(prefix) }?.forEach { it.delete() } }
    fun prune(account: String, keep: File) { val prefix = hash(account) + "-"; root.listFiles()?.filter { it.name.startsWith(prefix) && it != keep }?.forEach { it.delete() } }
    fun read(account: String, source: String?): Cached? {
        val exact = source?.takeIf(GoogleAvatarStore::validSource)?.let { file(account, it) }
        val prefix = hash(account) + "-"
        val known = root.listFiles().orEmpty().filter { it.name.startsWith(prefix) && (it.name.endsWith(".png") || it.name.endsWith(".png.bak")) }
            .map { if (it.name.endsWith(".bak")) File(it.path.removeSuffix(".bak")) else it }
            .sortedByDescending { it.lastModified() }.take(32)
        val candidates = (listOfNotNull(exact) + known).distinct()
        for (candidate in candidates) for (copy in listOf(candidate, File(candidate.path + ".bak"))) {
            val bytes = runCatching { if (copy.length() !in 24L..40960L) null else copy.readBytes().takeIf { validPng(it) && decodable(it) } }.getOrNull() ?: continue
            return Cached(bytes, candidate == exact, copy.lastModified())
        }
        return null
    }
    private fun validPng(bytes: ByteArray): Boolean {
        val signature = byteArrayOf(137.toByte(),80,78,71,13,10,26,10)
        if (bytes.size !in 24..40960 || !bytes.copyOfRange(0,8).contentEquals(signature)) return false
        fun dimension(offset: Int) = (0..3).fold(0L) { n, i -> (n shl 8) or (bytes[offset+i].toLong() and 255) }
        return dimension(16) in 1..96 && dimension(20) in 1..96
    }
}
