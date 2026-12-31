package com.kaptonia.zikaron.app

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.draw.scale
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.json.JSONArray
import org.json.JSONObject

const val RECORD = "record"

@Composable
fun NewFromSheet(host: Host, act: MainActivity) {
    val ui = host.ui
    Sheet({ ui.drop() }, w("V2NewAnchor")) {
        Li(w("FromAlbum"), icon = Sym.photoLibrary, chev = true, onClick = { takeFrom(host, act, "photo") })
        Li(w("PickFile"), icon = Sym2.fileOpen, chev = true, onClick = { takeFrom(host, act, "file") })
        Li(w("FolderPick"), icon = Sym.folderOpen, chev = true, onClick = { takeFrom(host, act, "folder") })
    }
}

private fun takeFrom(host: Host, act: MainActivity, how: String) {
    val lift = { host.ui.lift("newwork"); host.look() }
    when (how) {
        "photo" -> act.pickPhotos { if (it.isNotEmpty()) { host.files.keepAll(it, "album"); lift() } }
        "file" -> act.pickMany { if (it.isNotEmpty()) { host.files.keepAll(it, "file"); lift() } }
        else -> act.pickTree { if (it != null) { host.files.keepFolder(it); lift() } }
    }
}

@Composable
private fun Cover(item: JSONObject) {
    val state = item.optString("state")
    if (state == "ready") return
    Box(Modifier.fillMaxSize().background(Color.Black.copy(alpha = 0.42f)), contentAlignment = Alignment.Center) {
        when {
            state == "bad" -> Icon(Sym.error, contentDescription = null, tint = Color.White)
            item.has("part") -> Ring(item.optInt("part") / 1000f, 36, Color.White)
            else -> androidx.compose.material3.CircularProgressIndicator(Modifier.size(28.dp), strokeWidth = 3.dp, color = Color.White)
        }
    }
}

@Composable
private fun Drop(host: Host, id: Long, modifier: Modifier) {
    val name = w("KitRemove")
    Box(modifier.size(40.dp).clip(CircleShape).clickable { host.dropItem(id) }.semantics { contentDescription = name }, contentAlignment = Alignment.Center) {
        Box(Modifier.size(24.dp).background(Color.Black.copy(alpha = 0.58f), CircleShape), contentAlignment = Alignment.Center) { Icon(Sym.close, contentDescription = null, tint = Color.White, modifier = Modifier.size(16.dp)) }
    }
}

@Composable
private fun Shelf(host: Host, act: MainActivity, items: List<JSONObject>, busy: Boolean) {
    val ui = host.ui
    val live = ui.cap.camera == "live"
    val (wide, tall) = if (items.size > 2) 85.dp to 113.dp else 102.dp to 136.dp
    val c = MaterialTheme.colorScheme
    Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(horizontal = 24.dp, vertical = 4.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        for (it in items) Box(Modifier.size(wide, tall)) {
            Box(Modifier.fillMaxSize().clip(RoundedCornerShape(16.dp)).background(c.surfaceContainerHigh).clickable { host.view(it.optLong("id")) }) {
                ItemPicture(it)
                Cover(it)
            }
            if (!busy) Drop(host, it.optLong("id"), Modifier.align(Alignment.TopEnd))
        }
        Column(
            Modifier.size(wide, tall).clip(RoundedCornerShape(16.dp)).background(c.surfaceContainerHighest).clickable(enabled = !busy) { if (live) ui.drop() else takeFrom(host, act, "photo") },
            horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(8.dp, Alignment.CenterVertically),
        ) {
            Icon(if (live) Sym2.addAPhoto else Sym2.addPhotoAlternate, contentDescription = null, tint = c.onSurfaceVariant)
            Text(if (live) w("ShotAgain") else w("AddPhotos"), fontSize = 14.sp, lineHeight = 20.sp, fontWeight = FontWeight.Medium, textAlign = TextAlign.Center)
        }
    }
}

