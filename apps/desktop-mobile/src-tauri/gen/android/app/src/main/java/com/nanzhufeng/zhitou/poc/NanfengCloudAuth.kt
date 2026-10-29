package com.nanzhufeng.zhitou.poc

import android.content.Context
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.AtomicFile
import org.json.JSONObject
import java.io.File
import java.io.FileNotFoundException
import java.net.URI
import java.security.KeyStore
import java.security.MessageDigest
import java.util.UUID
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/** Supabase tokens are encrypted by Android Keystore; Rust receives only a local opaque reference. */
internal class NanfengCloudAuth(context: Context) {
    private val root = File(context.noBackupFilesDir, "nanfeng-cloud-auth-v1").apply { mkdirs() }
    private val avatars = GoogleAvatarStore(context)
    private val activeSession = AtomicFile(File(root, "active-session"))
    private val deviceFile = AtomicFile(File(root, "device-id"))
    private val base get() = BuildConfig.NANFENG_CLOUD_URL.trimEnd('/')
    private val authority get() = MessageDigest.getInstance("SHA-256")
        .digest("nanfeng.zhitou.supabase:$base".toByteArray()).joinToString("") { "%02x".format(it) }.take(32)

    companion object {
        const val HANDLE_PREFIX = "nanfeng-google-v1:"
        fun configured(): Boolean = runCatching {
            val uri = URI(BuildConfig.NANFENG_CLOUD_URL)
            uri.scheme == "https" && !uri.host.isNullOrEmpty() && uri.userInfo == null &&
                uri.rawQuery == null && uri.rawFragment == null && uri.path.orEmpty() in listOf("", "/") &&
                BuildConfig.NANFENG_CLOUD_PUBLISHABLE_KEY.isNotBlank() &&
                BuildConfig.NANFENG_GOOGLE_WEB_CLIENT_ID.endsWith(".apps.googleusercontent.com")
        }.getOrDefault(false)
    }

    @Synchronized fun signIn(idToken: String, nonce: String): JSONObject {
        check(configured()) { "GOOGLE_NOT_CONFIGURED" }
        val session = request("POST", "/auth/v1/token?grant_type=id_token",
            JSONObject().put("provider", "google").put("id_token", idToken).put("nonce", nonce))
        val user = verifiedUser(session)
        // Match Nanfengji's authenticated backend check; HEAD never downloads key envelopes or business data.
        request("HEAD", "/rest/v1/nanfeng_account_keys?select=user_id&limit=0", token = session.getString("access_token"))
        request("HEAD", "/rest/v1/nanfeng_sync_documents?select=user_id&limit=0", token = session.getString("access_token"))
        val handle = HANDLE_PREFIX + UUID.randomUUID().toString().replace("-", "")
        session.put("issuer", base).put("verified_user", user).put("device_id", deviceId())
            .put("verified_at", System.currentTimeMillis())
        save(handle, session)
        atomicWrite(activeSession, handle.toByteArray())
        runCatching { avatars.activate(user.getString("id")) }
        return profile(session, user).put("token", handle)
    }

    fun health(): JSONObject {
        val settings = request("GET", "/auth/v1/settings")
        check(settings.optJSONObject("external")?.optBoolean("google") == true) { "GOOGLE_NOT_CONFIGURED" }
        return JSONObject().put("service", "nanfeng-google-identity").put("protocol", 1)
    }

