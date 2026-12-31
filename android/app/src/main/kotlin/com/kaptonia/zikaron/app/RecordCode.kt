package com.kaptonia.zikaron.app

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.RectF
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import java.io.File
import org.json.JSONObject

private val INK = Color(0xFF1A1C20)
private val DIM_INK = Color(0xFF44474E)

fun Host.readCode(code: String) = run { e ->
    val got = JSONObject(e.readCode(code))
    main.post { if (got.optString("kind") == "record") go(Place("reccode")) else ui.say(got.optString("said"), bad = true) }
}

private fun stateIcon(kind: String) = when (kind) {
    "ok" -> Sym.check
    "none" -> Sym.schedule
    "nonode", "unread" -> Sym.cloudOff
    "bad" -> Sym.error
    else -> Sym.info
}

@Composable
fun CmpRow(cmp: JSONObject?, pick: (() -> Unit)?) {
    if (cmp == null) return Li(w("GrantNoOriginal"), icon = Sym.attachFile, chev = pick != null, onClick = pick)
    val kind = cmp.optString("kind")
    Li(
        cmp.text("name").orEmpty().ifEmpty { w("CompareOriginal") }, cmp.optString("said"), swrap = true, mid = true, subRed = kind == "no", onClick = pick, chev = pick != null && kind != "reading",
        lead = { if (kind == "reading") Spin(24) else Icon(if (kind == "ok") Sym.checkCircle else Sym.error, contentDescription = null, tint = if (kind == "no") MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.onSurfaceVariant) },
    )
}

@Composable
fun RecordCodePage(host: Host, act: MainActivity) {
    val ui = host.ui
    val r = ui.snap("code")?.obj("shown")
    val st = r?.obj("state")
    val kind = st?.optString("kind").orEmpty()
    val off = kind == "bad" || kind == "gap"
    val run = r?.obj("cmp")?.optString("kind") == "reading"
    val again = { host.run { e -> e.checkCode() } }
    fun compare(p: Picked?) {
        if (p != null) host.run { e -> e.compare(p.file.path) }
    }
    Shell(w("V2TabVerifyWork"), refresh = if (kind == "ok") again else null, foot = if (r == null || off) null else ({
        FootBar {
            Second(w("FromAlbum"), enabled = !run) { act.pickPhoto { uri -> if (uri != null) host.files.one(uri) { compare(it) } } }
            Main(if (run) w("U3Hashing") else w("CompareOriginal"), busy = run) { act.pick { compare(it) } }
        }
    })) {
        if (r == null || st == null) return@Shell item { LoadingBox() }
        item {
            ResHead(if (kind == "reading") null else stateIcon(kind), st.optString("title"), st.optString("sub"), bad = kind == "bad")
            when (kind) {
                "none", "unread" -> Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.Center) { SmallKey(w("U4ReviewAll")) { again() } }
                "nonode" -> Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.Center) { SmallKey(w("CheckGoSettings")) { host.go(Place("net")) } }
                "gap" -> Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.Center) { SmallKey(w("PickKit")) { act.pick { p -> if (p != null) host.checkKit(p) } } }
            }
            Gap(8)
        }
        item {
            val full = r.text("full")
            Li(r.optString("name"), icon = Sym2.libraryBooks, wrap = true, chev = full != null, onClick = if (full == null) null else ({ ui.ask("recname", full) }))
            val label = r.text("label")
            KvRow(w("IdSeatAuthor"), label ?: shortHex(r.optString("who")), sub = if (label != null) shortHex(r.optString("who")) else "", stack = false)
            val sign = r.obj("sign")
            KvRow(w("StageSign"), sign?.optString("said").orEmpty(), red = sign?.optString("kind") == "bad")
            r.text("raw")?.let { FoldRow(w("U3RawError")) { KvRow(w("U3NoEstimateWhy"), it, stack = true, mono = true) } }
        }
        if (!off) item {
            Sh(upper(w("CodeTheOriginal")))
            CmpRow(r.obj("cmp"), null)
        }
        item {
            Sh(w("RecordActs"))
            val mine = r.text("mine")
            val who = r.optString("who")
            if (mine != null) Li(w("CodeOpenMine"), icon = Sym2.libraryBooks, chev = true, onClick = { host.go(Place("work", mine)) })
            else {
                Li(w("V2TabOthers"), icon = Sym2.book, chev = true, onClick = { host.others(who) })
                if (r.optBoolean("named") && !r.optBoolean("kept")) Li(w("U3RememberAddr"), icon = Sym.contacts, onClick = { host.act("RememberAddress", "address" to who) })
            }
            FoldRow(w("SetEvidence")) {
                r.text("content")?.let { Long(w("ContentHash"), it) }
                Long(w("DetailPick"), r.optString("id"))
                KvRow(w("V2RecordNo"), r.optString("no"))
                Long(upper(w("RecorderAddress")), r.optString("who"))
                r.text("book")?.let { KvRow(upper(w("CodeHasBook")), it) }
                r.obj("for")?.let { f ->
                    f.text("app")?.let { KvRow(w("ForApp"), it) }
                    f.text("ref")?.let { KvRow(w("ForRef"), it) }
                    f.text("seat")?.let { KvRow(w("ForSeatName"), it) }
                    f.text("identity")?.let { Long(w("ForWho"), it) }
                }
                if (r.optInt("handovers") > 0) KvRow(w("KeyMoved"), Words.fill("KeyMovedTimes", "${r.optInt("handovers")}"))
                r.text("network")?.let { KvRow(w("SetChain"), it) }
            }
            Gap(8)
            Column(Modifier.padding(horizontal = 12.dp)) { KeySay(w("CodeNotLater")) }
        }
    }
}

