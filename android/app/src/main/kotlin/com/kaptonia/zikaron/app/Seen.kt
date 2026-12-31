package com.kaptonia.zikaron.app

import android.graphics.BitmapFactory
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.json.JSONObject

private const val STILL_MOST = 16_000_000L

fun stillStep(width: Int, height: Int): Int = generateSequence(1) { it * 2 }.first { n -> (width / n).toLong() * (height / n) <= STILL_MOST }

fun readQr(ctx: android.content.Context, uri: android.net.Uri): String? = runCatching {
    fun read(how: BitmapFactory.Options) = ctx.contentResolver.openInputStream(uri)?.use { BitmapFactory.decodeStream(it, null, how) }
    val size = BitmapFactory.Options().apply { inJustDecodeBounds = true }.also { read(it) }
    val bmp = read(BitmapFactory.Options().apply { inSampleSize = stillStep(size.outWidth, size.outHeight) }) ?: return@runCatching null
    readStill(bmp) ?: if (minOf(bmp.width, bmp.height) < 1200) null else readStill(android.graphics.Bitmap.createScaledBitmap(bmp, bmp.width / 2, bmp.height / 2, true))
}.getOrNull()

private val STILL = Qr.WAYS + Qr.WAYS.map { it.copy(hard = true) }

private fun readStill(bmp: android.graphics.Bitmap): String? {
    val px = IntArray(bmp.width * bmp.height)
    bmp.getPixels(px, 0, bmp.width, 0, 0, bmp.width, bmp.height)
    return Qr.planes(px, bmp.width, bmp.height, Area(0, 0, bmp.width, bmp.height))?.let { Qr.first(it, STILL) }
}

internal fun missed(host: Host, said: String) {
    val s = host.ui.scan
    s.bad = said
    s.hit = false
    s.slow = false
}

fun seenText(host: Host, text: String, camera: Boolean = false) {
    val s = host.ui.scan
    if (s.hit) return
    s.hit = true
    host.scan(text, s.want) { got ->
        if (got.optString("kind") == "no") return@scan if (s.on.isEmpty()) host.ui.say(got.optString("said"), bad = true).also { s.hit = false } else missed(host, got.optString("said"))
        if (camera) s.bad = ""
        val fill = s.fill
        host.main.postDelayed({
            s.clear()
            if (fill != null) fill(got) else goSeen(host, got)
        }, if (camera) 320 else 0)
    }
}

fun goSeen(host: Host, got: JSONObject) {
    val ui = host.ui
    when (got.optString("kind")) {
        "record" -> host.readCode(got.optString("code"))
        "grant" -> host.checkGrant("code" to got.optString("code"))
        "url" -> {
            ui.scan.url = got
            ui.lift("scanurl")
        }
        "address" -> if (got.optBoolean("mine") && ui.role == "author") host.go(Place("ledger")) else {
            ui.other.clear()
            ui.other.who = got.optString("address")
            host.readBook()
        }
        "entry" -> host.go(Place(if (got.optString("page") == "works") "work" else if (got.optString("page") == "held") "heldone" else "entry", got.optString("id")))
    }
}

@Composable
fun ScanUrlSheet(host: Host) {
    val ui = host.ui
    val u = ui.scan.url ?: return
    val busy = ui.busy(CHECK)
    val f = ui.troubles[CHECK]
    fun leave() {
        ui.troubles.remove(CHECK)
        ui.scan.url = null
        ui.drop()
    }
    Sheet({ leave() }, if (f != null) w("FetchKitFail") else if (busy) w("FetchKitRun") else w("FetchKitAsk"), keys = {
        Leave(w("CfBack")) { leave() }
        Main(if (busy) w("Fetching") else if (f != null) w("U3Retry") else w("FetchKitGo"), busy = busy) {
            host.verify("url" to u.optString("url")) { ok ->
                if (ui.sheet != "scanurl" || !ok) return@verify
                leave()
                host.go(Place("kitread"))
            }
        }
    }) {
        Column(Modifier.fillMaxWidth().padding(horizontal = 24.dp, vertical = 8.dp)) {
            Text(u.optString("host"), fontSize = 22.sp, lineHeight = 28.sp, fontWeight = FontWeight.Medium)
            Text(u.optString("url"), fontSize = 13.sp, lineHeight = 20.sp, fontFamily = FontFamily.Monospace, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(top = 4.dp))
        }
        Gap(8)
        when {
            f != null -> ErrBox(f)
            busy -> LinearProgressIndicator(Modifier.fillMaxWidth().padding(horizontal = 24.dp, vertical = 12.dp))
            else -> Text(w("FetchKitSees") + "\n" + w("FetchKitOnly"), fontSize = 14.sp, lineHeight = 20.sp, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(horizontal = 24.dp))
        }
    }
}