@Composable
private fun Rows(host: Host, act: MainActivity, items: List<JSONObject>, busy: Boolean) {
    var menu by remember { mutableStateOf(false) }
    for (it in items) {
        val state = it.optString("state")
        val part = it.takeIf { x -> x.has("part") }?.optInt("part")
        val said = when {
            state == "bad" -> if (it.obj("bad")?.optString("kind") == "space") w("OriginalNotSaved") else w("OsUnread")
            state == "ready" -> it.text("size") ?: w("Folder")
            part != null -> Words.fill("KeepingPart", "${part / 10}")
            else -> w("U3Hashing")
        }
        Li(
            middle(it.optString("name"), if (state == "store") 20 else 26), said, subRed = state == "bad", tall = true,
            lead = {
                if (it.optBoolean("photo")) Box(Modifier.size(56.dp).clip(RoundedCornerShape(8.dp)).background(MaterialTheme.colorScheme.surfaceContainerHigh).clickable { host.view(it.optLong("id")) }) { ItemPicture(it) }
                else Tile(kindIcon("history", it))
            },
            tr = {
                Row(verticalAlignment = Alignment.CenterVertically) {
                    if (state == "store") if (part != null) Ring(part / 1000f, 24, MaterialTheme.colorScheme.primary) else Spin(20)
                    if (!busy) IconButton(onClick = { host.dropItem(it.optLong("id")) }) { Icon(Sym.close, contentDescription = w("KitRemove"), tint = MaterialTheme.colorScheme.onSurfaceVariant) }
                }
            },
        )
    }
    Box {
        Li(if (items.isEmpty()) w("PickEither") else w("AddMore"), tall = items.isNotEmpty(), icon = Sym.add, lead = if (items.isEmpty()) null else ({ Tile(Sym.add) }), enabled = !busy, onClick = { menu = true })
        DropdownMenu(expanded = menu, onDismissRequest = { menu = false }) {
            for ((how, name, icon) in listOf(Triple("photo", w("FromAlbum"), Sym.photoLibrary), Triple("file", w("PickFile"), Sym2.fileOpen), Triple("folder", w("FolderPick"), Sym.folderOpen))) {
                DropdownMenuItem(text = { Text(name) }, leadingIcon = { Icon(icon, contentDescription = null) }, onClick = { menu = false; takeFrom(host, act, how) })
            }
        }
    }
}

