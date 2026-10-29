package com.nanzhufeng.zhitou.poc

import java.io.IOException
import java.net.HttpURLConnection
import java.net.URI
import java.net.UnknownHostException
import java.net.SocketTimeoutException
import java.net.ConnectException
import javax.net.ssl.SSLException

internal enum class CloudOperation { SETTINGS, USER, REFRESH, LOGIN, LOGOUT, BACKEND_CHECK, OTHER }
internal enum class CloudOutcome { SUCCESS, DNS, TIMEOUT, CONNECT, TLS, IO, SERVER, RATE_LIMIT, AUTH, PROTOCOL }
internal data class CloudNetworkEntry(val at: Long, val operation: CloudOperation, val outcome: CloudOutcome,
                                     val status: Int, val elapsedMs: Long, val attempt: Int)
internal object CloudNetworkJournal {
    private val entries = java.util.ArrayDeque<CloudNetworkEntry>()
    @Synchronized fun record(entry: CloudNetworkEntry) {
        if (entries.size == 32) entries.removeFirst()
        entries.addLast(entry)
    }
    @Synchronized fun snapshot(): List<CloudNetworkEntry> = entries.toList()
}

internal class CloudHttpFailure(val code: String, val outcome: CloudOutcome, val status: Int = 0) : IOException(code)

/** Only read requests may retry; never replay a token rotation or logout after an unknown result. */
internal class CloudIdentityHttp(private val base: String, private val publicKey: String,
    private val open: (URI) -> HttpURLConnection = { it.toURL().openConnection() as HttpURLConnection },
    private val pause: () -> Unit = { Thread.sleep(200) },
    private val record: (CloudNetworkEntry) -> Unit = CloudNetworkJournal::record) {

    fun request(method: String, path: String, body: ByteArray? = null, token: String? = null): String {
        val operation = when {
            path == "/auth/v1/user" -> CloudOperation.USER
            path == "/auth/v1/settings" -> CloudOperation.SETTINGS
            path == "/auth/v1/token?grant_type=refresh_token" -> CloudOperation.REFRESH
            path == "/auth/v1/token?grant_type=id_token" -> CloudOperation.LOGIN
            path.startsWith("/auth/v1/logout") -> CloudOperation.LOGOUT
            path.startsWith("/rest/v1/") -> CloudOperation.BACKEND_CHECK
            else -> CloudOperation.OTHER
        }
        for (attempt in 1..2) {
            val started = System.nanoTime()
            var status = 0
            var connection: HttpURLConnection? = null
            var failure: CloudHttpFailure? = null
            try {
                connection = open(URI(base + path))
                connection.instanceFollowRedirects = false
                connection.connectTimeout = 10000
                connection.readTimeout = 10000
                connection.requestMethod = method
                connection.setRequestProperty("apikey", publicKey)
                token?.let { connection.setRequestProperty("Authorization", "Bearer $it") }
                body?.let {
                    connection.doOutput = true
                    connection.setRequestProperty("Content-Type", "application/json")
                    connection.setFixedLengthStreamingMode(it.size)
                    connection.outputStream.use { output -> output.write(it) }
                }
                status = connection.responseCode
                if (status !in 200..299) throw when (status) {
                    401, 403 -> CloudHttpFailure("SESSION_INVALID", CloudOutcome.AUTH, status)
                    400, 422 -> CloudHttpFailure("GOOGLE_AUTH_REJECTED", CloudOutcome.AUTH, status)
                    429 -> CloudHttpFailure("RATE_LIMITED", CloudOutcome.RATE_LIMIT, status)
                    else -> CloudHttpFailure("CLOUD_NETWORK_UNAVAILABLE", CloudOutcome.SERVER, status)
                }
                val bytes = ByteArray(65537)
                val result = try {
                    var size = 0
                    connection.inputStream.use { input ->
                        while (size < bytes.size) {
                            val count = input.read(bytes, size, bytes.size - size)
                            if (count < 0) break
                            size += count
                        }
                    }
                    if (size == bytes.size) throw CloudHttpFailure("AUTH_PROTOCOL", CloudOutcome.PROTOCOL, status)
                    String(bytes, 0, size, Charsets.UTF_8)
                } finally { bytes.fill(0) }
                record(CloudNetworkEntry(System.currentTimeMillis(), operation, CloudOutcome.SUCCESS,
                    status, (System.nanoTime() - started) / 1_000_000, attempt))
                return result
            } catch (error: IOException) {
                failure = if (error is CloudHttpFailure) error else CloudHttpFailure("CLOUD_NETWORK_UNAVAILABLE", when (error) {
                    is UnknownHostException -> CloudOutcome.DNS
                    is SocketTimeoutException -> CloudOutcome.TIMEOUT
                    is ConnectException -> CloudOutcome.CONNECT
                    is SSLException -> CloudOutcome.TLS
                    else -> CloudOutcome.IO
                }, status)
                record(CloudNetworkEntry(System.currentTimeMillis(), operation, failure.outcome,
                    failure.status, (System.nanoTime() - started) / 1_000_000, attempt))
            } finally { connection?.disconnect() }
            val error = requireNotNull(failure)
            val retryable = error.outcome in listOf(CloudOutcome.DNS, CloudOutcome.CONNECT, CloudOutcome.IO) ||
                error.status in listOf(500, 502, 503, 504)
            // Timeout already consumed the bounded request window; normal background backoff handles it.
            if (attempt == 2 || method !in listOf("GET", "HEAD") || !retryable) throw error
            pause()
        }
        error("AUTH_PROTOCOL")
    }
}
