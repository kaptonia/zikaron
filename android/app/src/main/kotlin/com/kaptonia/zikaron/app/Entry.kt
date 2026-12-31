package com.kaptonia.zikaron.app

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.json.JSONObject

private const val LONG_NOTE = 48

@Composable
private fun Hash(k: String, v: String, sub: String = "") = KvRow(k, v, copy = v, stack = true, mono = true, sub = sub)

private fun lineGo(host: Host, r: JSONObject): () -> Unit = { openEntry(host, r.optString("id"), r) }

@Composable
private fun Head(one: JSONObject) {
    val c = MaterialTheme.colorScheme
    val full = one.text("full")?.takeIf { one.optString("type") == "note" && (it.length > LONG_NOTE || it.contains('\n')) }
    val gone = one.optBoolean("gone")
    Column(Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, top = 12.dp)) {
        if (full != null) Selectable { Text(full, fontSize = 16.sp, lineHeight = 24.sp) }
        else Text(rowFace(one.optString("name"), one.optString("tag")).title, fontSize = 24.sp, lineHeight = 32.sp, color = if (gone) c.onSurfaceVariant else c.onSurface, textDecoration = if (gone) TextDecoration.LineThrough else null)
        Box(Modifier.padding(top = 4.dp)) { StateWord(one.obj("state"), small = false) }
    }
}

@Composable
private fun Facts(one: JSONObject) {
    one.text("why")?.let { KvRow(w("U3NoEstimateWhy"), it, stack = true, red = true) }
    one.text("first")?.let { KvRow(w("U4RecordFirstAt"), it) }
    KvRow(w("V2RecordNo"), one.optString("no"))
    one.text("queuedAt")?.let { KvRow(w("U3QueuedAt"), it) }
    one.text("with")?.let { KvRow(w("U3SendsWith"), it) }
}

@Composable
private fun Original(host: Host, one: JSONObject) {
    val o = one.obj("original") ?: return
    val content = o.text("content") ?: return
    val name = o.optString("name")
    if (o.optBoolean("dir")) return
    Sh(w("OriginalsKept"))
    if (!o.optBoolean("here")) {
        Li(w("OriginalLost"), name, icon = Sym2.brokenImage, swrap = true)
        return
    }
    val size = o.text("size").orEmpty()
    val photo = o.optBoolean("photo")
    if (!photo) Li(middle(name, 34), size, icon = kindIcon("history", o), chev = true, onClick = { host.files.openOriginal(content) })
    Li(w("OriginalSave"), if (photo) listOf(if (name != one.optString("name")) middle(name, 28) else "", size).filter { it.isNotEmpty() }.joinToString(" · ") else "", icon = Sym.download, onClick = { host.saveOriginals(listOf(content to name)) {} })
}

@Composable
private fun Details(host: Host, one: JSONObject) {
    val o = one.obj("original")
    val photo = o?.takeIf { it.optBoolean("here") && it.optBoolean("photo") }?.text("content")
    FoldRow(w("SetEvidence")) {
        one.text("content")?.let { Hash(w("ContentHash"), it) }
        Hash(w("DetailPick"), one.optString("id"))
        one.text("prev")?.let { Hash(w("EntryPrev"), it) }
        Hash(w("EntryAuthor"), one.optString("author"))
        one.text("rawType")?.let { KvRow(w("U3TypeAsWritten"), it, mono = true) }
        KvRow(w("CanonBytes"), "${one.optLong("bytes")}")
        if (photo != null) rememberShot(photo, 960)?.taken?.takeIf { it.isNotEmpty() }?.let { KvRow(w("PhotoOwnTime"), it, sub = w("PhotoOwnTimeSay")) }
        one.obj("for")?.let { f ->
            f.text("app")?.let { KvRow(w("ForApp"), it) }
            f.text("ref")?.let { KvRow(w("ForRef"), it) }
            f.text("seat")?.let { KvRow(w("ForSeatName"), it) }
            f.text("identity")?.let { Hash(w("ForWho"), it) }
        }
        for (t in one.arr("txs").objects()) Hash(Words.fill("TxOnChain", t.optString("chain")), t.optString("tx"))
    }
}

@Composable
private fun EntryFoot(host: Host, one: JSONObject) {
    val ui = host.ui
    val sends = one.optBoolean("sends")
    val no = if (sends) ui.shell?.obj("maySend")?.takeIf { !it.optBoolean("ok") }?.optString("why") else ui.shell?.obj("mayWrite")?.optString("why")
    FootBar(no.orEmpty()) {
        if (sends) Main(w("U3SendNow"), enabled = no == null) { host.openSend() }
        else Main(w("U3QueueIt"), enabled = no == null, busy = ui.busy("queue")) { host.act("QueueEntry", "id" to one.optString("id"), busy = "queue") }
    }
}