@Composable
fun Long(k: String, v: String, sub: String = "") = KvRow(k, v, copy = v, stack = true, mono = true, sub = sub)

fun upper(said: String): String = said.replaceFirstChar { it.uppercaseChar() }

fun qrPicture(text: String, title: String, says: List<String>): Bitmap? {
    val rows = uniffi.zikaron_mobile.qrModules(text)
    if (rows.isEmpty()) return null
    val side = 1080
    val u = (side - 160f) / rows.size
    val pen = Paint(Paint.ANTI_ALIAS_FLAG)
    val words = (listOf(title) + says).filter { it.isNotEmpty() }
    val out = Bitmap.createBitmap(side, side + 40 + words.size * 60, Bitmap.Config.ARGB_8888)
    val c = Canvas(out)
    c.drawColor(android.graphics.Color.WHITE)
    pen.color = 0xFF1A1C20.toInt()
    val n = rows.size
    fun eye(r: Int, col: Int) = (r < 7 && (col < 7 || col >= n - 7)) || (r >= n - 7 && col < 7)
    for (r in 0 until n) for (col in 0 until n) if (rows[r][col] && !eye(r, col)) c.drawCircle(80 + (col + 0.5f) * u, 80 + (r + 0.5f) * u, u * 0.47f, pen)
    fun box(x: Float, y: Float, s: Float, round: Float, ink: Int) {
        pen.color = ink
        c.drawRoundRect(RectF(x, y, x + s * u, y + s * u), round * u, round * u, pen)
    }
    for ((r, col) in listOf(0 to 0, 0 to n - 7, n - 7 to 0)) {
        val (x, y) = 80 + col * u to 80 + r * u
        box(x, y, 7f, 2.2f, 0xFF255DC8.toInt())
        box(x + u, y + u, 5f, 1.4f, android.graphics.Color.WHITE)
        box(x + 2 * u, y + 2 * u, 3f, 0.9f, 0xFF255DC8.toInt())
    }
    pen.textAlign = Paint.Align.CENTER
    words.forEachIndexed { i, x ->
        pen.color = if (i == 0) 0xFF1A1C20.toInt() else 0xFF44474E.toInt()
        pen.textSize = if (i == 0) 40f else 30f
        while (pen.measureText(x) > side - 80 && pen.textSize > 16f) pen.textSize -= 2f
        c.drawText(x, side / 2f, side + i * 60f, pen)
    }
    return out
}

class Shown(val text: String, val name: String, val state: String, val says: List<String>, val file: String, val copy: String, val address: Boolean = false)

