package com.nanzhufeng.zhitou.poc

/** The token endpoint has already rotated credentials before /user can fail. */
internal data class CloudCredentials(val access: String, val refresh: String, val expires: Long, val owner: String)

internal object CloudSessionRenewal {
    fun <T> verifyOrRenew(current: CloudCredentials, now: Long, exchange: () -> CloudCredentials,
                         persist: (CloudCredentials) -> Unit, verify: (CloudCredentials) -> T): T {
        if (current.expires <= now + 60) return renew(current, now, exchange, persist, verify)
        try { return verify(current) }
        catch (error: CloudHttpFailure) {
            // Server expiry may precede the phone clock. Recover once, but a second 401 is authoritative.
            if (error.status != 401) throw error
            return renew(current, now, exchange, persist, verify)
        }
    }
    fun <T> renew(current: CloudCredentials, now: Long, exchange: () -> CloudCredentials,
                  persist: (CloudCredentials) -> Unit, verify: (CloudCredentials) -> T): T {
        val next = exchange()
        require(next.access.isNotBlank() && next.refresh.isNotBlank() && next.expires > now) { "AUTH_PROTOCOL" }
        check(next.owner == current.owner) { "IDENTITY_MISMATCH" }
        persist(next)
        return verify(next)
    }
}
