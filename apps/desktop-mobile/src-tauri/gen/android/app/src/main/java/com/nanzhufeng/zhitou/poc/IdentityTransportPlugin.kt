package com.nanzhufeng.zhitou.poc

import android.app.Activity
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.net.HttpURLConnection
import java.net.URI
import java.util.concurrent.Executors

@InvokeArg class IdentityRequestArgs {
    var base: String = ""
    var path: String = ""
    var body: String? = null
    var token: String? = null
}
@InvokeArg class LocalNotificationArgs {
    var action: String = ""
    var generation: String = ""
    var id: String = ""
    var probe: Boolean = false
    var ids: List<String> = emptyList()
}
@InvokeArg class PublicBackgroundArgs { var action: String = "state" }

@TauriPlugin
class IdentityTransportPlugin(activity: Activity) : Plugin(activity) {
    private val host = activity
    private val googleLogin = GoogleAccountLogin(activity)
    private val cloudAuth by lazy { NanfengCloudAuth(activity) }
    private fun cloudReply(invoke: Invoke, body: org.json.JSONObject, status: Int = 200) {
        invoke.resolve(JSObject().apply { put("status", status); put("body", body.toString()) })
    }
    private fun cloudFailure(invoke: Invoke, error: String?) {
        val safe = error?.takeIf { it.matches(Regex("[A-Z_]{1,80}")) } ?: "CLOUD_NETWORK_UNAVAILABLE"
        cloudReply(invoke, org.json.JSONObject().put("code", safe), 400)
    }
    @Command fun cloudDiagnostics(invoke: Invoke) {
        // Closed enums and counters only: no URL, user, request/response body or credential.
        val entries = org.json.JSONArray()
        CloudNetworkJournal.snapshot().forEach { entry ->
            entries.put(org.json.JSONObject().put("at", entry.at).put("operation", entry.operation.name)
                .put("outcome", entry.outcome.name).put("status", entry.status)
                .put("elapsedMs", entry.elapsedMs).put("attempt", entry.attempt))
        }
        invoke.resolve(JSObject().apply { put("entries", entries) })
    }
    @Command fun cloudRequest(invoke: Invoke) {
        val args = try { invoke.parseArgs(IdentityRequestArgs::class.java) }
            catch (_: Exception) { cloudFailure(invoke, "AUTH_PROTOCOL"); return }
        if (args.path == "/health") {
            worker.execute {
                try { cloudReply(invoke, cloudAuth.health()) }
                catch (error: Exception) { cloudFailure(invoke, error.message) }
            }
            return
        }
        if (args.path == "/remembered-profile" || args.path == "/remembered-logout") {
            worker.execute {
                try { cloudReply(invoke, if (args.path == "/remembered-profile") cloudAuth.rememberedProfile() else cloudAuth.forgetRemembered()) }
                catch (error: Exception) { cloudFailure(invoke, error.message) }
                finally { if (args.path == "/remembered-logout") host.runOnUiThread { googleLogin.clear(worker) } }
            }
            return
        }
        val epoch = AssetAccessController.leaseEpoch(host)
        if (epoch < 0) { cloudFailure(invoke, "ASSET_ACCESS_LOCKED"); return }
        if (args.path == "/google-login") {
            host.runOnUiThread {
                googleLogin.launch(worker) { token, nonce, error ->
                    if (error != null) cloudFailure(invoke, error)
                    else try {
                        // Credential Manager may deliver just before Activity.onResume.
                        // Wait only for the existing lease, never grant one in the background.
                        var remaining = 60
                        while (AssetAccessController.session.generation() == epoch &&
                            AssetAccessController.leaseEpoch(host) < 0 && remaining-- > 0) Thread.sleep(50)
                        if (AssetAccessController.leaseEpoch(host) != epoch) throw IllegalStateException("ASSET_ACCESS_CHANGED")
                        cloudReply(invoke, cloudAuth.signIn(token!!, nonce!!))
                    } catch (failure: Exception) { cloudFailure(invoke, failure.message) }
                }
            }
        } else worker.execute {
            try {
                if (AssetAccessController.leaseEpoch(host) != epoch) throw IllegalStateException("ASSET_ACCESS_CHANGED")
                cloudReply(invoke, cloudAuth.dispatch(args.path, args.token ?: throw IllegalStateException("SESSION_INVALID")))
            } catch (error: Exception) { cloudFailure(invoke, error.message) }
            finally {
                if (args.path == "/logout") host.runOnUiThread { googleLogin.clear(worker) }
                args.token = null; args.body = null
            }
        }
    }
    @Command fun brokerMonthRelease(invoke: Invoke) {
        try { BrokerMonthHttp.release(invoke.parseArgs(BrokerMonthCancelArgs::class.java).runId); invoke.resolve() }
        catch (_: Exception) { invoke.reject("BROKER_RELEASE_UNAVAILABLE") }
    }
    @Command fun brokerMonthCancel(invoke: Invoke) {
        try { BrokerMonthHttp.cancel(invoke.parseArgs(BrokerMonthCancelArgs::class.java).runId); invoke.resolve() }
        catch (_: Exception) { invoke.reject("BROKER_CANCEL_UNAVAILABLE") }
    }
    @Command fun brokerMonthGet(invoke: Invoke) {
        val args = try { invoke.parseArgs(BrokerMonthHttpArgs::class.java) }
            catch (_: Exception) { invoke.reject("BROKER_CONFIGURATION"); return }
        worker.execute {
            try { invoke.resolve(BrokerMonthHttp.get(host, args)) }
            catch (error: Exception) { invoke.reject(error.message?.takeIf { it.matches(Regex("BROKER_[A-Z_]+")) } ?: "BROKER_NETWORK_UNKNOWN") }
            finally { args.token = null }
        }
    }
    @Command fun notification(invoke: Invoke) {
        try { invoke.resolve(LocalNotificationController.command(host, invoke.parseArgs(LocalNotificationArgs::class.java))) }
        catch (error: Exception) { invoke.reject(error.message?.takeIf { it.matches(Regex("[A-Z_]+")) } ?: "ANDROID_NOTIFICATION_UNAVAILABLE") }
    }
    @Command fun publicMarket(invoke: Invoke) {
        val args=try{invoke.parseArgs(PublicMarketArgs::class.java)}catch(_:Exception){invoke.reject("MARKET_INVALID_REQUEST");return}
        marketWorker.execute {try{invoke.resolve(PublicMarketBackground.fresh(host,args.url) ?: PublicMarketHttp.get(args).apply { put("fetchedMs",System.currentTimeMillis()) })}catch(error:Exception){invoke.reject(PublicMarketHttp.errorCode(error))}}
    }
    @Command fun publicBackground(invoke: Invoke) {
        val args=try{invoke.parseArgs(PublicBackgroundArgs::class.java)}catch(_:Exception){invoke.reject("MARKET_INVALID_REQUEST");return}
        marketWorker.execute {try{invoke.resolve(PublicMarketBackground.command(host,args.action))}catch(_:Exception){invoke.reject("PUBLIC_BACKGROUND_UNAVAILABLE")}}
    }
    private val marketWorker=Executors.newFixedThreadPool(3)
    private val aiWorker=Executors.newFixedThreadPool(2)
    @Command fun aiProviderPost(invoke: Invoke) {
        val args=try{invoke.parseArgs(AiProviderHttpArgs::class.java)}catch(_:Exception){invoke.reject("AI_HTTP_NOT_SENT");return}
        aiWorker.execute {
            try { invoke.resolve(AiProviderHttp.post(host,args)) }
            catch (_: java.io.InterruptedIOException) { invoke.reject("AI_HTTP_TIMEOUT") }
            catch (error: Exception) { invoke.reject(error.message?.takeIf { it.matches(Regex("AI_HTTP_[A-Z_]+")) } ?: "AI_HTTP_RESULT_UNKNOWN") }
            finally { args.body=null }
        }
    }
    private val worker = Executors.newSingleThreadExecutor()
    private val paths = setOf("/health", "/login", "/session", "/activate", "/logout",
        "/devices", "/revoke", "/request-reset", "/reset-password")

