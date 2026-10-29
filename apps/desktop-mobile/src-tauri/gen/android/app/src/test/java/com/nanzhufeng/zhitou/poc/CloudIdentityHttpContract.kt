package com.nanzhufeng.zhitou.poc

import java.net.InetSocketAddress
import java.net.ServerSocket
import java.net.UnknownHostException
import java.net.SocketTimeoutException
import javax.net.ssl.SSLHandshakeException

fun main() {
    val server = ServerSocket().apply { bind(InetSocketAddress("127.0.0.1", 0)) }
    var requests = 0
    var firstStatus = 503
    var alwaysFail = false
    var responseSize = 2
    val serving = Thread {
        while (!server.isClosed) {
            val socket = try { server.accept() } catch (_: java.net.SocketException) { break }
            socket.use {
                it.soTimeout = 5000
                val reader = it.getInputStream().bufferedReader()
                reader.readLine()
                var contentLength = 0
                while (true) {
                    val line = reader.readLine() ?: break
                    if (line.isEmpty()) break
                    if (line.startsWith("Content-Length:", true)) contentLength = line.substringAfter(':').trim().toInt()
                }
                repeat(contentLength) { reader.read() }
                requests++
                val status = if (requests == 1 || alwaysFail) firstStatus else 200
                val bytes = if (status == 200) "x".repeat(responseSize).toByteArray() else "untrusted private response".toByteArray()
                it.getOutputStream().use { output ->
                    output.write("HTTP/1.1 $status Test\r\nContent-Length: ${bytes.size}\r\nConnection: close\r\n\r\n".toByteArray())
                    output.write(bytes)
                }
            }
        }
    }.apply { isDaemon = true; start() }
    try {
        val entries = mutableListOf<CloudNetworkEntry>()
        val client = CloudIdentityHttp("http://127.0.0.1:${server.localPort}", "synthetic-public-key",
            pause = {}, record = { entries.add(it) })
        check(client.request("GET", "/auth/v1/user", token = "synthetic-secret") == "xx")
        check(requests == 2 && entries.map { it.outcome } == listOf(CloudOutcome.SERVER, CloudOutcome.SUCCESS))
        check(entries[0].status == 503 && entries[1].attempt == 2)
        requests = 0; entries.clear()
        check(runCatching { client.request("POST", "/auth/v1/token?grant_type=refresh_token", "secret-body".toByteArray()) }
            .exceptionOrNull()?.message == "CLOUD_NETWORK_UNAVAILABLE")
        check(requests == 1 && entries.single().operation == CloudOperation.REFRESH)
        for (status in listOf(401, 403, 429, 422)) {
            requests = 0; firstStatus = status; entries.clear()
            val failure = runCatching { client.request("GET", "/auth/v1/user") }.exceptionOrNull() as CloudHttpFailure
            check(requests == 1 && failure.status == status)
            check(failure.code == when (status) { 401,403 -> "SESSION_INVALID";429 -> "RATE_LIMITED";else -> "GOOGLE_AUTH_REJECTED" })
        }
        requests = 0; firstStatus = 503; alwaysFail = true; entries.clear()
        check(runCatching { client.request("GET", "/auth/v1/user") }.isFailure && requests == 2)
        alwaysFail = false; requests = 1; responseSize = 65537
        check(runCatching { client.request("GET", "/auth/v1/user") }.exceptionOrNull()?.message == "AUTH_PROTOCOL")
        for ((exception, outcome, attempts) in listOf(
            Triple(UnknownHostException("private hostname"), CloudOutcome.DNS, 2),
            Triple(SocketTimeoutException("private address"), CloudOutcome.TIMEOUT, 1),
            Triple(SSLHandshakeException("private certificate details"), CloudOutcome.TLS, 1))) {
            var opened = 0; entries.clear()
            val broken = CloudIdentityHttp("https://example.invalid", "synthetic", open = { opened++; throw exception },
                pause = {}, record = { entries.add(it) })
            val failure = runCatching { broken.request("GET", "/auth/v1/user", token = "never-log-me") }.exceptionOrNull()
            check(failure?.message == "CLOUD_NETWORK_UNAVAILABLE" && opened == attempts)
            check(entries.all { it.outcome == outcome })
            check(entries.toString().let { !it.contains("private") && !it.contains("never-log-me") })
        }
        repeat(40) { CloudNetworkJournal.record(CloudNetworkEntry(it.toLong(), CloudOperation.USER, CloudOutcome.DNS, 0, 1, 1)) }
        check(CloudNetworkJournal.snapshot().size == 32 && CloudNetworkJournal.snapshot().first().at == 8L)
        println("PASS actual HTTP transport: transient GET recovery, bounded retries, no token POST replay, auth/rate-limit handling, body limit, DNS/timeout/TLS codes, bounded secret-free journal")
    } finally { server.close(); serving.join(2000) }
}
