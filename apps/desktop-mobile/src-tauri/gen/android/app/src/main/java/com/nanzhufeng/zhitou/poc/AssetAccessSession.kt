package com.nanzhufeng.zhitou.poc

/** Native authorization only. Never persist it or accept a grant from the WebView. */
internal class AssetAccessSession(private val clock: () -> Long = { System.nanoTime() / 1_000_000 }) {
    private var backgroundReuseMs = 30 * 60_000L
    @Synchronized fun setAutoLockMinutes(minutes: Int) { require(minutes in setOf(30,60,120,240,480,720,1440)); backgroundReuseMs=minutes*60_000L }
    private var generation = 0L
    private var authorized = false
    private var foreground = false
    private var pending: Long? = null
    private var scopeGeneration = 0L
    private var pausedAt: Long? = null

    @Synchronized fun resume() {
        val paused=pausedAt
        if (paused != null && (clock()-paused !in 0..backgroundReuseMs)) revokeLease()
        pausedAt=null;foreground=true
    }
    @Synchronized fun pause() { foreground=false;if(authorized) pausedAt=clock() }
    @Synchronized fun reusable(): Boolean = authorized
    @Synchronized fun lock() { revokeLease(); pending = null;pausedAt=null; scopeGeneration++ }
    @Synchronized private fun revokeLease() { generation++; authorized = false }
    @Synchronized fun begin(): Long? {
        if (!foreground || pending != null) return null
        revokeLease()
        pending = generation
        return generation
    }
    @Synchronized fun complete(request: Long, success: Boolean, deviceSecure: Boolean): Boolean {
        if (pending != request) return false
        pending = null
        authorized = success && deviceSecure && foreground
        return authorized
    }
    @Synchronized fun lease(deviceSecure: Boolean, deviceLocked: Boolean): Long {
        if (!deviceSecure || deviceLocked) lock()
        return if (authorized && foreground) generation else -1L
    }
    @Synchronized fun generation(): Long = generation
    @Synchronized fun scopeGeneration(): Long = scopeGeneration
    @Synchronized fun awaiting(): Boolean = pending != null
}
