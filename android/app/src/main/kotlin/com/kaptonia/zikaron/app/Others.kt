package com.kaptonia.zikaron.app

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.items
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
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import java.io.File
import org.json.JSONObject

const val BOOK = "book"

fun Host.others(who: String) {
    leaveBook()
    ui.other.who = who.trim().removePrefix("zikaron:")
    ui.check.tab = "book"
    if (ui.nav.here.page != "verify") go(Place("verify")) else look()
}

fun Host.leaveBook() {
    drop(ui.other.src?.file)
    run { e -> e.letGo("book") }
    ui.other.clear()
    ui.troubles.remove(BOOK)
}

fun Host.readBook(audit: Boolean = false) {
    val o = ui.other
    val who = o.who.trim().lowercase().removePrefix("zikaron:")
    if (ui.nav.here.page != "bookread") go(Place("bookread"))
    val done: (JSONObject) -> Unit = { got -> if (audit && got.optBoolean("ok")) act("AuditOthers") }
    if (ui.role == "grantee") act("Diligence", "address" to who, "place" to o.src?.cell(), "work" to o.work, "from" to o.from, "to" to o.to, face = BOOK, done = done)
    else act("ReadBook", "address" to who, "place" to o.src?.cell(), face = BOOK, done = done)
}

private fun kept(more: JSONObject?, who: String): Boolean = more?.arr("addresses")?.objects().orEmpty().any { it.optString("address").equals(who, ignoreCase = true) }

private fun Host.keepWho(who: String, on: Boolean) = act(if (on) "RememberAddress" else "ForgetAddress", "address" to who)

@Composable
fun BookForm(host: Host, more: JSONObject?) {
    val ui = host.ui
    val o = ui.other
    val err = more?.obj("cells")?.text("address")
    FormCol {
        Field(w("U3AuthorAddress"), o.who, { o.who = packed(it); host.look() }, mono = o.who.isNotEmpty(), rows = if (o.who.length > 24) 2 else 1, err = err, tail = { AddressTail(host, o.who, "address", { v -> o.who = v; host.look() }, { o.q = ""; ui.lift("book") }) })
    }
    Gap(8)
    FoldRow(w("U3MoreOptions"), o.src?.name ?: w("Nothing"), start = o.src != null) { Li(w("RecordContent"), o.src?.name ?: w("PickNone"), icon = Sym2.folderZip, chev = true, onClick = { ui.lift("ledgersrc", "book") }) }
}

@Composable
fun BookFoot(host: Host, more: JSONObject?) {
    val o = host.ui.other
    val who = packed(o.who).lowercase().removePrefix("zikaron:")
    val whole = Regex("0x[0-9a-f]{40}").matches(who)
    val has = kept(more, who)
    FootBar {
        if (whole) Second(if (has) w("U3ForgetAddr") else w("U3RememberAddr")) { host.keepWho(who, !has) }
        Main(w("U3ReadIt"), enabled = whole && more?.obj("cells")?.text("address") == null) {
            o.view = "sum"
            host.readBook()
        }
    }
}

@Composable
fun AddressBookSheet(host: Host) {
    val ui = host.ui
    val o = ui.other
    val all = ui.snap("verify")?.obj("more")?.arr("addresses")?.objects().orEmpty()
    val q = o.q.trim().lowercase()
    val rows = all.filter { q.isEmpty() || (it.optString("address") + it.text("label").orEmpty()).lowercase().contains(q) }
    Sheet({ ui.drop() }, w("U3SeenBeforeDots"), keys = { Leave(w("CfBack")) { ui.drop() } }) {
        if (all.isEmpty()) return@Sheet EmptyBox(w("BookEmpty"), Sym.contacts)
        SearchBar(o.q, w("SearchAddress"), { o.q = it })
        if (rows.isEmpty()) NoRow()
        for (r in rows) {
            val a = r.optString("address")
            Li(r.text("label") ?: shortHex(a), if (r.has("label")) shortHex(a) else "", icon = Sym.contacts, onClick = {
                o.who = a
                ui.drop()
                host.look()
            })
        }
    }
}