    @Command fun request(invoke: Invoke) {
        val args = try { invoke.parseArgs(IdentityRequestArgs::class.java) }
            catch (_: Exception) { invoke.reject("AUTH_PROTOCOL"); return }
        worker.execute {
            var connection: HttpURLConnection? = null
            var payload: ByteArray? = null
            val bytes = ByteArray(65537)
            try {
                val base = URI(args.base)
                val debugLoopback = BuildConfig.DEBUG && args.base == "http://127.0.0.1:17365"
                if ((!debugLoopback && base.scheme != "https") || base.host.isNullOrEmpty()
                    || base.userInfo != null || base.rawQuery != null || base.rawFragment != null
                    || args.path !in paths || args.base.endsWith("/")) throw IllegalArgumentException()
                connection = URI(args.base + args.path).toURL().openConnection() as HttpURLConnection
                connection.instanceFollowRedirects = false
                connection.connectTimeout = 5000; connection.readTimeout = 5000
                connection.setRequestProperty("Origin", args.base)
                connection.setRequestProperty("x-nanfeng-native", "1")
                args.token?.let { connection.setRequestProperty("Authorization", "Bearer $it") }
                args.body?.let {
                    payload = it.toByteArray(Charsets.UTF_8)
                    if (payload!!.size > 8192) throw IllegalArgumentException()
                    connection.requestMethod = "POST"; connection.doOutput = true
                    connection.setRequestProperty("Content-Type", "application/json")
                    connection.setFixedLengthStreamingMode(payload!!.size)
                    connection.outputStream.use { output -> output.write(payload!!) }
                }
                val status = connection.responseCode
                if (status in 300..399 || connection.contentLengthLong > 65536) throw IllegalArgumentException()
                val input = if (status in 200..299) connection.inputStream else connection.errorStream
                var size = 0
                input.use {
                    if (it == null) throw IllegalArgumentException()
                    while (size < bytes.size) {
                        val count = it.read(bytes, size, bytes.size - size)
                        if (count < 0) break
                        size += count
                    }
                }
                if (size > 65536) throw IllegalArgumentException()
                invoke.resolve(JSObject().apply { put("status", status); put("body", String(bytes, 0, size, Charsets.UTF_8)) })
            } catch (_: Exception) { invoke.reject("NETWORK_UNAVAILABLE") }
            finally { connection?.disconnect(); payload?.fill(0); bytes.fill(0); args.body = null; args.token = null }
        }
    }
}
