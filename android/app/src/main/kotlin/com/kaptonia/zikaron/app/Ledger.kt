package com.kaptonia.zikaron.app

import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import org.json.JSONObject

private const val NOTE = "note"

@Composable
fun LedgerPage(host: Host) {
    val ui = host.ui
    val l = ui.lists
    val s = ui.snap("ledger")
    val shown = s?.obj("shown")
    val more = s?.obj("more")
    val book = ui.shell?.obj("seat")?.optBoolean("book") == true
    val write = ui.shell?.has("mayWrite") != true
    Shell(
        w("NavLogView"),
        actions = { if (book && write) IconButton(onClick = { host.annotate("") }) { Icon(Sym2.editNote, contentDescription = w("U3AnnotateGo")) } },
        under = if (!book) null else ({ TabsRow(listOf("all" to w("U3FilterAll"), "open" to w("LedgerUnconfirmed"), "grant" to w("KindGrant")), l.kind) { l.kind = it; host.look() } }),
        refresh = { host.refreshAll() },
    ) {
        item {
            if (book) {
                SearchBar(l.lq, w("SearchLedger"), { l.lq = it; host.look() }, tail = { RangeKey(l.lfrom, l.lto) { a, b -> l.lfrom = a; l.lto = b; host.look() } })
                DateChip(l.lfrom, l.lto) { l.lfrom = ""; l.lto = ""; host.look() }
            }
            Banner(host)
        }
        if (!book && s != null) return@Shell item { EmptyBox(w("WbRecentNone"), Sym2.book, key = if (ui.shell?.has("banner") == true) null else w("WizGenesisTitle")) { host.wizardAt(4) } }
        if (reading(host, shown, s?.obj("readBad"))) return@Shell
        if (l.kind == "all" && l.lq.isEmpty() && l.lfrom.isEmpty()) item {
            Li(w("WbAudit"), shown!!.optString("total"), chev = true, onClick = { host.go(Place("check")) }, tr = { StateWord(if (unfetched(host.ui)) json("word" to w("U3AuditChipNever")) else checkState(s.obj("audit"))) })
            if (shown.optBoolean("upgrade")) Li(w("UpPending"), swrap = true, wrap = true, tr = { SmallKey(w("Continue")) { ui.troubles.remove(SEND); ui.lift("upgrade"); host.look() } })
            if (shown.has("rootMissing") && shown.optBoolean("rootMissing") && s.obj("audit")?.optString("kind") == "done") Li(w("AuRoot"), tr = { TailText(w("U3RootUnanchored")) })
            Gap(8)
        }
        entries(host, shown!!, more)
    }
}

private fun checkState(audit: JSONObject?): JSONObject {
    val done = audit?.obj("done")
    return when {
        audit?.optString("kind") == "run" -> json("word" to w("Checking"), "run" to true)
        done != null && audit.optString("kind") == "done" -> json("word" to if (done.optBoolean("handed")) done.optString("word") else if (done.optBoolean("good")) w("V2Normal") else if (done.optBoolean("bad")) w("V2Abnormal") else done.optString("word"), "bad" to done.optBoolean("bad"))
        audit?.optString("kind") == "nonode" -> json("word" to w("NoEndpointYet"))
        else -> json("word" to if (audit?.optString("kind") == "fail") w("WbNotRead") else w("U3AuditChipNever"))
    }
}

private fun LazyListScope.entries(host: Host, shown: JSONObject, more: JSONObject?) {
    val rows = shown.arr("rows").objects()
    if (rows.isEmpty()) return item { if (shown.optBoolean("none")) EmptyBox(shown.optString("empty"), Sym2.book) else NoRow() }
    val (old, now) = rows.partition { it.optBoolean("old") }
    val row = @Composable { r: JSONObject ->
        val id = r.optString("id")
        val m = more?.obj(id)
        EntryRow(r.optString("summary"), m, r.optBoolean("gone"), r.optString("no")) { openEntry(host, id, m) }
    }
    items(now, key = { it.optString("id") }) { row(it) }
    if (old.isNotEmpty() && now.isNotEmpty()) item { Sh(w("SegOld")) }
    items(old, key = { it.optString("id") }) { row(it) }
}

