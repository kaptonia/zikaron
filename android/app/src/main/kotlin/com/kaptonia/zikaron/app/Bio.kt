package com.kaptonia.zikaron.app

import android.app.Activity
import android.content.Context
import android.hardware.biometrics.BiometricManager
import android.hardware.biometrics.BiometricPrompt
import android.os.CancellationSignal
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyPermanentlyInvalidatedException
import android.security.keystore.KeyProperties
import java.io.File
import java.security.KeyStore
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

class SealedPin(val iv: ByteArray, val body: ByteArray) {
    fun bytes(): ByteArray = byteArrayOf(iv.size.toByte()) + iv + body

    companion object {
        private const val IV = 12
        private const val TAG = 16

        fun of(bytes: ByteArray): SealedPin? {
            if (bytes.size <= 1 + IV + TAG || bytes[0].toInt() != IV) return null
            return SealedPin(bytes.copyOfRange(1, 1 + IV), bytes.copyOfRange(1 + IV, bytes.size))
        }

        fun at(file: File): SealedPin? = runCatching { file.readBytes() }.getOrNull()?.let(::of)
    }
}

class Bio(private val ctx: Context, dir: File) {
    private val sealed = File(dir, "passcode.sealed")
    private val alias = "zikaron-passcode"
    private val transform = "AES/GCM/NoPadding"

    enum class Can { Yes, NoneEnrolled, NoStrong }

    fun can(): Can {
        val bm = ctx.getSystemService(BiometricManager::class.java) ?: return Can.NoStrong
        return when (bm.canAuthenticate(BiometricManager.Authenticators.BIOMETRIC_STRONG)) {
            BiometricManager.BIOMETRIC_SUCCESS -> Can.Yes
            BiometricManager.BIOMETRIC_ERROR_NONE_ENROLLED -> Can.NoneEnrolled
            else -> Can.NoStrong
        }
    }

    fun on(): Boolean = SealedPin.at(sealed) != null

    fun void() {
        sealed.delete()
        runCatching { store().deleteEntry(alias) }
    }

    private fun store(): KeyStore = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }

    private fun freshKey(): SecretKey {
        runCatching { store().deleteEntry(alias) }
        val gen = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
        gen.init(
            KeyGenParameterSpec.Builder(alias, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256)
                .setUserAuthenticationRequired(true)
                .setUserAuthenticationParameters(0, KeyProperties.AUTH_BIOMETRIC_STRONG)
                .setInvalidatedByBiometricEnrollment(true)
                .build(),
        )
        return gen.generateKey()
    }

    sealed class Opened {
        data class Pin(val pin: String) : Opened()
        object Voided : Opened()
        object Cancelled : Opened()
        data class Failed(val why: String) : Opened()
    }

    fun seal(activity: Activity, pin: String, done: (Boolean, String?) -> Unit) {
        val cipher = try {
            Cipher.getInstance(transform).apply { init(Cipher.ENCRYPT_MODE, freshKey()) }
        } catch (e: Exception) {
            done(false, e.message)
            return
        }
        prompt(activity, w("BioTitle"), cipher) { ok, c, why ->
            if (!ok || c == null) {
                runCatching { store().deleteEntry(alias) }
                done(false, why)
                return@prompt
            }
            try {
                val body = c.doFinal(pin.toByteArray(Charsets.UTF_8))
                sealed.writeBytes(SealedPin(c.iv, body).bytes())
                done(true, null)
            } catch (e: Exception) {
                void()
                done(false, e.message)
            }
        }
    }

    fun open(activity: Activity, done: (Opened) -> Unit) {
        val pin = SealedPin.at(sealed) ?: run {
            void()
            return done(Opened.Voided)
        }
        val cipher = try {
            val key = store().getKey(alias, null) as? SecretKey ?: run {
                void()
                return done(Opened.Voided)
            }
            Cipher.getInstance(transform).apply { init(Cipher.DECRYPT_MODE, key, GCMParameterSpec(128, pin.iv)) }
        } catch (e: KeyPermanentlyInvalidatedException) {
            void()
            return done(Opened.Voided)
        } catch (e: Exception) {
            return done(Opened.Failed(e.message ?: e.toString()))
        }
        prompt(activity, w("BioUnlock"), cipher) { ok, c, why ->
            if (!ok || c == null) return@prompt done(if (why == null) Opened.Cancelled else Opened.Failed(why))
            try {
                done(Opened.Pin(String(c.doFinal(pin.body), Charsets.UTF_8)))
            } catch (e: Exception) {
                void()
                done(Opened.Voided)
            }
        }
    }

    private fun prompt(activity: Activity, title: String, cipher: Cipher, done: (Boolean, Cipher?, String?) -> Unit) {
        val run = activity.mainExecutor
        val p = BiometricPrompt.Builder(activity)
            .setTitle(title)
            .setAllowedAuthenticators(BiometricManager.Authenticators.BIOMETRIC_STRONG)
            .setNegativeButton(w("BioUsePasscode"), run) { _, _ -> done(false, null, null) }
            .build()
        p.authenticate(BiometricPrompt.CryptoObject(cipher), CancellationSignal(), run, object : BiometricPrompt.AuthenticationCallback() {
            override fun onAuthenticationSucceeded(result: BiometricPrompt.AuthenticationResult) {
                done(true, result.cryptoObject?.cipher, null)
            }

            override fun onAuthenticationError(errorCode: Int, errString: CharSequence) {
                val cancelled = errorCode == BiometricPrompt.BIOMETRIC_ERROR_USER_CANCELED || errorCode == BiometricPrompt.BIOMETRIC_ERROR_CANCELED
                done(false, null, if (cancelled) null else errString.toString())
            }
        })
    }
}