@Composable
fun EntryPage(host: Host, act: MainActivity, p: Place) {
    val ui = host.ui
    val s = ui.snap(snapOf(p.page))
    var held by remember(p.arg) { mutableStateOf<JSONObject?>(null) }
    val here = s?.text("open")?.equals(p.arg, ignoreCase = true) == true
    val now = s?.obj("one")?.takeIf { it.optString("id").equals(p.arg, ignoreCase = true) }
    if (now != null && now !== held) held = now
    val one = now ?: held.takeIf { !here }
    val work = p.page == "work"
    val foot = one != null && (one.optBoolean("sends") || one.optBoolean("queues"))
    val title = if (work) w("TagAnchor") else one?.optString("tag").orEmpty()
    val write = ui.shell?.has("mayWrite") != true
    Shell(title, foot = if (foot) ({ EntryFoot(host, one!!) }) else null, refresh = { host.refreshAll() }) {
        if (one == null) return@Shell item { if (here && s?.obj("shown")?.optBoolean("read") == true) EmptyBox(w("DetailGone"), Sym.search) else LoadingBox(w("LedgerReading")) }
        val gone = one.optBoolean("gone")
        val o = one.obj("original")
        item {
            if (!foot) Banner(host)
            val content = o?.text("content")
            if (work && content != null && o.optBoolean("here") && o.optBoolean("photo")) Thumb(content, Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 4.dp).height(240.dp).clip(RoundedCornerShape(16.dp)).clickable { ui.cover(Place("photo", listOf(content, o.optString("name"), o.text("size").orEmpty()).joinToString("\n"))) }, 960, name = w("SeeWhole"))
            Head(one)
            one.obj("goneBy")?.let { by ->
                Gap(8)
                Bann(Words.fill("DeletedBy", by.optString("no")), key = w("NavLook")) { host.go(Place("entry", by.optString("id"))) }
            }
            Sh(w("BasicInfo"))
            Facts(one)
            if (work) Original(host, one)
        }
        one.obj("target")?.let { r ->
            item {
                Sh(w("U3AnnotateWhich"))
                val face = rowFace(r.optString("name"), r.optString("tag"), r.optString("no"))
                Li(middle(face.title, 34), face.sub, icon = kindIcon(r.optString("type"), r.obj("original")), struck = r.optBoolean("gone"), chev = true, onClick = lineGo(host, r))
            }
        }
        item {
            val notes = !gone && one.optBoolean("notable")
            if (notes || (work && !gone)) Sh(w("RecordActs"))
            if (notes) Li(w("U3AnnotateGo"), icon = Sym2.editNote, chev = true, enabled = write, onClick = { host.annotate(one.optString("id")) })
            if (work && !gone) {
                val id = one.optString("id")
                val anchored = one.has("first")
                Li(w("V2GrantToOthers"), if (anchored) "" else w("V2AnchorFirstHint"), icon = Sym2.approvalDelegation, chev = true, enabled = write && anchored, onClick = { host.newGrant(o?.text("content") ?: one.optString("content"), one.optString("name")) })
                Li(w("U3UseForKit"), icon = Sym2.folderZip, chev = true, onClick = { host.newKit(listOf(id)) })
                Li(w("ShowQr"), icon = Sym.qrCode2, chev = true, onClick = { host.go(Place("recordqr", id)) })
            }
            if (work && !gone) Li(w("ProofTitle"), icon = Sym.help, chev = true, onClick = { ui.lift("proof", p.arg) })
        }
        val notes = one.arr("notes").objects()
        if (notes.isNotEmpty()) item {
            Sh(w("KindAnnotation"))
            for (x in notes) Li(middle(rowFace(x.optString("name"), x.optString("tag")).title, 40), (x.text("when") ?: x.text("queuedAt")).orEmpty(), icon = Sym2.editNote, chev = true, onClick = lineGo(host, x))
        }
        item {
            Gap(16)
            one.arr("txs").objects().lastOrNull { it.has("url") }?.let { t -> Li(w("OpenExplorer"), icon = Sym2.travelExplore, onClick = { host.openUrl(t.optString("url")) }, tr = { Icon(Sym.openInNew, contentDescription = null, tint = MaterialTheme.colorScheme.onSurfaceVariant) }) }
            Details(host, one)
            if (work && !gone && one.optString("del") != "gone") {
                val del = one.optString("del")
                Li(w("V2DeleteWork"), icon = Sym.delete, enabled = del != "no", onClick = { host.askDelete(one) })
            }
        }
    }
}

@Composable
fun DeleteDialog(host: Host) {
    val ui = host.ui
    val (id, del, name) = ui.dialogArg.split('\n').let { Triple(it[0], it.getOrElse(1) { "" }, it.getOrElse(2) { "" }) }
    Tell(w("V2DeleteTitle"), { ui.dialog = "" }, msg = middle(name, 60) + "\n" + if (del == "local") w("DeleteLocalSay") else w("DeleteChainSay"), leave = w("CfBack"), go = w("V2DeleteGo"), red = true, onGo = {
        ui.dialog = ""
        host.act("Retract", "subject" to id, "note" to "")
    })
}

@Composable
private fun Point(on: Int, text: String) {
    val c = MaterialTheme.colorScheme
    Row(Modifier.fillMaxWidth().padding(horizontal = 24.dp, vertical = 10.dp), horizontalArrangement = Arrangement.spacedBy(16.dp)) {
        Icon(if (on == 2) Sym.schedule else if (on == 1) Sym.check else Sym.close, contentDescription = null, tint = c.onSurfaceVariant)
        Text(text, fontSize = 16.sp, lineHeight = 24.sp, color = if (on == 1) c.onSurface else c.onSurfaceVariant)
    }
}

@Composable
fun ProofSheet(host: Host) {
    val ui = host.ui
    val one = ui.snap("works")?.obj("one") ?: return
    val at = one.text("first")
    Sheet({ ui.drop() }, w("ProofTitle")) {
        when {
            at != null -> Point(1, Words.fill("ProofAt", at))
            one.optBoolean("sealed") -> Point(0, w("ProofSealed"))
            one.optBoolean("memo") -> Point(2, w("ProofMemo"))
            else -> Point(2, w("ProofWaits"))
        }
        Point(1, w("ProofSigned"))
        Point(0, if (at != null) w("ProofNotTimeAt") else w("ProofNotTime"))
        Point(0, w("ProofNotWho"))
        Point(0, w("ProofNotTrue"))
    }
}