    @Synchronized fun dispatch(path: String, handle: String): JSONObject {
        val session = load(handle)
        if (path == "/logout") {
            // Local revocation is unconditional even if the network is unavailable.
            try { request("POST", "/auth/v1/logout?scope=local", JSONObject(), session.getString("access_token")) }
            finally {
                try { atomicWrite(activeSession, ByteArray(0)) }
                finally { runCatching { avatars.clear(session.getJSONObject("verified_user").getString("id")) }; file(handle).delete() }
            }
            return JSONObject()
        }
        if (path != "/session" && path != "/devices") throw IllegalStateException("GOOGLE_OPERATION_UNAVAILABLE")
        val now = System.currentTimeMillis() / 1000
        val current = CloudCredentials(session.getString("access_token"), session.getString("refresh_token"),
            session.getLong("expires_at"), session.getJSONObject("verified_user").getString("id"))
        val user = CloudSessionRenewal.verifyOrRenew(current, now, exchange = {
                val refreshed = request("POST", "/auth/v1/token?grant_type=refresh_token",
                    JSONObject().put("refresh_token", current.refresh))
                val expiry = if (refreshed.has("expires_at")) refreshed.getLong("expires_at")
                    else System.currentTimeMillis() / 1000 + refreshed.getLong("expires_in")
                CloudCredentials(refreshed.getString("access_token"), refreshed.getString("refresh_token"), expiry,
                    refreshed.getJSONObject("user").getString("id"))
            }, persist = { next ->
                session.put("access_token", next.access).put("refresh_token", next.refresh).put("expires_at", next.expires)
                // Keep the last successful verification time until /user actually succeeds.
                save(handle, session)
            }, verify = { verifiedUser(session) })
        check(user.getString("id") == session.getJSONObject("verified_user").getString("id")) { "IDENTITY_MISMATCH" }
        session.put("verified_user", user).put("verified_at", System.currentTimeMillis())
        save(handle, session)
        atomicWrite(activeSession, handle.toByteArray())
        val profile = profile(session, user)
        if (path == "/devices") throw IllegalStateException("GOOGLE_DEVICE_MANAGEMENT_UNAVAILABLE")
        return profile
    }

    private fun activeReference(): String? {
        val bytes = try { activeSession.readFully() }
            catch (_: FileNotFoundException) { return null }
            catch (_: Exception) { throw IllegalStateException("GOOGLE_SESSION_UNAVAILABLE") }
        val value = String(bytes)
        if (value.isEmpty()) return null
        return GoogleSessionPolicy.select(true, value) ?: throw IllegalStateException("AUTH_PROTOCOL")
    }

    @Synchronized fun rememberedProfile(): JSONObject {
        val handle = activeReference() ?: return JSONObject()
        check(configured()) { "GOOGLE_NOT_CONFIGURED" }
        val session = load(handle)
        val user = session.getJSONObject("verified_user")
        require(user.optString("id").matches(Regex("[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}"))) { "AUTH_PROTOCOL" }
        require(user.optString("email").isNotBlank() && user.optString("email_confirmed_at").isNotBlank()) { "AUTH_PROTOCOL" }
        val value = profile(session, user, false)
        val previousVerification = session.getLong("verified_at").coerceAtLeast(1)
        return value.put("verified_ms", minOf(previousVerification, value.getLong("expires_ms") - 1))
    }

    @Synchronized fun forgetRemembered(): JSONObject {
        val handle = activeReference()
        // The tombstone makes explicit logout durable, including old-session migration.
        atomicWrite(activeSession, ByteArray(0))
        if (handle != null) {
            try {
                val session = load(handle)
                runCatching { request("POST", "/auth/v1/logout?scope=local", JSONObject(), session.getString("access_token")) }
                runCatching { avatars.clear(session.getJSONObject("verified_user").getString("id")) }
            } catch (_: Exception) { }
            finally { file(handle).delete() }
        }
        return JSONObject()
    }

    private fun verifiedUser(session: JSONObject): JSONObject {
        require(session.optString("access_token").isNotBlank() && session.optString("refresh_token").isNotBlank()) { "AUTH_PROTOCOL" }
        if (!session.has("expires_at")) session.put("expires_at", System.currentTimeMillis() / 1000 + session.getLong("expires_in"))
        val user = request("GET", "/auth/v1/user", token = session.getString("access_token"))
        require(user.getString("id").matches(Regex("[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}"))) { "AUTH_PROTOCOL" }
        require(user.optString("email").isNotBlank() && user.optString("email_confirmed_at").isNotBlank()) { "GOOGLE_EMAIL_UNVERIFIED" }
        val identities = user.optJSONArray("identities") ?: throw IllegalStateException("AUTH_PROTOCOL")
        require((0 until identities.length()).any { identities.getJSONObject(it).optString("provider") == "google" }) { "GOOGLE_IDENTITY_REQUIRED" }
        return user
    }