@Composable
fun BookReadPage(host: Host, act: MainActivity) {
    val ui = host.ui
    val o = ui.other
    val s = ui.snap("verify")
    val more = s?.obj("more")
    val x = more?.obj("book")
    val v = s?.obj("shown")?.obj("other")
    val run = more?.obj("bookStage") != null || ui.busy(BOOK)
    val f = if (x != null || run) null else ended(more?.obj("bookFailed"), ui.troubles[BOOK])
    val user = ui.role == "grantee"
    val audit = v?.obj("audit")
    val kind = audit?.optString("kind")
    val none = v?.optBoolean("unobtained") == true
    val menu = if (x == null) emptyList() else listOfNotNull(
        x.optString("who").let { who -> if (x.optBoolean("kept")) Pick(w("U3ForgetAddr"), Sym.contacts) { host.keepWho(who, false) } else Pick(w("U3RememberAddr"), Sym.contacts) { host.keepWho(who, true) } },
        if (user && !none) Pick(w("DoSnapshot"), Sym.download) { host.snapshot(x, act, false) } else null,
        if (user && !none) Pick(w("SnapshotShare"), Sym.share) { host.snapshot(x, act, true) } else null,
    )
    Shell(
        w("PageReader"), refresh = if (x != null) ({ host.readBook() }) else null,
        actions = { if (menu.isNotEmpty()) MenuBox(menu) { open -> IconButton(onClick = open) { Icon(Sym.moreVert, contentDescription = w("NavMore")) } } },
        under = if (x == null || none || run) null else ({ TabsRow(listOf("sum" to w("U3Overview"), "list" to w("U3EntryByEntry")), o.view) { o.view = it } }),
        foot = when {
            run -> null
            f != null -> ({
                FootBar {
                    when (f.go) {
                        "genesis" -> Main(w("WizGenesisTitle")) { host.wizardAt(4) }
                        "net" -> Main(w("CheckGoSettings")) { host.go(Place("net")) }
                        "retry" -> { Second(w("EditBack")) { ui.nav.pop(); host.look() }; Main(w("U3Retry")) { host.readBook() } }
                        else -> Main(w("EditBack")) { ui.nav.pop(); host.look() }
                    }
                }
            })
            x == null -> null
            none -> ({ FootBar { Main(w("AddLedgerSource")) { ui.lift("ledgersrc", "book") } } })
            kind != "done" -> ({ FootBar { Main(if (kind == "running") w("AuditingNow") else if (kind == "failed") w("AuditAgain") else w("AuditDo"), busy = kind == "running") { host.act("AuditOthers") } } })
            else -> null
        },
    ) {
        if (run || (x == null && f == null)) return@Shell item { ResHead(null, w("Reading"), shortHex(o.who)) }
        if (f != null) return@Shell item { Gap(16); ErrBox(f) }
        if (o.view == "list" && !none) {
            val rows = v!!.arr("rows").objects()
            if (rows.isEmpty()) return@Shell item { EmptyBox(if (x!!.optBoolean("only")) w("OnlyAnchors") else w("NoContentYet"), Sym2.book) }
            items(rows, key = { it.optString("id") }) { r ->
                val m = x!!.obj("rows")?.obj(r.optString("id"))
                val face = rowFace(m?.text("name") ?: r.optString("summary"), r.optString("tag"), r.optString("no"), r.text("first")?.take(16))
                Li(middle(face.title, 40), listOfNotNull(m?.text("span"), face.sub).joinToString("\n"), icon = kindIcon(m?.optString("type").orEmpty(), null), struck = r.optBoolean("gone"), swrap = true, chev = true, onClick = { host.go(Place("bookentry", r.optString("id"))) }, tr = r.obj("state")?.takeIf { it.optString("shade") != "ok" }?.let { st -> { StateWord(json("word" to st.optString("word"), "bad" to (st.optString("shade") == "bad"))) } })
            }
            return@Shell
        }
        summary(host, x!!, v!!, audit, none, user)
    }
}

