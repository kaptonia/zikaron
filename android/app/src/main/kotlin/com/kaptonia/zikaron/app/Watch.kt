package com.kaptonia.zikaron.app

import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.job.JobInfo
import android.app.job.JobParameters
import android.app.job.JobScheduler
import android.app.job.JobService
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.net.ConnectivityManager
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import java.io.File
import java.security.KeyStore
import java.security.SecureRandom
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec
import uniffi.zikaron_mobile.Engine
import uniffi.zikaron_mobile.MobileException

object Watch {
    private const val ALIAS = "zikaron-watch"
    private const val JOB = 7301
    private const val TRANSFORM = "AES/GCM/NoPadding"
    const val CHANNEL = "reminders"
    const val CHANNEL_HIGH = "reminders-now"
    const val REMIND = "remind"

    private fun dir(ctx: Context) = File(ctx.noBackupFilesDir, "watch").apply { mkdirs() }
    fun list(ctx: Context) = File(dir(ctx), "watch.json")
    private fun keyFile(ctx: Context) = File(dir(ctx), "watch.key")

    fun on(ctx: Context): Boolean = list(ctx).exists() && keyFile(ctx).exists() && scheduled(ctx)

    fun scheduled(ctx: Context): Boolean = ctx.getSystemService(JobScheduler::class.java).getPendingJob(JOB) != null

    fun schedule(ctx: Context) {
        val got = ctx.getSystemService(JobScheduler::class.java).schedule(
            JobInfo.Builder(JOB, ComponentName(ctx, WatchJob::class.java))
                .setPeriodic(15 * 60 * 1000L)
                .setRequiredNetworkType(JobInfo.NETWORK_TYPE_ANY)
                .setPersisted(true)
                .build(),
        )
        if (got != JobScheduler.RESULT_SUCCESS) throw IllegalStateException("the system did not take the scheduled read")
    }

    private fun store(): KeyStore = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }

    private fun wrapKey(): SecretKey {
        (store().getKey(ALIAS, null) as? SecretKey)?.let { return it }
        val gen = KeyGenerator.getInstance(KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore")
        gen.init(
            KeyGenParameterSpec.Builder(ALIAS, KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT)
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .setKeySize(256)
                .build(),
        )
        return gen.generateKey()
    }

    fun key(ctx: Context): ByteArray? {
        val f = keyFile(ctx)
        if (!f.exists()) return null
        return runCatching {
            val b = f.readBytes()
            val k = store().getKey(ALIAS, null) as? SecretKey ?: return null
            val c = Cipher.getInstance(TRANSFORM)
            c.init(Cipher.DECRYPT_MODE, k, GCMParameterSpec(128, b.copyOfRange(0, 12)))
            c.doFinal(b.copyOfRange(12, b.size))
        }.getOrNull()
    }

    fun turnOn(ctx: Context, e: Engine): String? {
        val raw = ByteArray(32).also { SecureRandom().nextBytes(it) }
        val err = runCatching {
            val c = Cipher.getInstance(TRANSFORM)
            c.init(Cipher.ENCRYPT_MODE, wrapKey())
            keyFile(ctx).writeBytes(c.iv + c.doFinal(raw))
            schedule(ctx)
            e.watch(list(ctx).path, raw)
        }.exceptionOrNull() ?: return null
        turnOff(ctx, e)
        return when (err) {
            is MobileException.Refused -> err.said
            else -> err.message ?: err.toString()
        }
    }

    fun resume(ctx: Context, e: Engine) {
        val raw = key(ctx) ?: return
        val err = runCatching {
            if (!scheduled(ctx)) schedule(ctx)
            e.watch(list(ctx).path, raw)
        }.exceptionOrNull() ?: return
        turnOff(ctx, e)
        throw err
    }

    fun turnOff(ctx: Context, e: Engine?) {
        runCatching { e?.watch(list(ctx).path, null) }
        list(ctx).delete()
        File(list(ctx).path.removeSuffix(".json") + ".next").delete()
        keyFile(ctx).delete()
        runCatching { store().deleteEntry(ALIAS) }
        ctx.getSystemService(JobScheduler::class.java).cancel(JOB)
    }

    fun allowed(ctx: Context): Boolean {
        val asked = android.os.Build.VERSION.SDK_INT >= 33 && ctx.checkSelfPermission(android.Manifest.permission.POST_NOTIFICATIONS) != android.content.pm.PackageManager.PERMISSION_GRANTED
        return !asked && ctx.getSystemService(NotificationManager::class.java).areNotificationsEnabled()
    }

    fun post(ctx: Context, id: String, title: String, body: String, go: String): String? {
        val nm = ctx.getSystemService(NotificationManager::class.java)
        nm.createNotificationChannel(NotificationChannel(CHANNEL_HIGH, "Zikaron", NotificationManager.IMPORTANCE_HIGH))
        if (!allowed(ctx)) return "E_APP_NOTIFY · notifications are not allowed"
        val open = Intent(ctx, MainActivity::class.java).putExtra(REMIND, go).addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP)
        val n = android.app.Notification.Builder(ctx, CHANNEL_HIGH).setSmallIcon(R.mipmap.ic_launcher_foreground).setContentTitle(title).setContentText(body).setAutoCancel(true)
            .setContentIntent(PendingIntent.getActivity(ctx, id.hashCode(), open, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT)).build()
        nm.notify(id.hashCode(), n)
        return null
    }

    fun proxy(ctx: Context) {
        val p = ctx.getSystemService(ConnectivityManager::class.java).defaultProxy
        if (p == null) {
            uniffi.zikaron_mobile.setProxy("", 0u, emptyList(), null)
        } else {
            val pac = p.pacFileUrl?.toString()?.takeIf { it.isNotEmpty() && it != "about:blank" }
            uniffi.zikaron_mobile.setProxy(p.host ?: "", p.port.coerceIn(0, 65535).toUShort(), p.exclusionList?.toList() ?: emptyList(), pac)
        }
    }
}

class WatchJob : JobService() {
    override fun onStartJob(params: JobParameters): Boolean {
        val ctx = applicationContext
        val host = (application as ZikaronApp).host
        if (host.awake()) return false
        val key = Watch.key(ctx)
        if (key == null) {
            Watch.turnOff(ctx, null)
            return false
        }
        if (!Watch.list(ctx).exists()) return false
        Thread {
            runCatching {
                Watch.proxy(ctx)
                val got = uniffi.zikaron_mobile.watchRound(Watch.list(ctx).path, key, System.currentTimeMillis().toULong())
                val shown = got.filter { n -> Watch.post(ctx, n.id, n.title, n.body, n.go) == null }.map { it.id }
                if (shown.isNotEmpty()) uniffi.zikaron_mobile.watchPosted(Watch.list(ctx).path, key, shown)
            }
            jobFinished(params, false)
        }.start()
        return true
    }

    override fun onStopJob(params: JobParameters): Boolean = true
}