@Composable
fun CheckPage(host: Host) {
    val ui = host.ui
    val a = ui.snap("ledger")?.obj("audit")
    val kind = a?.optString("kind")
    val done = a?.obj("done")
    val run = kind == "run"
    val old = run || kind == "fail"
    Shell(w("PageAudit"), refresh = { host.act("Audit") }, foot = if (kind == null || kind == "nonode") null else ({
        FootBar { Main(if (run) w("Checking") else if (done == null) w("TaskAudit") else w("UpdateRetry"), busy = run) { host.act("Audit") } }
    })) {
        if (a == null) return@Shell item { LoadingBox() }
        item {
            Banner(host)
            when (kind) {
                "nonode" -> Bann(w("NodesNoneNext"), w("NoEndpointYet"), icon = Sym.error)
                "fail" -> ErrBox(a.obj("fault")?.let(::troubleOf))
                else -> a.text("lag")?.let { Bann(it) }
            }
            val word = done?.optString("word").orEmpty()
            val at = done?.text("at").orEmpty()
            val bad = done?.optBoolean("bad") == true
            when {
                run -> ResHead(null, w("Checking"), if (done == null) "" else Words.fill("LastVerdictAt", word, at))
                done == null -> ResHead(Sym2.book, w("U3AuditChipNever"))
                old -> ResHead(if (bad) Sym.error else Sym.info, Words.fill("LastVerdict", word), at, bad)
                else -> ResHead(if (bad) Sym.error else if (done.optBoolean("good")) Sym.check else Sym.info, word, Words.fill("LastCheckAt", at), bad)
            }
        }
        if (done != null) item {
            Sh(if (old) w("LastCheckRows") else w("CheckRows"))
            for (r in done.arr("rows").objects()) {
                val go = r.text("go")
                val open = r.optBoolean("open")
                KvRow(r.optString("label"), r.text("count").orEmpty(), red = r.optBoolean("bad"), icon = if (go != null || open) Sym.chevronRight else null, onClick = when {
                    open -> ({ ui.lists.clearLedger(); ui.lists.kind = "open"; host.go(Place("ledger")) })
                    go != null -> ({ host.go(Place("entry", go)) })
                    else -> null
                })
            }
            Sh(w("CheckDetails"))
            done.text("basis")?.let { KvRow(w("AuBasis"), it, stack = true) }
            done.text("entries")?.let { KvRow(w("LedgerEntries"), it) }
            if (done.has("head") || done.has("root")) FoldRow(w("SetEvidence")) {
                done.text("head")?.let { KvRow(w("AuHead"), it, copy = it, stack = true, mono = true) }
                done.text("root")?.let { KvRow(w("AuRoot"), it, copy = it, stack = true, mono = true) }
            }
        }
    }
}

private fun aimOf(host: Host): JSONObject? = host.ui.snap("ledger")?.obj("one")?.takeIf { it.optString("id").equals(host.ui.note.aim, ignoreCase = true) }

