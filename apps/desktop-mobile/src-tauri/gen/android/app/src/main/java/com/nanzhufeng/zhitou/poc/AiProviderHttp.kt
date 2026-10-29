package com.nanzhufeng.zhitou.poc

import android.app.Activity
import android.util.Base64
import app.tauri.annotation.InvokeArg
import app.tauri.plugin.JSObject
import okhttp3.Authenticator
import okhttp3.CookieJar
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.HttpUrl.Companion.toHttpUrlOrNull
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.RequestBody.Companion.toRequestBody
import java.io.ByteArrayOutputStream
import java.util.concurrent.TimeUnit

@InvokeArg class AiProviderHttpArgs {
    var endpoint = ""
    var requestId = ""
    var body: String? = null
    var slot = ""
    var generation = ""
}

/** A single, bounded native request. It has no renderer command, retries or body logging. */
object AiProviderHttp {
    private const val MAX = 1024 * 1024
    private val client = OkHttpClient.Builder()
        .followRedirects(false).followSslRedirects(false).retryOnConnectionFailure(false)
        .authenticator(Authenticator.NONE).proxyAuthenticator(Authenticator.NONE)
        .cookieJar(CookieJar.NO_COOKIES).cache(null)
        .callTimeout(30, TimeUnit.SECONDS).connectTimeout(10, TimeUnit.SECONDS)
        .readTimeout(30, TimeUnit.SECONDS).writeTimeout(10, TimeUnit.SECONDS).build()
    private fun current(host: Activity, args: AiProviderHttpArgs) =
        args.generation.isNotEmpty() && AssetAccessController.leaseEpoch(host).toString() == args.generation

    fun post(host: Activity, args: AiProviderHttpArgs): JSObject {
        val url = args.endpoint.toHttpUrlOrNull()
        val body = args.body
        if (url == null || !url.isHttps || url.username.isNotEmpty() || url.password.isNotEmpty() ||
            url.query != null || url.fragment != null || !url.encodedPath.endsWith("/chat/completions") ||
            !args.slot.matches(Regex("[0-9a-f]{64}")) || !args.requestId.matches(Regex("[0-9a-f]{32}")) ||
            body == null || body.toByteArray(Charsets.UTF_8).size > 1024 * 1024 || !current(host, args)) {
            throw IllegalArgumentException("AI_HTTP_NOT_SENT")
        }
        val key = try { PlatformKeyStore.loadProvider(host, args.slot) } catch (_: Exception) { throw IllegalArgumentException("AI_HTTP_NOT_SENT") }
        val buffer = ByteArray(8192)
        val call = try {
            client.newCall(Request.Builder().url(url).header("Authorization", "Bearer " + String(key, Charsets.UTF_8))
                .header("X-Client-Request-Id", args.requestId).header("Accept-Encoding", "identity")
                .post(body.toRequestBody("application/json".toMediaType())).build())
        } finally { key.fill(0) }
        try {
            if (!current(host, args)) throw IllegalArgumentException("AI_HTTP_NOT_SENT")
            call.execute().use { response ->
                if (!current(host, args)) throw IllegalArgumentException("AI_HTTP_RESULT_UNKNOWN")
                val type = response.header("Content-Type") ?: ""
                fun reply(raw: ByteArray) = JSObject().apply { put("status", response.code); put("contentType", type); put("bodyBase64", Base64.encodeToString(raw, Base64.NO_WRAP)) }
                if (response.code !in 200..299) return reply(byteArrayOf())
                if (response.body?.contentLength()?.let { it > MAX } == true) throw IllegalArgumentException("AI_HTTP_TOO_LARGE")
                val output = ByteArrayOutputStream()
                response.body?.byteStream()?.use { stream ->
                    while (true) {
                        if (!current(host, args)) throw IllegalArgumentException("AI_HTTP_RESULT_UNKNOWN")
                        val count = stream.read(buffer)
                        if (count < 0) break
                        if (output.size() + count > MAX) throw IllegalArgumentException("AI_HTTP_TOO_LARGE")
                        output.write(buffer, 0, count)
                    }
                } ?: throw IllegalArgumentException("AI_HTTP_RESULT_UNKNOWN")
                val raw = output.toByteArray()
                try { return reply(raw) } finally { raw.fill(0); output.reset() }
            }
        } finally { call.cancel(); buffer.fill(0); args.body = null }
    }
}
