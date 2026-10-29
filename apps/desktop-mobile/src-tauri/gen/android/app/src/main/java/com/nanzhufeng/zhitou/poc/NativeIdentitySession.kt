package com.nanzhufeng.zhitou.poc

// System lifecycle events invalidate Rust work before it can return private data.
object NativeIdentitySession {
    @JvmStatic external fun invalidate()
    fun lock() { runCatching { invalidate() } }
}
