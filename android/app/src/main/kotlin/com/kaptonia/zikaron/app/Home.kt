package com.kaptonia.zikaron.app

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Button
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.json.JSONObject

fun kindIcon(type: String, original: JSONObject?): ImageVector = when (type) {
    "genesis" -> Sym2.book
    "grant" -> Sym2.approvalDelegation
    "revoke" -> Sym.block
    "retract" -> Sym.delete
    "note" -> Sym2.editNote
    "persona" -> Sym2.badge
    "transfer", "leave", "adopt", "upgrade" -> Sym.key
    "history" -> when (original?.optString("kind")) {
        "folder" -> Sym2.folder
        "image" -> Sym.image
        "audio" -> Sym2.musicNote
        "video" -> Sym2.movie
        "pdf" -> Sym2.pictureAsPdf
        else -> Sym.description
    }
    else -> Sym.description
}

class RowFace(val title: String, val sub: String)

fun rowFace(name: String, tag: String, no: String = "", vararg more: String?): RowFace {
    val bare = name.isBlank()
    return RowFace(if (bare) tag else name, (listOf(no, if (bare) "" else tag) + more).filter { !it.isNullOrEmpty() }.joinToString(" · "))
}

@Composable
fun EntryRow(name: String, more: JSONObject?, gone: Boolean, no: String = "", tile: Boolean = false, onClick: () -> Unit) {
    val type = more?.optString("type").orEmpty()
    val st = more?.obj("state")
    val face = rowFace(name, more?.optString("tag").orEmpty(), no, more?.text("when"))
    Li(
        face.title, face.sub, struck = gone, mid = true, onClick = onClick,
        tall = tile,
        lead = { if (tile) rowLead(more) else Icon(kindIcon(type, more?.obj("original")), contentDescription = null, tint = MaterialTheme.colorScheme.onSurfaceVariant) },
        tr = if (st == null || st.optBoolean("quiet")) null else ({ StateWord(st) }),
    )
}

fun openEntry(host: Host, id: String, more: JSONObject?) = host.go(Place(when (more?.optString("type")) { "history" -> "work"; "grant" -> "grant"; else -> "entry" }, id))

@Composable
fun HomePage(host: Host) {
    val ui = host.ui
    val s = ui.snap("home")
    val seat = ui.shell?.obj("seat")
    val book = seat?.optBoolean("book") == true
    val author = ui.role != "grantee"
    val status = ui.shell?.obj("status")
    Shell(
        w("NavHome"), quiet(status?.optString("word").orEmpty()), root = true,
        actions = {
            IconButton(onClick = { host.activity?.let { startScan(host, it) } }) { Icon(Sym.qrCodeScanner, contentDescription = w("ScanWord")) }
            Bell(host)
        },
        fab = if (author && book) Fab(Sym2.photoCamera, w("PhotoRecord")) { host.openCamera() } else null,
        refresh = { host.refreshAll() },
    ) {
        item { Banner(host) }
        if (author) author(host, s, seat) else grantee(host, s)
    }
}

private fun LazyListScope.author(host: Host, s: JSONObject?, seat: JSONObject?) {
    val shown = s?.obj("shown")
    val bad = s?.obj("readBad")
    val more = s?.obj("more")
    val ro = host.ui.shell?.has("banner") == true
    when {
        shown == null -> item { LoadingBox() }
        seat?.optBoolean("key") != true -> item { EmptyBox(bare(w("U4NeedKeyWhat")), Sym.key, key = w("U4GoKeys")) { host.wizardAt(2) } }
        seat.optBoolean("book") != true -> item { EmptyBox(bare(w("U4NeedLedgerWhat")), Sym2.book, key = if (ro) null else w("WizGenesisTitle")) { host.wizardAt(4) } }
        else -> {
            val pending = shown.obj("pending") ?: JSONObject()
            if (pending.optString("kind") == "reading" && bad == null) return item { LoadingBox(w("LedgerReading")) }
            item { Pending(host, pending, bad != null) }
            item { Li(w("V2NewAnchor"), icon = Sym2.noteAdd, chev = true, onClick = { host.ui.lift("newfrom") }) }
            item {
                Gap(8)
                val ledger = shown.obj("ledger")
                val works = shown.obj("works")
                val due = shown.obj("due")
                KvRow(w("WbAudit"), if (unfetched(host.ui)) w("U3AuditChipNever") else ledgerWord(ledger), icon = Sym.chevronRight, red = ledger?.optString("kind") == "bad" && !unfetched(host.ui), onClick = { host.go(Place("ledger")) })
                KvRow(w("NavWorksView"), if (bad != null) w("WbNotRead") else Words.fill("CleanCount", works?.optString("figure").orEmpty()), icon = Sym.chevronRight, onClick = { host.tab("works") })
                val n = due?.optString("figure").orEmpty()
                if (bad == null && (n.toIntOrNull() ?: 0) > 0) KvRow(w("WbExpiring"), Words.fill("GrantsDue", n), icon = Sym.chevronRight, onClick = { host.tab("grants") })
            }
            item { Sh(w("U4Recent"), w("NavMore")) { host.go(Place("ledger")) } }
            if (bad != null) item { EmptyBox(w("WbNotRead"), Sym2.syncProblem, key = w("U3Retry"), tonal = true) { host.act("ReadLedger") } }
            else items(shown.arr("recent").objects().take(5), key = { it.optString("id") }) { r ->
                val id = r.optString("id")
                EntryRow(r.optString("summary"), more?.obj(id), r.optBoolean("gone"), tile = true) { openEntry(host, id, more?.obj(id)) }
            }
        }
    }
}

fun unfetched(ui: Ui): Boolean = ui.shell?.obj("banner")?.optString("kind") == "unfetched"