    private fun profile(session: JSONObject, user: JSONObject, refreshAvatar: Boolean = true): JSONObject {
        val metadata = user.optJSONObject("user_metadata")
        val name = metadata?.optString("full_name")?.takeIf { it.isNotBlank() }
            ?: metadata?.optString("name")?.takeIf { it.isNotBlank() } ?: user.getString("email")
        return JSONObject().put("authority", authority).put("user_id", user.getString("id").replace("-", ""))
            .put("username", name.take(128)).put("email", user.getString("email"))
            .put("device_id", session.getString("device_id")).put("device_label", "Android Google 账号")
            .put("verified_ms", System.currentTimeMillis()).put("expires_ms", session.getLong("expires_at") * 1000)
            .put("google_avatar", avatars.read(user.getString("id"),
                listOf("avatar_url", "picture").mapNotNull { metadata?.optString(it) }
                    .firstOrNull { GoogleAvatarStore.validSource(it) }, base, session.getString("access_token"), refreshAvatar))
    }

    private fun request(method: String, path: String, body: JSONObject? = null, token: String? = null): JSONObject {
        check(configured()) { "GOOGLE_NOT_CONFIGURED" }
        val bytes = body?.toString()?.toByteArray(Charsets.UTF_8)
        try {
            val result = CloudIdentityHttp(base, BuildConfig.NANFENG_CLOUD_PUBLISHABLE_KEY).request(method, path, bytes, token)
            return if (result.isEmpty()) JSONObject() else JSONObject(result)
        } finally { bytes?.fill(0) }
    }

    private fun file(handle: String): AtomicFile {
        require(handle.startsWith(HANDLE_PREFIX) && handle.removePrefix(HANDLE_PREFIX).matches(Regex("[0-9a-f]{32}"))) { "SESSION_INVALID" }
        return AtomicFile(File(root, handle.removePrefix(HANDLE_PREFIX)))
    }
    private fun load(handle: String): JSONObject {
        val bytes = try { file(handle).readFully() }
            catch (_: FileNotFoundException) { throw IllegalStateException("SESSION_INVALID") }
        try {
            require(bytes.size in 29..131072) { "SESSION_INVALID" }
            val cipher = Cipher.getInstance("AES/GCM/NoPadding")
            cipher.init(Cipher.DECRYPT_MODE, secretKey(), GCMParameterSpec(128, bytes.copyOfRange(0, 12)))
            cipher.updateAAD(handle.toByteArray())
            val plaintext = cipher.doFinal(bytes, 12, bytes.size - 12)
            try { return JSONObject(String(plaintext, Charsets.UTF_8)).also {
                check(it.getString("issuer") == base) { "IDENTITY_MISMATCH" }
                if (!it.has("verified_at")) it.put("verified_at", file(handle).baseFile.lastModified().coerceAtLeast(1))
            } }
            finally { plaintext.fill(0) }
        } finally { bytes.fill(0) }
    }
    private fun save(handle: String, session: JSONObject) {
        val cipher = Cipher.getInstance("AES/GCM/NoPadding")
        cipher.init(Cipher.ENCRYPT_MODE, secretKey()); cipher.updateAAD(handle.toByteArray())
        // Persist only the Supabase session, never optional provider tokens or raw exchange fields.
        val stored = JSONObject()
        for (key in listOf("access_token", "refresh_token", "expires_at", "issuer", "verified_user", "device_id", "verified_at")) stored.put(key, session.get(key))
        val plaintext = stored.toString().toByteArray()
        try { atomicWrite(file(handle), cipher.iv + cipher.doFinal(plaintext)) }
        finally { plaintext.fill(0) }
    }
    private fun atomicWrite(file: AtomicFile, bytes: ByteArray) {
        val output = file.startWrite()
        try { output.write(bytes); file.finishWrite(output) }
        catch (error: Exception) { file.failWrite(output); throw error }
        finally { bytes.fill(0) }
    }
    private fun deviceId(): String {
        if (deviceFile.baseFile.exists()) return String(deviceFile.readFully()).also { require(it.matches(Regex("[0-9a-f]{32}"))) }
        return UUID.randomUUID().toString().replace("-", "").also { atomicWrite(deviceFile, it.toByteArray()) }
    }
    private fun secretKey(): SecretKey {
        val alias = "nanfeng.zhitou.cloud.auth.v1"
        val store = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        (store.getKey(alias, null) as? SecretKey)?.let { return it }
        return KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore").apply {
            init(KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM).setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE).setKeySize(256).build())
        }.generateKey()
    }
}