private fun androidx.compose.foundation.lazy.LazyListScope.summary(host: Host, x: JSONObject, v: JSONObject, audit: JSONObject?, none: Boolean, user: Boolean) {
    val ui = host.ui
    val o = ui.other
    val done = audit?.optString("kind") == "done"
    item {
        val c = MaterialTheme.colorScheme
        Column(Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, top = 12.dp, bottom = 12.dp)) {
            Text(x.text("label") ?: shortHex(x.optString("who")), fontSize = 24.sp, lineHeight = 32.sp)
            Text(if (none) w("NotObtained") else v.obj("state")?.optString("word").orEmpty(), fontSize = 14.sp, lineHeight = 20.sp, color = if (x.optBoolean("bad")) c.error else c.onSurfaceVariant, modifier = Modifier.padding(top = 4.dp))
        }
        KvRow(w("U3Works"), v.optString("works"))
        KvRow(w("ReaderGrants"), v.optString("grants"))
        KvRow(w("U3LastAnchored"), v.optString("last"), stack = false)
        val from = x.obj("from")
        Li(w("LedgerSources"), from?.let { listOfNotNull(it.optString("level"), it.text("name"), it.text("said")).filter { x -> x.isNotEmpty() }.joinToString(" · ") } ?: w("Nothing"), swrap = true, chev = true, onClick = { ui.lift("ledgersrc", "book") })
        for (m in v.arr("missed").objects()) KvRow(m.optString("name"), m.optString("said"), icon = Sym.chevronRight, onClick = { host.go(Place("net")) }, stack = false)
        for (y in v.arr("sources").objects()) if (y.optString("shade") == "bad" || y.optString("shade") == "warn") {
            Gap(8)
            Bann(y.optString("word"), bad = y.optString("shade") == "bad")
        }
        if (none) {
            Gap(8)
            Bann(w("GiveKitOrUrl"), w("NoContentYet"))
        }
    }
    if (!none && audit?.optString("kind") != "none") item { AuditRows(audit) { host.act("AuditOthers") } }
    if (done && user && !x.optBoolean("only")) item {
        Sh(w("DoubleSale"))
        v.obj("double")?.let { d -> Li(d.optString("word"), icon = if (d.optString("shade") == "bad") Sym.error else if (d.optString("shade") == "ok") Sym.checkCircle else Sym.help, red = d.optString("shade") == "bad", wrap = true) }
        val work = x.optString("work")
        KvRow(w("U3Work"), if (work.isEmpty()) w("PickNone") else x.text("workName") ?: w("NotInThisLedger"), icon = Sym.chevronRight, onClick = { o.q = ""; o.typed = ""; ui.lift("clashwork") }, stack = false)
        var open by remember { mutableStateOf(false) }
        val win = x.obj("window")
        KvRow(w("WindowWanted"), win?.optString("said") ?: w("PickNone"), icon = Sym.calendarToday, onClick = { open = true }, stack = false)
        if (open) RangePicker(o.from, o.to, close = { open = false }) { a, b ->
            open = false
            o.from = a
            o.to = b.ifEmpty { a }
            host.readBook(audit = true)
        }
    }
    val face = x.obj("face")
    if (face != null && !user && !x.optBoolean("only")) item {
        Sh(w("PsFacesOf"))
        val lines = face.arr("lines").objects()
        val moved = lines.firstOrNull { it.optString("name") in listOf("movedTo", "walkStop", "unread") } ?: lines.firstOrNull { it.optString("name") == "home" }
        Li(personaOf(face), moved?.let { l -> listOf(l.optString("title"), l.arr("pills").objects().firstOrNull()?.optString("word") ?: l.text("said").orEmpty()).filter { it.isNotEmpty() }.joinToString(" · ") }.orEmpty(), icon = Sym2.badge, chev = true, onClick = { o.hop = 0; host.go(Place("bookface")) })
    }
    if (!none && !x.optBoolean("only")) item {
        Sh(w("ReaderGrants"))
        val rows = v.arr("grantRows").objects()
        if (rows.isEmpty()) KvRow(w("U3NoGrants"), "")
        for (g in rows) Li(middle(g.optString("name"), 34), listOfNotNull(g.optString("span"), g.text("undecided") ?: g.text("first")?.takeIf { it != "\u2014" }).joinToString("\n"), icon = Sym2.approvalDelegation, swrap = true, tr = g.text("link")?.let { l -> { TailText(l) } })
    }
    item {
        Gap(16)
        FoldRow(w("SetEvidence")) { DetailRows(v.arr("details").objects()) }
    }
}

