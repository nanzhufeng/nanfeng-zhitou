package com.nanzhufeng.zhitou.poc

import org.json.JSONObject

object PublicMarketReadout {
    private fun dateFormat(pattern: String, zone: String) = java.text.SimpleDateFormat(pattern, java.util.Locale.US).apply { isLenient = false; timeZone = java.util.TimeZone.getTimeZone(zone) }
    /** Verify identity and source timestamp before replacing the last successful public snapshot. */
    fun readout(id: String, symbol: String, body: String, fetched: Long): Pair<String, String> {
        val data = JSONObject(body)
        if (symbol.startsWith("^")) {
            val chart = data.getJSONObject("chart")
            require(chart.isNull("error"))
            val result = chart.getJSONArray("result").getJSONObject(0)
            val meta = result.getJSONObject("meta")
            require(meta.getString("symbol") == symbol)
            val seconds: Long
            val value: Double
            if (id in setOf("vix", "vxn")) {
                seconds = meta.getLong("regularMarketTime"); value = meta.getDouble("regularMarketPrice")
            } else {
                val times = result.getJSONArray("timestamp")
                val closes = result.getJSONObject("indicators").getJSONArray("quote").getJSONObject(0).getJSONArray("close")
                val index = (minOf(times.length(), closes.length()) - 1 downTo 0).first { !closes.isNull(it) && !times.isNull(it) }
                seconds = times.getLong(index); value = closes.getDouble(index)
            }
            require(seconds > 0 && seconds <= fetched / 1000 + 300 && value.isFinite() && value > 0)
            return dateFormat("yyyy-MM-dd\'T\'HH:mm:ss\'Z\'", "UTC").format(java.util.Date(seconds * 1000)) to value.toString()
        }
        require(data.getInt("code") == 0)
        val result = data.getJSONObject("data").getJSONObject(symbol)
        val rows = result.optJSONArray("day") ?: result.getJSONArray("qfqday")
        val row = rows.getJSONArray(rows.length() - 1)
        val date = row.getString(0)
        require(Regex("[0-9]{4}-[0-9]{2}-[0-9]{2}").matches(date))
        val formatter = dateFormat("yyyy-MM-dd", "Asia/Shanghai")
        require(formatter.format(requireNotNull(formatter.parse(date))) == date)
        val value = row.getString(2).toDouble()
        require(date <= formatter.format(java.util.Date(fetched)) && value.isFinite() && value > 0)
        return date to value.toString()
    }
}
