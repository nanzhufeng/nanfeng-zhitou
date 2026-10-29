package com.nanzhufeng.zhitou.poc

import android.app.Activity
import android.os.CancellationSignal
import android.util.Base64
import androidx.credentials.CredentialManager
import androidx.credentials.ClearCredentialStateRequest
import androidx.credentials.CredentialManagerCallback
import androidx.credentials.CustomCredential
import androidx.credentials.GetCredentialRequest
import androidx.credentials.GetCredentialResponse
import androidx.credentials.exceptions.GetCredentialException
import androidx.credentials.exceptions.GetCredentialCancellationException
import androidx.credentials.exceptions.NoCredentialException
import androidx.credentials.exceptions.ClearCredentialException
import com.google.android.libraries.identity.googleid.GetSignInWithGoogleOption
import com.google.android.libraries.identity.googleid.GoogleIdTokenCredential
import java.security.MessageDigest
import java.security.SecureRandom
import java.util.concurrent.Executor

/** The ID token never crosses the native boundary. Each explicit tap opens Google's account picker. */
internal class GoogleAccountLogin(private val activity: Activity) {
    @Volatile private var pending: CancellationSignal? = null

    fun clear(executor: Executor) {
        try {
            CredentialManager.create(activity).clearCredentialStateAsync(ClearCredentialStateRequest(), null, executor,
                object : CredentialManagerCallback<Void?, ClearCredentialException> {
                    override fun onResult(result: Void?) {}
                    override fun onError(error: ClearCredentialException) {}
                })
        } catch (_: Exception) { /* The local session is already revoked. */ }
    }

    fun launch(executor: Executor, result: (String?, String?, String?) -> Unit) {
        if (pending != null) { result(null, null, "GOOGLE_LOGIN_PENDING"); return }
        if (!NanfengCloudAuth.configured()) { result(null, null, "GOOGLE_NOT_CONFIGURED"); return }
        val nonceBytes = ByteArray(32).also(SecureRandom()::nextBytes)
        val nonce = Base64.encodeToString(nonceBytes, Base64.URL_SAFE or Base64.NO_WRAP or Base64.NO_PADDING)
        nonceBytes.fill(0)
        val hashedNonce = MessageDigest.getInstance("SHA-256").digest(nonce.toByteArray()).joinToString("") { "%02x".format(it) }
        val cancellation = CancellationSignal()
        pending = cancellation
        try {
            val option = GetSignInWithGoogleOption.Builder(BuildConfig.NANFENG_GOOGLE_WEB_CLIENT_ID)
                .setNonce(hashedNonce).build()
            CredentialManager.create(activity).getCredentialAsync(
                activity, GetCredentialRequest.Builder().addCredentialOption(option).build(), cancellation,
                executor, object : CredentialManagerCallback<GetCredentialResponse, GetCredentialException> {
                    override fun onResult(value: GetCredentialResponse) {
                        pending = null
                        val credential = value.credential
                        try {
                            require(credential is CustomCredential && credential.type == GoogleIdTokenCredential.TYPE_GOOGLE_ID_TOKEN_CREDENTIAL)
                            result(GoogleIdTokenCredential.createFrom(credential.data).idToken, nonce, null)
                        } catch (_: Exception) { result(null, null, "GOOGLE_CREDENTIAL_INVALID") }
                    }
                    override fun onError(error: GetCredentialException) {
                        pending = null
                        result(null, null, when (error) {
                            is GetCredentialCancellationException -> "GOOGLE_LOGIN_CANCELLED"
                            is NoCredentialException -> "GOOGLE_ACCOUNT_UNAVAILABLE"
                            else -> "GOOGLE_LOGIN_UNAVAILABLE"
                        })
                    }
                })
        } catch (_: Exception) { pending = null; result(null, null, "GOOGLE_LOGIN_UNAVAILABLE") }
    }
}
