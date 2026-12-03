package com.nanzhufeng.zhitou.poc

/** One process owner; revocation invalidates in-flight work before another request or write. */
class PublicRefreshCycle {
    private var generation = 0L
    private var active: Long? = null
    @Synchronized fun begin(enabled: Boolean): Long? {
        if (!enabled || active != null) return null
        generation += 1
        active = generation
        return generation
    }
    @Synchronized fun owns(token: Long) = active == token
    @Synchronized fun revoke() { generation += 1; active = null }
    @Synchronized fun finish(token: Long) { if (active == token) active = null }
    companion object {
        fun due(now: Long, checked: Long, interval: Long) = checked <= 0 || now < checked || now - checked >= interval
        fun reusable(now: Long, fetched: Long) = fetched > 0 && now >= fetched && now - fetched <= 5_000L
    }
}