@Composable
fun NotePage(host: Host) {
    val ui = host.ui
    val n = ui.note
    val no = ui.shell?.obj("mayWrite")?.optString("why")
    val busy = ui.busy(NOTE)
    val read = ui.snap("ledger")?.obj("shown")?.optBoolean("read") == true
    val aim = aimOf(host)
    fun go() {
        val id = n.id.trim().lowercase()
        n.blank = n.text.isBlank()
        n.wrong = if (id.isNotEmpty() && !Regex("0x[0-9a-f]{64}").matches(id)) w("FaultWhatContentShape") else ""
        if (n.blank || n.wrong.isNotEmpty()) return
        host.act("Annotate", "subject" to id.ifEmpty { n.aim }, "note" to n.text.trim(), face = NOTE) { got ->
            val f = faultOf(got) ?: run {
                if (got.optString("applied").isNotEmpty()) host.back()
                return@act
            }
            if (f.code == "SUBJECT_MISSING" || f.code == "CONTENT_SHAPE" || f.code == "NOT_A_TARGET") {
                ui.troubles.remove(NOTE)
                n.wrong = f.human
            }
        }
    }
    Shell(w("U3AnnotateTitle"), held = busy, foot = { FootBar(no.orEmpty()) { Main(w("U3AnnotateGo"), enabled = no == null && !n.blank && n.wrong.isEmpty(), busy = busy) { go() } } }) {
        item {
            FormCol {
                Field(w("AnnotateText"), n.text, { n.text = it; n.blank = false }, enabled = !busy, rows = 4, err = if (n.blank) " " else null)
                PickField(
                    w("U3AnnotateWhich"), when {
                        aim != null && n.id.isEmpty() -> rowFace(aim.optString("name"), aim.optString("tag")).let { x -> aim.optString("no") + " " + if (x.sub.isEmpty()) x.title else x.sub + " · " + middle(x.title, 26) }
                        n.aim.isEmpty() && n.id.isEmpty() && read -> w("LedgerAnnotateNone")
                        else -> ""
                    },
                    Sym.chevronRight, enabled = read && !busy, hint = if (read) w("U3AnnotatePickHint") else w("U3AnnotateNoRows"), err = n.wrong.takeIf { it.isNotEmpty() && n.id.isEmpty() },
                ) { host.go(Place("notepick")) }
            }
            Gap(16)
            FoldRow(w("U3MoreOptions"), start = n.id.isNotEmpty()) {
                FormCol(0) {
                    Field(w("U3AnnotateTyped"), n.id, { n.id = it.trim(); n.wrong = "" }, enabled = !busy, mono = true, err = n.wrong.takeIf { it.isNotEmpty() && n.id.isNotEmpty() }, tail = {
                        IconButton(onClick = { host.activity?.pasted()?.let { n.id = it; n.wrong = "" } }) { Icon(Sym.contentPaste, contentDescription = w("MenuPaste"), tint = MaterialTheme.colorScheme.onSurfaceVariant) }
                    })
                }
            }
            Gap(8)
            ErrBox(ui.troubles[NOTE])
        }
    }
}

@Composable
fun NotePickPage(host: Host) {
    val ui = host.ui
    val l = ui.lists
    val s = ui.snap("ledger")
    val more = s?.obj("more")
    Shell(w("U3AnnotateWhich")) {
        item {
            SearchBar(l.pq, w("SearchLedger"), { l.pq = it; host.look() }, tail = { RangeKey(l.pfrom, l.pto) { a, b -> l.pfrom = a; l.pto = b; host.look() } })
            DateChip(l.pfrom, l.pto) { l.pfrom = ""; l.pto = ""; host.look() }
        }
        val rows = s?.obj("shown")?.arr("rows")?.objects() ?: return@Shell item { LoadingBox() }
        fun aim(id: String) {
            ui.note.aim = id
            ui.note.id = ""
            ui.note.wrong = ""
            host.back()
        }
        val free = l.pq.isEmpty() && l.pfrom.isEmpty()
        if (free) item { Rad(w("LedgerAnnotateNone"), ui.note.aim.isEmpty()) { aim("") } }
        if (rows.isEmpty() && !free) item { NoRow() }
        items(rows, key = { it.optString("id") }) { r ->
            val id = r.optString("id")
            val m = more?.obj(id)
            val face = rowFace(r.optString("summary"), m?.optString("tag").orEmpty(), r.optString("no"), m?.text("when") ?: m?.obj("state")?.optString("word"))
            Rad(middle(face.title, 36), ui.note.aim == id, face.sub, struck = r.optBoolean("gone")) { aim(id) }
        }
    }
}