@Composable
fun ShowQr(host: Host, act: MainActivity, o: Shown?, none: JSONObject? = null, instead: (() -> Unit)? = null) {
    DisposableEffect(Unit) {
        val win = act.window
        val was = win.attributes.screenBrightness
        win.attributes = win.attributes.apply { screenBrightness = 1f }
        onDispose { win.attributes = win.attributes.apply { screenBrightness = was } }
    }
    fun picture(then: (File) -> Unit) {
        val at = o ?: return
        host.files.later {
            val file = File(host.files.fresh(), at.file)
            runCatching { file.outputStream().use { out -> qrPicture(at.text, at.name, at.says)?.compress(Bitmap.CompressFormat.PNG, 100, out) } }
                .onSuccess { host.main.post { then(file) } }
                .onFailure { x -> host.main.post { host.trouble(Trouble("", w("OriginalNotSaved"), w("FaultNextNonceUsed"), x.message ?: x.toString(), "")) } }
        }
    }
    Column(Modifier.fillMaxSize().background(Color.White).statusBarsPadding().navigationBarsPadding()) {
        Row(Modifier.fillMaxWidth().height(64.dp).padding(horizontal = 4.dp), verticalAlignment = Alignment.CenterVertically) {
            IconButton(onClick = { host.back() }) { Icon(Sym.arrowBack, contentDescription = w("OldDataBack"), tint = INK) }
            Text(w("ShowQr"), fontSize = 22.sp, lineHeight = 28.sp, color = INK, modifier = Modifier.weight(1f).padding(start = 4.dp))
            if (o != null) IconButton(onClick = { host.copy(o.text) }) { Icon(Sym.contentCopy, contentDescription = o.copy, tint = INK) }
        }
        if (o == null) {
            if (none == null) return@Column LoadingBox()
            return@Column EmptyBox(none.optString("said"), Sym.qrCode2, if (none.optString("why") == "long") w("CodeTooLongNext") else "", key = if (instead == null) null else w("ShareKit")) { instead?.invoke() }
        }
        Column(Modifier.weight(1f).fillMaxWidth().verticalScroll(rememberScrollState()).padding(horizontal = 16.dp), verticalArrangement = Arrangement.Center, horizontalAlignment = Alignment.CenterHorizontally) {
            Text(o.name, fontSize = 22.sp, lineHeight = 28.sp, color = INK, textAlign = TextAlign.Center, modifier = Modifier.padding(top = 12.dp))
            if (o.state.isNotEmpty()) Text(o.state, fontSize = 14.sp, lineHeight = 20.sp, color = DIM_INK, textAlign = TextAlign.Center, modifier = Modifier.padding(top = 4.dp))
            val wide = LocalConfiguration.current.screenWidthDp
            Box(Modifier.padding(vertical = 12.dp)) { QrCode(o.text, if (o.address) 280 else (wide - 24).coerceAtMost(560), name = o.name) }
            if (o.address) Text(o.text.chunked(21).joinToString("\n"), fontSize = 14.sp, lineHeight = 22.sp, fontFamily = FontFamily.Monospace, color = INK, textAlign = TextAlign.Center)
            for (x in o.says) Text(x, fontSize = 14.sp, lineHeight = 20.sp, color = DIM_INK, textAlign = TextAlign.Center, modifier = Modifier.padding(top = 8.dp))
            Spacer(Modifier.height(16.dp))
        }
        Row(Modifier.fillMaxWidth().padding(16.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Second(w("SaveImage"), icon = Sym.download) { picture { f -> host.storeFile(f) { host.ui.say(w("ImageSaved")) } } }
            Main(w("PhoneShare"), icon = Sym.share) { picture { f -> host.files.share(f, "image/png") } }
        }
    }
}

fun qrFile(name: String): String = fileName("${name.substringBeforeLast('.').ifEmpty { "record" }}-QR.png")

@Composable
fun RecordQrPage(host: Host, act: MainActivity, id: String) {
    var got by remember(id) { mutableStateOf<JSONObject?>(null) }
    LaunchedEffect(id) { host.run { e -> JSONObject(e.codeOf(id)).let { v -> host.main.post { got = v } } } }
    val v = got
    val o = v?.text("code")?.let { Shown(it, v.optString("name"), v.optString("state"), v.arr("says").texts(), qrFile(v.optString("name")), w("CopyCode")) }
    ShowQr(host, act, o, v?.takeIf { o == null }) { host.newKit(listOf(id)) }
}

@Composable
fun AddressQrPage(host: Host, act: MainActivity) {
    val ui = host.ui
    val me = meNow(ui)
    val mine = me?.text(if (ui.role == "grantee") "granteeRoot" else "authorRoot") ?: return
    ShowQr(host, act, Shown(mine, me.optString("name"), "", listOf(w(if (ui.role == "grantee") "AddressQrGrant" else "AddressQrBook")), "${w("AddressQr")}.png", w("IdDoCopy"), address = true))
}

@Composable
fun BigCode(host: Host, act: MainActivity, arg: String) {
    val (name, code) = arg.substringBefore('\n') to arg.substringAfter('\n')
    androidx.activity.compose.BackHandler { host.ui.uncover() }
    DisposableEffect(Unit) {
        val win = act.window
        val was = win.attributes.screenBrightness
        win.attributes = win.attributes.apply { screenBrightness = 1f }
        onDispose { win.attributes = win.attributes.apply { screenBrightness = was } }
    }
    Column(Modifier.fillMaxSize().background(Color.White).clickable(onClickLabel = w("ToastClose")) { host.ui.uncover() }, verticalArrangement = Arrangement.Center, horizontalAlignment = Alignment.CenterHorizontally) {
        QrCode(code, (LocalConfiguration.current.screenWidthDp - 16).coerceAtMost(600), name = name)
        Text(name, fontSize = 16.sp, lineHeight = 24.sp, color = INK, textAlign = TextAlign.Center, modifier = Modifier.padding(16.dp))
    }
}
