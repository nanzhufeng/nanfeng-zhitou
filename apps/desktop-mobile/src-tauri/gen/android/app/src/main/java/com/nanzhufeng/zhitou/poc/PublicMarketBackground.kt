package com.nanzhufeng.zhitou.poc

import android.app.job.JobInfo
import android.app.job.JobScheduler
import android.content.ComponentName
import android.content.Context
import android.util.AtomicFile
import app.tauri.plugin.JSObject
import org.json.JSONArray
import org.json.JSONObject
import java.io.File

/** Public fixed endpoints only. No identity runtime, keys, watchlist, account or ledger access. */
object PublicMarketBackground {
    const val JOB_ID = 731904
    const val INTERVAL = 15 * 60 * 1000L
    data class Source(val id: String, val name: String, val url: String, val symbol: String, val interval: Long)
    private const val yahoo = "https://query1.finance.yahoo.com/v8/finance/chart/"
    val sources = listOf(
        Source("vix", "标普500波动率", yahoo + "%5E%56%49%58?range=1d&interval=1m", "^VIX", INTERVAL),
        Source("vxn", "纳斯达克100波动率", yahoo + "%5E%56%58%4E?range=1d&interval=1m", "^VXN", INTERVAL),
        Source("csi300", "沪深300", "https://web.ifzq.gtimg.cn/appstock/app/fqkline/get?param=sh000300,day,,,2000,qfq", "sh000300", 6 * 60 * 60 * 1000L),
        Source("sse", "上证指数", "https://web.ifzq.gtimg.cn/appstock/app/fqkline/get?param=sh000001,day,,,2000,qfq", "sh000001", 6 * 60 * 60 * 1000L),
        Source("sp500", "标普500", yahoo + "%5EGSPC?range=5y&interval=1d", "^GSPC", 6 * 60 * 60 * 1000L),
        Source("ndx", "纳斯达克100", yahoo + "%5ENDX?range=5y&interval=1d", "^NDX", 6 * 60 * 60 * 1000L)
    )
    private val cycle = PublicRefreshCycle()
    private var activeCall: Pair<Long, okhttp3.Call>? = null
    private fun revoke() { cycle.revoke(); running = false; activeCall?.second?.cancel(); activeCall = null }
    private fun prefs(context: Context) = context.applicationContext.getSharedPreferences("public-market-background-v1", Context.MODE_PRIVATE)
    private fun scheduler(context: Context) = context.getSystemService(JobScheduler::class.java)
    private fun file(context: Context, id: String): AtomicFile {
        require(sources.any { it.id == id })
        val dir = File(context.applicationContext.filesDir, "public-market-background-v1")
        check(dir.isDirectory || dir.mkdirs())
        return AtomicFile(File(dir, "$id.json"))
    }
    private fun snapshot(context: Context, id: String): JSONObject? = try {
        val data = file(context, id).readFully()
        if (data.size > 2_100_000) null else JSONObject(String(data, Charsets.UTF_8))
    } catch (_: Exception) { null }
    @Synchronized fun enabled(context: Context) = prefs(context).getBoolean("enabled", false)
    @Synchronized fun command(context: Context, action: String): JSObject {
        require(action in setOf("state", "enable", "disable"))
        val prefs = prefs(context)
        if (action == "disable") {
            check(prefs.edit().putBoolean("enabled", false).commit())
            revoke()
            scheduler(context).cancel(JOB_ID)
        }
        if (action == "enable") {
            // Do not reset an existing periodic job on every read or repeated click.
            if (!enabled(context) || scheduler(context).getPendingJob(JOB_ID) == null) {
                revoke()
                check(prefs.edit().putBoolean("enabled", true).commit())
                val job = JobInfo.Builder(JOB_ID, ComponentName(context, PublicMarketJobService::class.java))
                    .setRequiredNetworkType(JobInfo.NETWORK_TYPE_ANY).setPeriodic(INTERVAL)
                    .setPersisted(true).setBackoffCriteria(INTERVAL, JobInfo.BACKOFF_POLICY_EXPONENTIAL).build()
                try {
                    check(scheduler(context).schedule(job) == JobScheduler.RESULT_SUCCESS)
                } catch (error: Exception) {
                    prefs.edit().putBoolean("enabled", false).commit()
                    scheduler(context).cancel(JOB_ID)
                    throw error
                }
            }
        }
        val rows = JSONArray()
        for (source in sources) {
            val saved = snapshot(context, source.id)
            rows.put(JSONObject().put("id", source.id).put("name", source.name)
                .put("checkedMs", prefs.getLong("${source.id}.checked", 0))
                .put("fetchedMs", saved?.optLong("fetchedMs", 0) ?: 0)
                .put("sourceTime", saved?.optString("sourceTime", "") ?: "")
                .put("value", saved?.optString("value", "") ?: "")
                .put("error", prefs.getString("${source.id}.error", "") ?: ""))
        }
        return JSObject().apply {
            put("platform", "android"); put("enabled", enabled(context))
            put("scheduled", scheduler(context).getPendingJob(JOB_ID) != null)
            put("running", running); put("intervalMs", INTERVAL); put("sources", rows)
        }
    }
    private var running = false
    @Synchronized fun begin(context: Context): Long? = cycle.begin(enabled(context)).also { if (it != null) running = true }
    @Synchronized fun stop(token: Long) { if (cycle.owns(token)) revoke() }
    @Synchronized fun finish(token: Long) { if (cycle.owns(token)) { cycle.finish(token); running = false } }
    @Synchronized private fun allowed(context: Context, token: Long) = enabled(context) && cycle.owns(token)
    @Synchronized private fun register(context: Context, token: Long, call: okhttp3.Call) {
        if (!allowed(context, token)) { call.cancel(); throw java.io.IOException("Stopped") }
        activeCall = token to call
    }
    @Synchronized private fun release(token: Long) { if (activeCall?.first == token) activeCall = null }
    @Synchronized private fun due(context: Context, token: Long, source: Source, now: Long) =
        allowed(context, token) && PublicRefreshCycle.due(now, prefs(context).getLong("${source.id}.checked", 0), if (prefs(context).getString("${source.id}.error", "").isNullOrEmpty()) source.interval else INTERVAL)

