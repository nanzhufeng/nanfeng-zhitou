package com.nanzhufeng.zhitou.poc

/** Native authorization only. Persistence is accepted only from the native sealed store. */
internal class AssetAccessSession(private val clock: () -> Long = { System.nanoTime() / 1_000_000 }) {
    private var validityMs = 30 * 60_000L
    @Synchronized fun setAutoLockMinutes(minutes: Int) { require(minutes in setOf(30,60,120,240,480,720,1440)); validityMs=minutes*60_000L }
    private var generation = 0L
    private var verifiedAt: Long? = null
    private var foreground = false
    private var pending: Long? = null
    private var scopeGeneration = 0L
    @Synchronized fun resume() {
        expire();foreground=true
    }
    @Synchronized fun pause() { foreground=false }
    // Activity teardown is a distinct lifecycle seam from an explicit device lock.
    @Synchronized fun detach() {
        pause()
        // A result owned by a destroyed Activity may never authorize its replacement.
        if (pending != null) { pending=null;revokeLease() }
    }
    @Synchronized fun reusable(): Boolean { expire();return verifiedAt!=null }
    @Synchronized fun verifiedAt(): Long? { expire();return verifiedAt }
    @Synchronized fun remainingMs(): Long {expire();return verifiedAt?.let {validityMs-(clock()-it)} ?: 0L}
    @Synchronized fun restoreSealed(issuedAt: Long): Boolean {
        if(pending!=null || !foreground || issuedAt<0 || clock()<issuedAt || clock()-issuedAt>=validityMs) return false
        verifiedAt=issuedAt;return true
    }
    @Synchronized fun lock() { revokeLease(); pending = null;scopeGeneration++ }
    @Synchronized private fun revokeLease() { generation++; verifiedAt = null }
    private fun expire() { val issued=verifiedAt;if(issued!=null && (clock()<issued || clock()-issued>=validityMs)) revokeLease() }
    @Synchronized fun begin(): Long? {
        if (!foreground || pending != null) return null
        revokeLease()
        pending = generation
        return generation
    }
    @Synchronized fun complete(request: Long, success: Boolean, deviceSecure: Boolean): Boolean {
        if (pending != request) return false
        pending = null
        verifiedAt = if(success && deviceSecure && foreground) clock() else null
        return verifiedAt!=null
    }
    @Synchronized fun lease(deviceSecure: Boolean, deviceLocked: Boolean): Long {
        if (!deviceSecure) lock()
        expire()
        return if (verifiedAt!=null && foreground && !deviceLocked) generation else -1L
    }
    @Synchronized fun generation(): Long = generation
    @Synchronized fun scopeGeneration(): Long = scopeGeneration
    @Synchronized fun awaiting(): Boolean = pending != null
}
