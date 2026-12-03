package com.nanzhufeng.zhitou.poc

fun main() {
    val cycle = PublicRefreshCycle()
    check(cycle.begin(false) == null)
    val first = requireNotNull(cycle.begin(true))
    check(cycle.begin(true) == null)
    cycle.revoke()
    val second = requireNotNull(cycle.begin(true))
    check(!cycle.owns(first) && cycle.owns(second))
    cycle.finish(first)
    check(cycle.owns(second))
    cycle.finish(second)
    check(cycle.begin(true) != null)
    check(!PublicRefreshCycle.due(1000, 999, 900000))
    check(PublicRefreshCycle.due(900999, 999, 900000))
    check(PublicRefreshCycle.due(998, 999, 900000))
    check(PublicRefreshCycle.reusable(6000, 1000))
    check(!PublicRefreshCycle.reusable(6001, 1000) && !PublicRefreshCycle.reusable(999, 1000))
    val now = 1794000000000L
    val quote = """{"chart":{"error":null,"result":[{"meta":{"symbol":"^VIX","regularMarketTime":1793999900,"regularMarketPrice":25.64}}]}}"""
    check(PublicMarketReadout.readout("vix", "^VIX", quote, now).second == "25.64")
    fun reject(body: String, id: String = "vix", symbol: String = "^VIX") {
        check(runCatching { PublicMarketReadout.readout(id, symbol, body, now) }.isFailure)
    }
    reject(quote.replace("^VIX", "^VXN"))
    reject(quote.replace("1793999900", "1893999900"))
    reject(quote.replace("25.64", "null"))
    reject(quote.replace("25.64", "0"))
    reject(quote.replace("\"error\":null", "\"error\":{\"code\":\"blocked\"}"))
    val history = """{"chart":{"error":null,"result":[{"meta":{"symbol":"^GSPC"},"timestamp":[1793913500,1793999900],"indicators":{"quote":[{"close":[5000,null]}]}}]}}"""
    check(PublicMarketReadout.readout("sp500", "^GSPC", history, now).second == "5000.0")
    val china = """{"code":0,"data":{"sh000300":{"day":[["2026-11-06","4000","4010","4020","3990","100"]]}}}"""
    check(PublicMarketReadout.readout("csi300", "sh000300", china, now).second == "4010.0")
    reject(china.replace("2026-11-06", "2026-02-30"), "csi300", "sh000300")
    reject(china.replace("2026-11-06", "2030-11-06"), "csi300", "sh000300")
    reject(china, "sse", "sh000001")
    println("PASS public background lifecycle, no overlap, revoke/re-enable/late completion, due/backward clock, five-second reuse, source identity/time/value/history contracts")
}