@Composable
private fun ForWhom(host: Host, act: MainActivity, wrong: JSONObject?, busy: Boolean) {
    val cap = host.ui.cap
    fun set(v: () -> Unit) {
        v()
        if (cap.judged) host.look()
    }
    Column(Modifier.padding(start = 24.dp, end = 24.dp, top = 8.dp, bottom = 16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Field(w("ForApp"), cap.app, { set { cap.app = it } }, enabled = !busy, err = wrong?.text("app"))
        Field(w("ForIdentity"), cap.identity, { set { cap.identity = it.trim() } }, enabled = !busy, mono = true, err = wrong?.text("identity"), tail = {
            if (!busy) Row {
                IconButton(onClick = { act.pasted()?.let { set { cap.identity = it.trim() } } }) { Icon(Sym.contentPaste, contentDescription = w("MenuPaste"), tint = MaterialTheme.colorScheme.onSurfaceVariant) }
                IconButton(onClick = { startScan(host, act, "address") { got -> set { cap.identity = got.optString("address") } } }) { Icon(Sym.qrCodeScanner, contentDescription = w("ScanWord"), tint = MaterialTheme.colorScheme.onSurfaceVariant) }
            }
        })
        Field(w("ForRef"), cap.ref, { set { cap.ref = it } }, enabled = !busy, err = wrong?.text("ref"))
        Field(w("ForSeatName"), cap.seat, { set { cap.seat = it } }, enabled = !busy, err = wrong?.text("seat"))
    }
}

fun shortHex(x: String): String = if (x.startsWith("0x") && x.length > 14) x.take(6) + "…" + x.takeLast(4) else x

@Composable
fun NewWorkSheet(host: Host, act: MainActivity) {
    val ui = host.ui
    val cap = ui.cap
    val v = ui.shown("record")
    val items = v.arr("items").objects()
    val busy = v.optBoolean("busy") || ui.busy(RECORD)
    val storing = v.optBoolean("storing")
    val live = cap.camera == "live"
    val gate = v.obj("gate")
    val wrong = v.obj("for")
    val bad = items.firstOrNull { it.optString("state") == "bad" }
    val stop = v.text("stop")
    val name = if (cap.typed) cap.name else v.optString("name")
    var who by remember { mutableStateOf(false) }
    fun cancel() {
        if (live && items.isNotEmpty()) ui.dialog = "quit" else host.endRecord()
    }
    LaunchedEffect(wrong?.length() ?: 0) { if ((wrong?.length() ?: 0) > 0) who = true }
    LaunchedEffect(items.isEmpty(), live) { if (live && items.isEmpty() && cap.shots > 0 && v.arr("written").length() == 0) ui.drop() }
    Sheet(
        { if (live) ui.drop() else host.endRecord() }, w("V2NewAnchor"), if (items.size > 1) Words.fill("BatchChosen", "${items.size}") else "", lock = busy,
        say = when {
            gate != null -> gate.optString("why")
            items.isEmpty() -> Words.fill("GrantStillNeed", w("RecordContent"))
            else -> ""
        },
        keys = {
            Leave(w("CfBack"), enabled = !busy) { cancel() }
            when (gate?.optString("kind")) {
                "key" -> Main(w("U4GoKeys")) { host.endRecord(); host.wizardAt(2) }
                "book" -> Main(w("WizGenesisTitle")) { host.endRecord(); host.wizardAt(4) }
                else -> {
                    val key = if (busy) w("U3Recording") else if (storing) w("U3Hashing") else v.optString("key")
                    Main(key, enabled = gate == null && items.isNotEmpty() && bad == null && stop == null && (wrong?.length() ?: 0) == 0, busy = busy || storing) { host.record(items, if (cap.typed) cap.name.trim() else "") }
                }
            }
        },
    ) {
        if (items.isNotEmpty() && items.all { it.optBoolean("photo") }) Shelf(host, act, items, busy) else Rows(host, act, items, busy)
        if (stop != null) {
            Gap(16)
            Bann(w("RecordStopNext"), stop, bad = true)
        } else bad?.let { x ->
            val f = x.obj("bad") ?: return@let
            Gap(16)
            Bann(f.optString("next"), f.optString("what"), bad = true, raw = f.optString("raw"), key = w("U3Retry").takeIf { f.optString("kind") == "space" }) { items.filter { it.obj("bad")?.optString("kind") == "space" }.forEach { host.files.again(it.optLong("id")) } }
        }
        ui.troubles[RECORD]?.let {
            Gap(16)
            ErrBox(it)
        }
        FormCol(20) { Field(w("U3WorkName"), name, { cap.name = it.take(120); cap.typed = cap.name.isNotEmpty() }, enabled = !busy) }
        Gap(8)
        KvRow(w("CfCost"), v.optString("cost"))
        val filled = listOf(cap.app, cap.identity, cap.ref, cap.seat).filter { it.isNotBlank() }
        Li(w("ForTitle"), onClick = { who = !who }, tr = {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Box(Modifier.weight(1f, fill = false)) { TailText(if (filled.isEmpty()) w("U3Optional") else filled.joinToString(" · ") { shortHex(it) }) }
                Icon(if (who) Sym.expandLess else Sym.expandMore, contentDescription = null, tint = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        })
        if (who) ForWhom(host, act, wrong, busy)
        items.singleOrNull()?.takeIf { it.has("content") }?.let { one ->
            FoldRow(w("SetEvidence")) {
                KvRow(w("ContentHash"), one.optString("content"), copy = one.optString("content"), stack = true, mono = true, sub = if (one.optBoolean("photo") && one.optString("from") != "shot") w("FingerprintAsGot") else "")
                KvRow(w("U3File"), one.optString("name"), stack = true, sub = one.text("size").orEmpty())
            }
        }
        if (items.isNotEmpty()) Text(
            if (items.all { it.optBoolean("photo") }) w("ProofBefore") else w("U3RecordStays"),
            fontSize = 12.sp, lineHeight = 18.sp, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(start = 24.dp, end = 24.dp, top = 8.dp),
        )
    }
}

@Composable
fun QuitDialog(host: Host) {
    val ui = host.ui
    val n = ui.shown("record").arr("items").length()
    Tell(if (n > 1) Words.fill("DropShots", "$n") else w("DropShot"), { ui.dialog = "" }, leave = w("KeepShooting"), go = w("Discard"), red = true, onGo = {
        ui.dialog = ""
        ui.cap.camera = ""
        host.endRecord()
    })
}

@Composable
fun ShotView(host: Host, arg: String) {
    val ui = host.ui
    val items = ui.shown("record").arr("items").objects()
    val k = items.indexOfFirst { it.optLong("id").toString() == arg }.coerceAtLeast(0)
    val it = items.getOrNull(k)
    fun leave() {
        ui.uncover()
        if (ui.shown("record").arr("items").length() > 0) ui.lift("newwork")
        host.look()
    }
    BackHandler { leave() }
    if (it == null) {
        LaunchedEffect(Unit) { leave() }
        return
    }
    Column(Modifier.fillMaxSize().background(Color.Black).clickable(enabled = false) {}.safeDrawingPadding()) {
        Row(Modifier.fillMaxWidth().height(64.dp).padding(horizontal = 4.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
            IconButton(onClick = { leave() }) { Icon(Sym.arrowBack, contentDescription = w("OldDataBack"), tint = Color.White) }
            if (items.size > 1) Text("${k + 1} / ${items.size}", fontSize = 16.sp, color = Color.White)
            IconButton(onClick = {
                val next = (items - it).getOrNull(minOf(k, items.size - 2))
                host.dropItem(it.optLong("id"))
                if (next == null) ui.uncover() else ui.cover = ui.cover.dropLast(1) + Place("shot", next.optLong("id").toString())
            }) { Icon(Sym.delete, contentDescription = w("KitRemove"), tint = Color.White) }
        }
        Box(Modifier.fillMaxWidth().weight(1f), contentAlignment = Alignment.Center) { ItemPicture(it, 2048, ContentScale.Fit) }
        Column(Modifier.fillMaxWidth().padding(16.dp), horizontalAlignment = Alignment.CenterHorizontally) {
            Text(middle(it.optString("name"), 40), fontSize = 16.sp, lineHeight = 24.sp, color = Color.White)
            Text(it.text("size").orEmpty(), fontSize = 14.sp, lineHeight = 20.sp, color = Color.White.copy(alpha = 0.76f))
        }
        if (items.size > 1) Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(16.dp), horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.CenterHorizontally)) {
            for (x in items) Box(Modifier.size(48.dp, 64.dp).clip(RoundedCornerShape(8.dp)).let { m -> if (x === it) m.border(2.dp, Color.White, RoundedCornerShape(8.dp)) else m }.clickable { ui.cover = ui.cover.dropLast(1) + Place("shot", x.optLong("id").toString()) }) { ItemPicture(x) }
        }
    }
}

@Composable
fun PhotoView(host: Host, arg: String) {
    val ui = host.ui
    val (content, name, size) = arg.split('\n').let { Triple(it[0], it.getOrElse(1) { "" }, it.getOrElse(2) { "" }) }
    BackHandler { ui.uncover() }
    Column(Modifier.fillMaxSize().background(Color.Black).clickable(enabled = false) {}.safeDrawingPadding()) {
        Row(Modifier.fillMaxWidth().height(64.dp).padding(horizontal = 4.dp), verticalAlignment = Alignment.CenterVertically) {
            IconButton(onClick = { ui.uncover() }) { Icon(Sym.close, contentDescription = w("ToastClose"), tint = Color.White) }
            Column {
                Text(middle(name, 30), fontSize = 16.sp, lineHeight = 24.sp, color = Color.White)
                Text(size, fontSize = 12.sp, lineHeight = 16.sp, color = Color.White.copy(alpha = 0.75f))
            }
        }
        Box(Modifier.fillMaxWidth().weight(1f).padding(bottom = 64.dp), contentAlignment = Alignment.Center) {
            val shot = rememberShot(content, 2048)
            if (shot == null) androidx.compose.material3.CircularProgressIndicator(color = Color.White)
            else androidx.compose.foundation.Image(shot.picture.asImageBitmap(), contentDescription = name, contentScale = ContentScale.Fit, modifier = Modifier.fillMaxSize())
        }
    }
}

@Composable
fun WrittenPage(host: Host, act: MainActivity) {
    val ui = host.ui
    val v = ui.shown("record")
    val written = v.arr("written").objects()
    val c = MaterialTheme.colorScheme
    val own = written.filter { !it.optBoolean("dir") }
    val dir = written.any { it.optBoolean("dir") }
    val n = written.size
    val state = written.firstOrNull()?.obj("state")
    val kind = state?.optString("kind")
    val waits = kind == "queued"
    val offline = v.optBoolean("offline")
    fun leave() {
        host.landed(written.map { it.optString("id") })
        ui.uncover()
    }
    BackHandler { leave() }
    Column(Modifier.fillMaxSize().background(c.background).clickable(enabled = false) {}.statusBarsPadding()) {
        Column(Modifier.weight(1f).verticalScroll(rememberScrollState()).padding(horizontal = 24.dp, vertical = 12.dp), horizontalAlignment = Alignment.CenterHorizontally) {
            Box(Modifier.fillMaxWidth().height(300.dp), contentAlignment = Alignment.Center) {
                val last = written.takeLast(3)
                last.forEachIndexed { i, w ->
                    val (x, turn, zoom) = when {
                        last.size == 1 || (last.size == 3 && i == 2) -> Triple(0, 0f, 1f)
                        last.size == 2 -> if (i == 0) Triple(-46, -6f, 1f) else Triple(46, 5f, 1f)
                        else -> if (i == 0) Triple(-74, -8f, 0.94f) else Triple(74, 8f, 0.94f)
                    }
                    Box(Modifier.offset(x = x.dp).rotate(turn).scale(zoom).border(4.dp, c.background, RoundedCornerShape(24.dp)).size(204.dp, 272.dp).clip(RoundedCornerShape(24.dp)).background(c.surfaceContainerHigh), contentAlignment = Alignment.Center) {
                        if (w.optBoolean("photo")) Thumb(w.optString("content"), Modifier.fillMaxSize(), 960)
                        else Icon(kindIcon("history", w), contentDescription = null, tint = c.onSurfaceVariant, modifier = Modifier.size(56.dp))
                    }
                }
            }
            Row(Modifier.padding(top = 20.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                if (kind == "submitted" || kind == "included") Spin(22)
                Text(if (waits || kind == null) Words.fill("SaidQueued", "${v.optInt("queued")}") else state?.optString("word").orEmpty(), fontSize = 24.sp, lineHeight = 32.sp, textAlign = TextAlign.Center)
            }
            Text(if (n > 1) Words.fill("RecordsCount", "$n") else middle(written.firstOrNull()?.optString("name").orEmpty(), 40), fontSize = 14.sp, lineHeight = 20.sp, color = c.onSurfaceVariant, modifier = Modifier.padding(top = 4.dp))
            Column(Modifier.padding(top = 32.dp).width(316.dp), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(20.dp)) {
                if (ui.cap.kept) Text(if (dir) w("OriginalKeptDir") else w("OriginalKeptElsewhere"), fontSize = 16.sp, lineHeight = 24.sp, textAlign = TextAlign.Center)
                else {
                    Column(horizontalAlignment = Alignment.CenterHorizontally) {
                        Text(if (own.isNotEmpty()) w("KeepACopy") else w("KeepTheFolder"), fontSize = 16.sp, lineHeight = 24.sp, fontWeight = FontWeight.Medium)
                        Text((if (own.isNotEmpty()) w("BackupLacksOriginals") + "\n" else "") + if (n > 1) w("LostOriginals") else w("LostOriginal"), fontSize = 16.sp, lineHeight = 24.sp, textAlign = TextAlign.Center)
                    }
                    if (own.isNotEmpty()) FilledTonalButton(onClick = {
                        host.saveOriginals(own.map { it.optString("content") to it.optString("name") }) { ui.cap.kept = true }
                    }) {
                        Icon(Sym.download, contentDescription = null, modifier = Modifier.size(20.dp))
                        Text(w("OriginalSave"), modifier = Modifier.padding(start = 8.dp))
                    }
                }
            }
        }
        Column(Modifier.navigationBarsPadding()) {
            FootBar(if (waits && offline) w("OfflineCheckFirst") else "") {
                if (waits && !offline) {
                    Leave(w("WizFinish")) { leave() }
                    Main(w("U3SendAll")) { host.sendAll() }
                } else Main(w("WizFinish")) { leave() }
            }
        }
    }
}
