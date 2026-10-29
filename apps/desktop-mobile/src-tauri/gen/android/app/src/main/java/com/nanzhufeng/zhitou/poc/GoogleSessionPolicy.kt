package com.nanzhufeng.zhitou.poc
/** A cached display identity is explicit. Never guess an account from leftover session files. */
internal object GoogleSessionPolicy {
    fun validReference(value: String) = value.matches(Regex("nanfeng-google-v1:[0-9a-f]{32}"))
    fun select(pointerExists: Boolean, pointer: String?): String? =
        if (pointerExists) pointer?.takeIf(::validReference) else null
}
