package com.kaptonia.zikaron.app

import android.Manifest
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Bundle
import android.view.KeyEvent
import android.view.MotionEvent
import android.view.View
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.key
import androidx.compose.ui.platform.LocalConfiguration
import androidx.core.content.IntentCompat

private const val SHOTS = 50

const val ACT_PHOTO = "com.kaptonia.zikaron.app.PHOTO"

const val ACT_NEW = "com.kaptonia.zikaron.app.NEW"

const val ACT_SCAN = "com.kaptonia.zikaron.app.SCAN"

class MainActivity : ComponentActivity() {
    private val host: Host get() = (application as ZikaronApp).host

    private val openDoc = registerForActivityResult(ActivityResultContracts.OpenDocument()) { host.files.answered(listOfNotNull(it)) }

    private val createDoc = registerForActivityResult(SaveAs()) { host.files.answered(listOfNotNull(it)) }

    private val openMany = registerForActivityResult(ActivityResultContracts.OpenMultipleDocuments()) { host.files.answered(it) }

    private val openPhotos = registerForActivityResult(ActivityResultContracts.PickMultipleVisualMedia(SHOTS)) { host.files.answered(it) }

    private val openTree = registerForActivityResult(ActivityResultContracts.OpenDocumentTree()) { host.files.answered(listOfNotNull(it)) }

    private val openPhoto = registerForActivityResult(ActivityResultContracts.PickVisualMedia()) { host.files.answered(listOfNotNull(it)) }

    private var cameraDone: ((Boolean) -> Unit)? = null

    private var notifyDone: ((Boolean) -> Unit)? = null

    private val notifyAsk = registerForActivityResult(ActivityResultContracts.RequestPermission()) { ok ->
        val done = notifyDone
        notifyDone = null
        done?.invoke(ok)
    }

    private val cameraAsk = registerForActivityResult(ActivityResultContracts.RequestPermission()) { ok ->
        val done = cameraDone
        cameraDone = null
        done?.invoke(ok)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        window.decorView.importantForAutofill = View.IMPORTANT_FOR_AUTOFILL_NO_EXCLUDE_DESCENDANTS
        host.start()
        host.activity = this
        if (savedInstanceState == null && (intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY) == 0) take(intent)
        setContent {
            val v = host.ui.vault
            LocalConfiguration.current
            speak(v?.optString("lang") ?: Words.lang)
            ZikaronTheme(v?.optString("look") ?: "", v?.optString("lang") ?: Words.lang) {
                CompositionLocalProvider(LocalHost provides host) { key(v?.optString("lang") ?: Words.lang) { Root(host, this) } }
            }
        }
    }

    private fun speak(lang: String) {
        val at = java.util.Locale.forLanguageTag(if (lang == "en") "en" else "zh-CN")
        val now = resources.configuration
        if (now.locales[0] == at) return
        @Suppress("DEPRECATION")
        resources.updateConfiguration(android.content.res.Configuration(now).apply { setLocale(at) }, resources.displayMetrics)
    }

    override fun onDestroy() {
        if (host.activity === this) host.activity = null
        super.onDestroy()
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        take(intent)
    }

    override fun onStop() {
        super.onStop()
        host.shown = false
    }

    override fun onStart() {
        super.onStart()
        host.shown = true
        host.foreground()
        if (host.ui.cap.camera == "denied" && cameraAllowed()) host.ui.cap.camera = "live"
        if (host.ui.scan.on == "denied" && cameraAllowed()) host.ui.scan.on = "live"
        host.notices()
        Install.back(this, host)
    }

    override fun dispatchTouchEvent(ev: MotionEvent): Boolean {
        if (ev.actionMasked == MotionEvent.ACTION_DOWN) host.touch()
        return super.dispatchTouchEvent(ev)
    }

    override fun dispatchKeyEvent(event: KeyEvent): Boolean {
        if (event.action == KeyEvent.ACTION_DOWN) host.touch()
        return super.dispatchKeyEvent(event)
    }

    private fun take(i: Intent) {
        i.getStringExtra(Watch.REMIND)?.let { host.remind(it) }
        when (i.action) {
            ACT_SCAN -> host.arrive("scan")
            ACT_PHOTO -> host.arrive("photo")
            ACT_NEW -> host.arrive("new")
            Intent.ACTION_SEND, Intent.ACTION_SEND_MULTIPLE -> {
                val one = if (i.action == Intent.ACTION_SEND) IntentCompat.getParcelableExtra(i, Intent.EXTRA_STREAM, Uri::class.java) else null
                val many = if (i.action == Intent.ACTION_SEND_MULTIPLE) IntentCompat.getParcelableArrayListExtra(i, Intent.EXTRA_STREAM, Uri::class.java) else null
                host.shared((listOfNotNull(one) + many.orEmpty()).filter { it.scheme == "content" })
            }
        }
        setIntent(Intent(this, MainActivity::class.java))
    }

    fun pick(kind: String = "pick", done: (Picked?) -> Unit) {
        host.files.waiting("pick") { got -> got.firstOrNull()?.let { host.files.one(it, kind, done) } }
        openDoc.launch(arrayOf("*/*"))
    }

    fun pickFolder(kind: String = "pick", done: (Picked?) -> Unit) {
        host.files.waiting("folder") { got -> got.firstOrNull()?.let { host.files.folder(it, kind, done) } }
        openTree.launch(null)
    }

    fun pickMany(done: (List<Uri>) -> Unit) {
        host.files.waiting("many", done)
        openMany.launch(arrayOf("*/*"))
    }

    fun pickPhotos(done: (List<Uri>) -> Unit) {
        host.files.waiting("photos", done)
        openPhotos.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
    }

    fun pickPhoto(done: (Uri?) -> Unit) {
        host.files.waiting("photo") { done(it.firstOrNull()) }
        openPhoto.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
    }

    fun pickTree(done: (Uri?) -> Unit) {
        host.files.waiting("tree") { done(it.firstOrNull()) }
        openTree.launch(null)
    }

    fun place(name: String, what: String, done: (Uri?) -> Unit) {
        host.files.waiting(what) { done(it.firstOrNull()) }
        createDoc.launch(name)
    }

    fun pasted(): String? = getSystemService(ClipboardManager::class.java).primaryClip?.takeIf { it.itemCount > 0 }?.getItemAt(0)?.coerceToText(this)?.toString()?.trim()

    fun copy(text: String) {
        getSystemService(ClipboardManager::class.java).setPrimaryClip(ClipData.newPlainText("Zikaron", text))
        host.ui.say(w("SaidCopied"))
    }

    fun cameraAllowed(): Boolean = checkSelfPermission(Manifest.permission.CAMERA) == PackageManager.PERMISSION_GRANTED

    fun askCamera(done: (Boolean) -> Unit) {
        if (cameraAllowed()) return done(true)
        cameraDone = done
        cameraAsk.launch(Manifest.permission.CAMERA)
    }

    fun askNotify(done: (Boolean) -> Unit) {
        if (Watch.allowed(this)) return done(true)
        val ask = android.os.Build.VERSION.SDK_INT >= 33 && checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED && !host.kept.getBoolean("notifyAsked", false)
        if (!ask) return done(false)
        host.kept.edit().putBoolean("notifyAsked", true).apply()
        notifyDone = { ok -> done(ok && Watch.allowed(this)) }
        notifyAsk.launch(Manifest.permission.POST_NOTIFICATIONS)
    }

    fun notifySettings() = startActivity(Intent(android.provider.Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(android.provider.Settings.EXTRA_APP_PACKAGE, packageName))

    fun appSettings() = startActivity(Intent(android.provider.Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", packageName, null)))
}