    fun run(context: Context, token: Long) {
        for (source in sources) {
            if (!allowed(context, token)) return
            if (!due(context, token, source, System.currentTimeMillis())) continue
            try {
                val response = PublicMarketHttp.get(PublicMarketArgs().apply { url = source.url }) { register(context, token, it) }
                check(response.optInt("status") == 200)
                val fetched = System.currentTimeMillis()
                val body = response.getString("body")
                val readout = PublicMarketReadout.readout(source.id, source.symbol, body, fetched)
                save(context, token, source, JSONObject().put("body", body).put("fetchedMs", fetched)
                    .put("sourceTime", readout.first).put("value", readout.second), "")
            } catch (error: Exception) {
                save(context, token, source, null, PublicMarketHttp.errorCode(error))
            } finally {
                release(token)
            }
        }
    }
    @Synchronized private fun save(context: Context, token: Long, source: Source, result: JSONObject?, error: String) {
        if (!allowed(context, token)) return
        if (result != null) {
            val old = snapshot(context, source.id)
            require(old == null || result.getString("sourceTime") >= old.optString("sourceTime", ""))
            val target = file(context, source.id)
            val output = target.startWrite()
            try { output.write(result.toString().toByteArray(Charsets.UTF_8)); target.finishWrite(output) }
            catch (failure: Exception) { target.failWrite(output); throw failure }
        }
        check(prefs(context).edit().putLong("${source.id}.checked", System.currentTimeMillis())
            .putString("${source.id}.error", error).commit())
    }
    /** Foreground may reuse only a five-second-old receipt, never relabel its fetch time. */
    @Synchronized fun fresh(context: Context, url: String): JSObject? {
        val source = sources.find { it.url == url } ?: return null
        val saved = snapshot(context, source.id) ?: return null
        if (!PublicRefreshCycle.reusable(System.currentTimeMillis(), saved.optLong("fetchedMs", 0))) return null
        return JSObject().apply { put("status", 200); put("body", saved.getString("body")); put("fetchedMs", saved.getLong("fetchedMs")) }
    }
}