private fun Host.snapshot(x: JSONObject, act: MainActivity, share: Boolean) {
    if (!x.optBoolean("audited")) return ui.ask("nosnapshot")
    room("out") { out ->
        val file = File(out, x.optString("snapshot"))
        act("SaveSnapshot", "to" to file.path) { got ->
            if (!got.optBoolean("ok")) return@act run { e -> e.done(out) }
            if (share) files.share(file) { run { e -> e.done(out) } } else storeFile(file, over = { run { e -> e.done(out) } }) { ui.say(w("SnapshotSaved")) }
        }
    }
}

@Composable
fun NoSnapshotDialog(host: Host) {
    val ui = host.ui
    Tell(bare(w("OthersNotAudited")), { ui.dialog = "" }, msg = w("AuditFirst"), leave = w("CfBack"), go = w("AuditDo"), onGo = {
        ui.dialog = ""
        host.act("AuditOthers")
    })
}

@Composable
fun ClashWorkSheet(host: Host) {
    val ui = host.ui
    val o = ui.other
    val x = ui.snap("verify")?.obj("more")?.obj("book")
    val all = x?.arr("works")?.objects().orEmpty()
    val q = o.q.trim().lowercase()
    val rows = all.filter { q.isEmpty() || it.optString("name").lowercase().contains(q) }
    val whole = Regex("0x[0-9a-f]{64}").matches(o.typed.lowercase())
    fun put(work: String) {
        o.work = work
        o.typed = ""
        ui.drop()
        host.readBook(audit = true)
    }
    Sheet({ ui.drop() }, w("V2PickWorkBtn"), keys = {
        Leave(w("CfBack")) { ui.drop() }
        Main(w("KitPickDone"), enabled = whole) { put(o.typed.lowercase()) }
    }) {
        SearchBar(o.q, w("SearchRecords"), { o.q = it })
        if (rows.isEmpty()) NoRow()
        for (r in rows) Rad(r.optString("name"), r.optString("work").equals(x?.optString("work"), ignoreCase = true), r.optString("no")) { put(r.optString("work")) }
        FormCol(16) { Field(w("U4RecordHash"), o.typed, { o.typed = packed(it) }, mono = o.typed.isNotEmpty(), err = if (o.typed.isNotEmpty() && !whole) w("FaultWhatContentShape") else null) }
    }
}

@Composable
fun BookEntryPage(host: Host, id: String) {
    val s = host.ui.snap("verify")
    val x = s?.obj("more")?.obj("book")
    val r = x?.obj("one")
    val d = s?.obj("shown")?.obj("other")?.obj("detail")
    Shell(d?.optString("sub").orEmpty()) {
        if (r == null || d == null) return@Shell item { if (s?.optString("open")?.equals(id, ignoreCase = true) == true || x == null) EmptyBox(w("DetailGone"), Sym.search) else LoadingBox() }
        item {
            val gone = d.optBoolean("gone")
            Column(Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, top = 12.dp)) {
                Text(r.text("name") ?: d.optString("title"), fontSize = 24.sp, lineHeight = 32.sp, textDecoration = if (gone) TextDecoration.LineThrough else null)
                r.text("deletedBy")?.let { Text(it, fontSize = 14.sp, lineHeight = 20.sp, color = MaterialTheme.colorScheme.onSurfaceVariant) }
            }
            Sh(w("BasicInfo"))
            KvRow(w("NavAnchoring"), r.optString("state"))
            KvRow(w("U4RecordFirstAt"), r.text("first") ?: "–", stack = false)
            KvRow(w("V2RecordNo"), r.optString("no"))
            r.text("span")?.let { KvRow(w("U3Window"), it, stack = false) }
            Gap(16)
            FoldRow(w("SetEvidence")) {
                Long(w("EntryAuthor"), r.optString("author"))
                Long(w("DetailPick"), r.optString("id"))
                r.text("content")?.let { Long(w("ContentHash"), it) }
            }
        }
    }
}

private fun personaOf(face: JSONObject): String = face.arr("lines").objects().firstOrNull { it.optString("name") == "persona" }?.text("said") ?: w("PsNoName")

