package com.nanzhufeng.zhitou.poc

/** Memory only; no plaintext staging file or persistent URI permission. */
internal class FinancialFileCandidate {
    companion object {
        fun limit(kind: String): Int? = when (kind) {
            "trade", "activity", "holding", "broker_daily" -> 2 * 1024 * 1024
            "broker_flex_daily" -> 32 * 1024 * 1024
            "broker_pdf" -> 2 * 1024 * 1024
            "fund_confirmation", "fund_settlement" -> 16 * 1024
            "backup" -> 64 * 1024 * 1024
            else -> null
        }
        fun accepts(kind: String, name: String): Boolean = limit(kind) != null && name.length <= 200 &&
            name.endsWith(if (kind == "backup") ".nfzbkp" else if (kind == "broker_flex_daily") ".xml" else if (kind == "broker_pdf") ".pdf" else if (kind.startsWith("fund_")) ".json" else ".csv", ignoreCase = true)
    }
    data class Candidate(val id: String, val owner: String, val kind: String,
        val name: String, val raw: ByteArray, val expires: Long)
    private var pending: Candidate? = null
    @Synchronized fun save(value: Candidate) { clear(); pending = value }
    @Synchronized fun read(owner: String, kind: String, now: Long): Candidate? {
        val value = pending ?: return null
        if (now >= value.expires || value.owner != owner) { clear(); return null }
        return if (value.kind == kind) value else null
    }
    @Synchronized fun discard(owner: String, id: String) {
        if (pending?.owner == owner && pending?.id == id) clear()
    }
    @Synchronized fun expire(now: Long) { if (pending?.let { now >= it.expires } == true) clear() }
    @Synchronized fun clear() { pending?.raw?.fill(0); pending = null }
}
