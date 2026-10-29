package com.nanzhufeng.zhitou.poc

import android.app.Activity
import android.util.Base64
import app.tauri.annotation.InvokeArg
import app.tauri.plugin.JSObject
import okhttp3.Call
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.HttpUrl.Companion.toHttpUrl
import java.io.ByteArrayOutputStream
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.TimeUnit

@InvokeArg class BrokerMonthHttpArgs {
    var kind = ""
    var query = ""
    var from = ""
    var to = ""
    var reference = ""
    var token: String? = null
    var remainingMs = 0L
    var generation = ""
    var runId = ""
}
@InvokeArg class BrokerMonthCancelArgs { var runId = "" }

/** Only native Rust calls this secret-bearing channel. No configurable URL,
 * redirects, authenticator, SDK retries, cache or response-URL following. */
object BrokerMonthHttp {
    private const val BASE = "https://ndcdyn.interactivebrokers.com/AccountManagement/FlexWebService/"
    private const val MAX = 2 * 1024 * 1024
    private val calls = ConcurrentHashMap<String, Call>()
    private val cancelled = ConcurrentHashMap.newKeySet<String>()
    private val client = OkHttpClient.Builder()
        .followRedirects(false).followSslRedirects(false).retryOnConnectionFailure(false)
        .connectTimeout(10, TimeUnit.SECONDS).readTimeout(5, TimeUnit.SECONDS)
        .writeTimeout(5, TimeUnit.SECONDS).cache(null).build()

    fun cancel(runId: String) { if (cancelled.size < 128) cancelled.add(runId); calls[runId]?.cancel() }
    fun release(runId: String) { calls.remove(runId)?.cancel(); cancelled.remove(runId) }
    private fun current(host: Activity, args: BrokerMonthHttpArgs) =
        args.generation.isNotEmpty() && AssetAccessController.leaseEpoch(host).toString() == args.generation

    fun get(host: Activity, args: BrokerMonthHttpArgs): JSObject {
        val token = args.token ?: throw IllegalArgumentException("BROKER_CREDENTIAL")
        if (!current(host, args) || cancelled.contains(args.runId) || args.remainingMs <= 0 || args.runId.length !in 1..160 ||
            token.length !in 1..4096) throw IllegalArgumentException("BROKER_CANCELLED")
        val endpoint = when (args.kind) { "send" -> "SendRequest"; "get" -> "GetStatement"; else -> throw IllegalArgumentException("BROKER_CONFIGURATION") }
        val builder = (BASE + endpoint).toHttpUrl().newBuilder().addQueryParameter("t", token).addQueryParameter("v", "3")
        if (args.kind == "send") {
            if (!args.query.matches(Regex("[0-9]{1,64}")) || !args.from.matches(Regex("[0-9]{8}")) || !args.to.matches(Regex("[0-9]{8}"))) throw IllegalArgumentException("BROKER_CONFIGURATION")
            builder.addQueryParameter("q", args.query).addQueryParameter("fd", args.from).addQueryParameter("td", args.to)
        } else {
            if (!args.reference.matches(Regex("[0-9]{1,128}"))) throw IllegalArgumentException("BROKER_CONFIGURATION")
            builder.addQueryParameter("q", args.reference)
        }
        val call = client.newCall(Request.Builder().url(builder.build()).header("Accept-Encoding", "identity").get().build())
        call.timeout().timeout(minOf(args.remainingMs, 30000L), TimeUnit.MILLISECONDS)
        if (calls.putIfAbsent(args.runId, call) != null) throw IllegalArgumentException("BROKER_BUSY")
        val buffer = ByteArray(8192)
        try {
            if (!current(host, args) || cancelled.contains(args.runId)) throw IllegalArgumentException("BROKER_CANCELLED")
            call.execute().use { response ->
                if (!current(host, args) || call.isCanceled()) throw IllegalArgumentException("BROKER_CANCELLED")
                if (response.code != 200) return JSObject().apply { put("status", response.code); put("bodyBase64", "") }
                if (response.body?.contentLength()?.let { it > MAX } == true) throw IllegalArgumentException("BROKER_TOO_LARGE")
                val body = ByteArrayOutputStream()
                response.body?.byteStream()?.use { stream ->
                    while (true) {
                        if (!current(host, args) || call.isCanceled()) throw IllegalArgumentException("BROKER_CANCELLED")
                        val count = stream.read(buffer)
                        if (count < 0) break
                        if (body.size() + count > MAX) throw IllegalArgumentException("BROKER_TOO_LARGE")
                        body.write(buffer, 0, count)
                    }
                } ?: throw IllegalArgumentException("BROKER_INVALID_RESPONSE")
                val raw = body.toByteArray()
                try { return JSObject().apply { put("status", response.code); put("bodyBase64", Base64.encodeToString(raw, Base64.NO_WRAP)) } }
                finally { raw.fill(0) }
            }
        } finally { calls.remove(args.runId, call); call.cancel(); buffer.fill(0); args.token = null }
    }
}