@Composable
fun FaceBlock(host: Host, block: JSONObject, press: (JSONObject) -> Unit) {
    val c = MaterialTheme.colorScheme
    val lines = block.arr("lines").objects()
    if (lines.isEmpty() && block.optString("empty").isNotEmpty()) EmptyBox(block.optString("empty"), Sym2.badge)
    for (l in lines) {
        val pills = l.arr("pills").objects()
        val said = l.text("said").orEmpty()
        val word = pills.joinToString(" · ") { it.optString("word") }
        val hash = l.optString("value") in listOf("mono", "copy")
        if (hash || l.optString("value") == "name") KvRow(l.optString("title"), said, copy = l.text("copy") ?: said, stack = true, mono = hash, sub = listOf(word, l.optString("sub")).filter { it.isNotEmpty() }.joinToString(" · "))
        else Li(l.optString("title"), listOf(said, l.optString("sub")).filter { it.isNotEmpty() }.joinToString("\n"), swrap = true, wrap = true, tr = if (word.isEmpty()) null else ({ StateWord(json("word" to word, "bad" to pills.any { it.optString("shade") == "bad" })) }))
        for (k in listOfNotNull(l.obj("key"), l.obj("key2"))) Li(k.optString("word"), k.optString("why"), enabled = k.optBoolean("on"), chev = true, onClick = { press(k) })
    }
    if (block.optString("foot").isNotEmpty()) Text(block.optString("foot"), fontSize = 12.sp, lineHeight = 16.sp, color = c.onSurfaceVariant, modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp))
}

private val SHOWN_APART = listOf("persona", "marker", "account", "key", "home", "office", "lineage", "readTo", "basis")

@Composable
fun BookFacePage(host: Host) {
    val o = host.ui.other
    val x = host.ui.snap("verify")?.obj("more")?.obj("book")
    val face = x?.obj("face")
    BackHandler(o.hop > 0) { o.hop -= 1 }
    LaunchedEffect(o.hop) { host.look() }
    Shell(w("PsFacesOf"), refresh = { host.readBook() }) {
        if (face == null) return@Shell item { LoadingBox(w("Reading")) }
        item {
            Column(Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, top = 12.dp, bottom = 8.dp)) { Text(personaOf(face), fontSize = 24.sp, lineHeight = 32.sp) }
            val lines = face.arr("lines").objects()
            fun of(kind: String) = lines.filter { it.optString("name").substringBefore(':') == kind }
            fun word(l: JSONObject) = l.arr("pills").objects().joinToString(" · ") { it.optString("word") }
            val rest = lines.filter { it.optString("name").substringBefore(':') !in SHOWN_APART }
            if (rest.isNotEmpty()) FaceBlock(host, json("lines" to org.json.JSONArray(rest))) { k -> if (k.optString("does") == "next") o.hop += 1 else k.text("copy")?.let { host.copy(it) } }
            val accounts = of("account")
            if (accounts.isNotEmpty()) {
                Sh(w("PsAccounts"))
                for (l in accounts) l.optString("name").split(':', limit = 3).let { Li(it[2], it[1], icon = Sym2.link, tr = { TailText(word(l)) }) }
                Text(face.optString("foot"), fontSize = 12.sp, lineHeight = 16.sp, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp))
            }
            val keys = of("key")
            if (keys.isNotEmpty()) Sh(w("Address"))
            for (l in keys) l.optString("name").split(':', limit = 3).let { x -> Li(x[2], shortHex(x[1]), icon = Sym.accountBalanceWallet, onClick = { host.copy(x[1]) }, tr = { TailText(word(l)) }) }
            if (of("readTo").isEmpty()) return@item
            Sh(w("U3ReadIt"))
            for (l in of("home") + of("readTo") + of("basis")) KvRow(l.optString("title"), l.optString("said"), stack = false)
            FoldRow(w("SetEvidence")) {
                for (l in of("marker") + of("office") + of("lineage")) Long(l.optString("title"), l.text("copy") ?: l.optString("said"))
                for (p in of("readTo").flatMap { it.arr("pills").objects() }) KvRow(p.optString("word"), "")
            }
        }
    }
}