private fun ledgerWord(l: JSONObject?): String = when (l?.optString("kind")) {
    "ok" -> w("V2Normal")
    "bad" -> w("V2Abnormal")
    null, "", "todo" -> w("U3AuditChipNever")
    else -> l.optString("figure").ifEmpty { w("U3AuditChipNever") }
}

@Composable
private fun Pending(host: Host, p: JSONObject, unread: Boolean) {
    val c = MaterialTheme.colorScheme
    val may = host.ui.shell?.obj("maySend")?.optBoolean("ok") == true
    val kind = if (unread) "unread" else p.optString("kind")
    val n = "${p.optInt("n")}"
    val wide = when (kind) {
        "can", "sent" -> null
        "unread" -> w("GapUnanchoredRead")
        "left" -> Words.fill("GapUnanchored", n)
        else -> w("SendAllDone")
    }
    val go: (() -> Unit)? = when (kind) {
        "can" -> if (may) ({ host.sendAll() }) else null
        "left" -> ({ host.ui.lists.kind = "open"; host.go(Place("ledger")) })
        else -> null
    }
    Row(Modifier.fillMaxWidth().let { if (go != null) it.clickable(onClick = go) else it }.padding(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 20.dp), verticalAlignment = Alignment.CenterVertically) {
        Column(Modifier.weight(1f)) {
            Text(w("ItemUnanchored"), fontSize = 14.sp, lineHeight = 20.sp, color = c.onSurfaceVariant)
            if (wide != null) Text(wide, fontSize = 24.sp, lineHeight = 32.sp) else FigureText(n, w("UnitEntries"))
        }
        when {
            kind == "can" && may -> FilledTonalButton(onClick = { host.sendAll() }) { Text(w("U3SendAll")) }
            kind == "sent" -> Row(verticalAlignment = Alignment.CenterVertically) {
                if (host.ui.shell?.optBoolean("noNodes") != true) Spin(16)
                Text(w("LampSubmitted"), fontSize = 14.sp, lineHeight = 20.sp, color = c.onSurfaceVariant, modifier = Modifier.padding(start = 6.dp))
            }
            kind == "left" -> Icon(Sym.chevronRight, contentDescription = null, tint = c.onSurfaceVariant)
        }
    }
}

private fun LazyListScope.grantee(host: Host, s: JSONObject?) {
    val shown = s?.obj("shown") ?: return item { LoadingBox() }
    val lately = s.obj("lately")
    val none = lately?.optBoolean("none") == true
    item {
        Sh(w("WbCheckTitle"))
        CheckHere(host)
        Li(w("CheckKitIn"), icon = Sym2.folderZip, wrap = true, chev = true, onClick = { host.activity?.pick { p -> if (p != null) { if (p.name.endsWith(".zkgrant", ignoreCase = true)) host.checkGrantFile(p) else host.checkKit(p) } } })
        Sh(w("NavMyGrantsView"))
        val need = shown.obj("need")
        val live = shown.obj("live")
        KvRow(w("WbVault"), when (val n = need?.optString("figure")?.toIntOrNull()) { null -> if (none) w("Nothing") else w("WbNotRead"); 0 -> w("Nothing"); else -> Words.fill("GrantsNeed", "$n") }, red = need?.optString("shade") == "bad", icon = Sym.chevronRight, onClick = { host.tab("held") })
        KvRow(w("U4HeldLive"), listOf(live?.optString("figure").orEmpty().let { n -> if (n.toIntOrNull() == null) n else Words.fill("GrantsNeed", n) }, if (none) "" else live?.optString("sub").orEmpty()).filter { it.isNotEmpty() }.joinToString(" · "), icon = Sym.chevronRight, onClick = { host.tab("held") })
        lately?.obj("file")?.let { KvRow(w("PageDelivery"), it.optString("said"), red = it.optBoolean("bad")) }
        Sh(w("U4Recent"))
    }
    val rows = lately?.arr("rows")?.objects().orEmpty()
    if (rows.isEmpty()) item { EmptyBox(w("U4RecentNone")) }
    else items(rows) { r -> Li(r.optString("said"), wrap = true, icon = recentIcon(r.optString("kind")), chev = true, onClick = { recentGo(host, r) }) }
}

private fun recentIcon(kind: String) = when (kind) {
    "revoked" -> Sym.block
    "handed" -> Sym.key
    "kit" -> Sym2.folderZip
    "wait" -> Sym.schedule
    else -> Sym2.verified
}

private fun recentGo(host: Host, r: JSONObject) = when (val go = r.optString("go")) {
    "held" -> r.text("held").orEmpty().let { id -> if (id.isEmpty()) host.tab("held") else host.go(Place("heldone", id)) }
    "queue" -> host.go(Place("relicensed"))
    else -> {
        host.ui.check.tab = go
        host.tab("verify")
    }
}

@Composable
private fun CheckHere(host: Host) {
    val c = host.ui.check
    val go = {
        host.codeTyped(c.home) {
            c.home = ""
            host.checkGrant("code" to c.code)
        }
    }
    FormCol {
        Field(w("WbCheckHint"), c.home, { c.home = it }, rows = 2, mono = c.home.isNotEmpty(), tail = {
            if (c.home.isEmpty()) IconButton(onClick = { host.activity?.pasted()?.let { c.home = it } }) { Icon(Sym.contentPaste, contentDescription = w("MenuPaste"), tint = MaterialTheme.colorScheme.onSurfaceVariant) }
            else IconButton(onClick = { c.home = "" }) { Icon(Sym.close, contentDescription = w("PickClear"), tint = MaterialTheme.colorScheme.onSurfaceVariant) }
        })
    }
    Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp), horizontalArrangement = Arrangement.End) { Button(onClick = go, enabled = c.home.isNotBlank()) { Text(w("DoCheck")) } }
}
