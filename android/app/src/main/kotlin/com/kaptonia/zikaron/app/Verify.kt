package com.kaptonia.zikaron.app

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.unit.dp
import java.io.File
import org.json.JSONArray
import org.json.JSONObject

const val CHECK = "check"

const val GRANT = "grantcheck"

fun Host.drop(p: Picked?) {
    if (p != null) run { e -> e.done(p.file.path) }
}

fun Host.verify(vararg place: Pair<String, Any?>, done: (Boolean) -> Unit = {}) = act("VerifyWork", *place, "work" to ui.check.hash.trim().lowercase(), "file" to ui.check.file?.file?.path.orEmpty(), "thenTo" to "", face = CHECK) { got -> done(got.optBoolean("ok")) }

fun Host.checkKit(p: Picked) {
    val c = ui.check
    drop(c.pack)
    c.pack = p
    c.url = ""
    c.tab = "kit"
    if (ui.nav.here.page != "kitread") go(Place("kitread"))
    verify("path" to p.file.path)
}

private fun Host.checkAgain() = ui.check.let { c -> if (c.url.isNotBlank()) verify("url" to c.url.trim()) else c.pack?.let { verify("path" to it.file.path) } }

private fun Check.cells(more: JSONObject?): Array<Pair<String, Any?>> = arrayOf(
    "ledgers" to JSONArray(srcs.map { it?.cell() ?: JSONObject.NULL }), "endpoints" to nodes.orEmpty(), "registry" to registry.trim(), "fromBlock" to from.orEmpty(), "now" to if (day.isEmpty()) "" else more?.text("when").orEmpty(),
    "file" to gfile?.file?.path.orEmpty(), "terms" to gterms?.file?.path.orEmpty(),
)

fun Host.checkGrant(vararg given: Pair<String, String>, keep: Boolean = false) {
    val c = ui.check
    if (!keep) {
        c.srcs = emptyList()
        c.code = given.firstOrNull { it.first == "code" }?.second.orEmpty()
        if (c.code.isNotEmpty()) {
            drop(c.doc)
            c.doc = null
        }
    }
    c.tab = "grant"
    if (ui.nav.here.page != "grantread") go(Place("grantread"))
    act("CheckPayload", *given, *c.cells(ui.snap("verify")?.obj("more")), face = GRANT)
}

fun Host.checkGrantFile(p: Picked) {
    val c = ui.check
    drop(c.doc)
    c.doc = p
    c.code = ""
    checkGrant("path" to p.file.path)
}

private fun Host.grantAgain() = ui.check.let { c -> c.doc?.let { checkGrant("path" to it.file.path, keep = true) } ?: checkGrant("code" to c.code, keep = true) }

fun Host.leaveCheck(kind: String) {
    val c = ui.check
    run { e -> e.letGo(kind) }
    if (kind == "kit") {
        listOf(c.pack, c.file).forEach(::drop)
        c.pack = null
        c.file = null
        c.url = ""
        c.hash = ""
        ui.troubles.remove(CHECK)
    } else {
        (listOf(c.doc, c.gfile, c.gterms) + c.srcs.map { it?.file }).forEach(::drop)
        c.doc = null
        c.gfile = null
        c.gterms = null
        c.code = ""
        c.srcs = emptyList()
        c.day = ""
        ui.troubles.remove(GRANT)
    }
}

class Pick(val word: String, val icon: ImageVector, val go: () -> Unit)

@Composable
fun MenuBox(items: List<Pick>, content: @Composable (open: () -> Unit) -> Unit) {
    var open by remember { mutableStateOf(false) }
    Box {
        content { open = true }
        DropdownMenu(open, { open = false }) {
            for (x in items) DropdownMenuItem(text = { Text(x.word) }, leadingIcon = { Icon(x.icon, contentDescription = null) }, onClick = { open = false; x.go() })
        }
    }
}

fun original(host: Host, act: MainActivity, now: Picked?, folder: Boolean = false, take: (Picked?) -> Unit): List<Pick> = listOfNotNull(
    Pick(w("FromAlbum"), Sym.photoLibrary) { act.pickPhoto { uri -> if (uri != null) host.files.one(uri) { if (it != null) take(it) } } },
    Pick(w("PickFile"), Sym2.fileOpen) { act.pick { if (it != null) take(it) } },
    if (folder) Pick(w("FolderPick"), Sym.folderOpen) { act.pickFolder { if (it != null) take(it) } } else null,
    if (now != null) Pick(w("KitRemove"), Sym.close) { take(null) } else null,
)

@Composable
private fun Paste(value: String, set: (String) -> Unit) {
    val host = LocalHost.current
    if (value.isNotEmpty()) IconButton(onClick = { set("") }) { Icon(Sym.close, contentDescription = w("PickClear"), tint = MaterialTheme.colorScheme.onSurfaceVariant) }
    else IconButton(onClick = { host.activity?.pasted()?.let(set) }) { Icon(Sym.contentPaste, contentDescription = w("MenuPaste"), tint = MaterialTheme.colorScheme.onSurfaceVariant) }
}

@Composable
private fun KitForm(host: Host, act: MainActivity, cells: JSONObject?) {
    val c = host.ui.check
    val packs = listOfNotNull(
        Pick(w("PickFile"), Sym2.fileOpen) { act.pick { p -> if (p != null) host.checkKit(p) } },
        Pick(w("FolderPick"), Sym.folderOpen) { act.pickFolder { p -> if (p != null) host.checkKit(p) } },
        if (c.pack != null) Pick(w("KitRemove"), Sym.close) { host.drop(c.pack); c.pack = null } else null,
    )
    val (badUrl, badHash) = cells?.text("url") to cells?.text("hash")
    FormCol {
        MenuBox(packs) { open -> PickField(w("PackOrRecord"), middle(c.pack?.name.orEmpty(), 30), Sym.folderOpen, onClick = open) }
        MenuBox(original(host, act, c.file, folder = true) { p -> host.drop(c.file); c.file = p }) { open -> PickField(w("FileOptional"), middle(c.file?.name.orEmpty(), 30), Sym2.fileOpen, onClick = open) }
    }
    Gap(8)
    FoldRow(w("U3MoreOptions"), if (c.url.isNotBlank()) w("UrlFilled") else if (c.hash.isNotBlank()) w("HashFilled") else w("Nothing"), start = c.url.isNotEmpty() || c.hash.isNotEmpty()) {
        FormCol(0) {
            Field(w("RecordContent"), c.url, { c.url = it; if (it.isNotBlank()) { host.drop(c.pack); c.pack = null }; host.look() }, err = badUrl, help = w("HttpsAddress"), tail = { Paste(c.url) { c.url = it; host.look() } })
            Field(w("RecordHashOptional"), c.hash, { c.hash = packed(it); host.look() }, mono = c.hash.isNotEmpty(), rows = if (c.hash.length > 26) 2 else 1, err = badHash, tail = { Paste(c.hash) { c.hash = packed(it); host.look() } })
        }
    }
}

@Composable
private fun KitFoot(host: Host, cells: JSONObject?) = FootBar {
    val c = host.ui.check
    Main(w("NavVerifyView"), enabled = (c.pack != null || c.url.isNotBlank()) && cells?.text("url") == null && cells?.text("hash") == null) {
        host.go(Place("kitread"))
        host.checkAgain()
    }
}

@Composable
private fun GrantCheckForm(host: Host, act: MainActivity, more: JSONObject?) {
    val c = host.ui.check
    val cells = more?.obj("cells")
    val nodes = c.nodes ?: more?.arr("nodes")?.texts()?.joinToString("\n").orEmpty()
    val from = c.from ?: more?.text("fromBlock").orEmpty()
    FormCol {
        if (c.doc == null) Field(w("U3CheckPaste"), c.code, { c.code = it }, rows = 4, mono = c.code.isNotEmpty(), tail = {
            Column {
                Paste(c.code) { c.code = it }
                if (c.code.isEmpty()) IconButton(onClick = { startScan(host, act, "grant") { got -> c.code = got.optString("code") } }) { Icon(Sym.qrCodeScanner, contentDescription = w("ScanWord"), tint = MaterialTheme.colorScheme.onSurfaceVariant) }
            }
        })
        if (c.code.isBlank()) PickField(w("GrantFileRow"), middle(c.doc?.name.orEmpty(), 30), if (c.doc == null) Sym2.fileOpen else Sym.close, hint = w("PickFile")) {
            if (c.doc != null) { host.drop(c.doc); c.doc = null } else act.pick { p -> c.doc = p }
        }
        MenuBox(original(host, act, c.gfile) { p -> host.drop(c.gfile); c.gfile = p }) { open -> PickField(w("FileOptional"), middle(c.gfile?.name.orEmpty(), 30), Sym2.fileOpen, onClick = open) }
        PickField(w("TermsOptional"), middle(c.gterms?.name.orEmpty(), 30), if (c.gterms == null) Sym2.fileOpen else Sym.close) { if (c.gterms != null) { host.drop(c.gterms); c.gterms = null } else act.pick { p -> c.gterms = p } }
    }
    Gap(8)
    FoldRow(w("U3MoreOptions"), Words.fill("CheckHopsSay", "${c.srcs.count { it != null }}")) {
        c.srcs.forEachIndexed { i, x -> Li(Words.fill("CheckHop", "${i + 1}"), x?.name ?: w("PickNone"), icon = Sym2.book, chev = true, onClick = { host.ui.lift("ledgersrc", "$i") }) }
        Li(if (c.srcs.isEmpty()) w("AddIssuerLedger") else w("CheckAddHop"), icon = Sym.add, onClick = { host.ui.lift("ledgersrc", "${c.srcs.size}") })
        FormCol(0) {
            Field(w("NodesOptional"), nodes, { c.nodes = it; host.look() }, rows = 3, mono = true, help = w("OnePerLine"), err = cells?.text("nodes"))
            Field(w("RegistryOptional"), c.registry, { c.registry = packed(it); host.look() }, mono = c.registry.isNotEmpty(), err = cells?.text("registry"), tail = { Paste(c.registry) { c.registry = packed(it); host.look() } })
            Field(w("CheckFrom"), from, { c.from = digits(it, 12); host.look() }, digits = true, err = cells?.text("from"))
            var open by remember { mutableStateOf(false) }
            PickField(w("WhenOptional"), c.day, if (c.day.isEmpty()) Sym.calendarToday else Sym.close, hint = w("WhenChain")) { if (c.day.isEmpty()) open = true else { c.day = ""; host.look() } }
            if (open) RangePicker(c.day, "", close = { open = false }) { a, _ -> open = false; c.day = a; host.look() }
        }
    }
}

@Composable
private fun GrantCheckFoot(host: Host, cells: JSONObject?) = FootBar {
    val c = host.ui.check
    val bad = listOf("nodes", "registry", "from").any { cells?.text(it) != null }
    Main(w("NavVerifyView"), enabled = (c.doc != null || c.code.isNotBlank()) && !bad) { if (c.doc != null) host.grantAgain() else host.codeTyped(c.code) { host.grantAgain() } }
}

fun Host.codeTyped(code: String, then: () -> Unit) = scan(code, "grant") { got ->
    if (got.optString("kind") == "no") ui.say(got.optString("said"), bad = true) else {
        ui.check.code = got.optString("code")
        then()
    }
}

@Composable
fun VerifyPage(host: Host, act: MainActivity) {
    val ui = host.ui
    val c = ui.check
    val more = ui.snap("verify")?.obj("more")
    Shell(
        w("NavVerifyView"), root = ui.nav.root,
        actions = { IconButton(onClick = { startScan(host, act) }) { Icon(Sym.qrCodeScanner, contentDescription = w("ScanWord")) } },
        foot = {
            when (c.tab) {
                "grant" -> GrantCheckFoot(host, more?.obj("cells"))
                "book" -> BookFoot(host, more)
                else -> KitFoot(host, more?.obj("cells"))
            }
        },
        under = { TabsRow(listOf("kit" to w("V2TabVerifyWork"), "grant" to w("V2TabCheckGrant"), "book" to w("PageReader")), c.tab) { c.tab = it; host.look() } },
    ) {
        item {
            Banner(host)
            when (c.tab) {
                "grant" -> GrantCheckForm(host, act, more)
                "book" -> BookForm(host, more)
                else -> KitForm(host, act, more?.obj("cells"))
            }
        }
    }
}

@Composable
fun DetailRows(rows: List<JSONObject>) {
    for (r in rows) {
        val v = r.obj("value") ?: continue
        when (v.optString("form")) {
            "mono" -> KvRow(r.optString("key"), v.optString("text"), copy = v.optString("text"), stack = true, mono = true)
            "mark" -> KvRow(r.optString("key"), v.obj("state")?.optString("word").orEmpty(), red = v.obj("state")?.optString("shade") == "bad")
            "loading" -> KvRow(r.optString("key"), "", stack = false, value = { Spin(16) })
            else -> KvRow(r.optString("key"), v.optString("text"))
        }
    }
}

fun headIcon(kind: String?): ImageVector = when (kind) {
    "ok" -> Sym.check
    "bad" -> Sym.error
    "unread" -> Sym.cloudOff
    else -> Sym.help
}

fun ended(failed: JSONObject?, refused: Trouble?): Trouble? = failed?.let(::failure) ?: refused

fun failure(f: JSONObject): Trouble = Trouble(f.optString("code"), f.optString("said"), f.optString("next"), f.optString("raw"), "", f.optString("go"))

@Composable
private fun SideRow(host: Host, act: MainActivity, title: String, x: JSONObject?, now: Picked?, take: (Picked?) -> Unit) {
    val kind = x?.optString("kind") ?: "none"
    MenuBox(original(host, act, now, take = take)) { open ->
        Li(title, if (kind == "none") "" else x?.optString("name").orEmpty(), swrap = true, mid = true, onClick = open, tr = { StateWord(json("word" to if (kind == "none") w("PickNone") else x?.optString("said"), "run" to (kind == "run" || kind == "reading"), "bad" to (kind == "bad" || kind == "no"))) }, end = Sym2.arrowDropDown)
    }
}

@Composable
private fun Lamps(title: String, said: String, lamps: List<JSONObject>) = FoldRow(title, sub = said, start = lamps.any { it.optString("kind") != "ok" }) {
    for (l in lamps) {
        val k = l.optString("kind")
        Li(l.optString("name"), l.optString("why"), icon = if (k == "ok") Sym.check else if (k == "bad") Sym.close else Sym.help, red = k == "bad", subRed = k == "bad", swrap = true)
    }
}

@Composable
private fun Missed(host: Host, rows: List<JSONObject>) {
    for (m in rows) KvRow(m.optString("name"), m.optString("said"), icon = Sym.chevronRight, onClick = { host.go(Place("net")) }, stack = false)
}

private fun kindOf(kind: String): ImageVector = when (kind) {
    "image" -> Sym.image
    "folder" -> Sym2.folder
    else -> Sym.description
}

@Composable
fun KitReadPage(host: Host, act: MainActivity) {
    val ui = host.ui
    val c = ui.check
    val s = ui.snap("verify")
    val more = s?.obj("more")
    val x = more?.obj("kit")
    val rec = s?.obj("shown")?.obj("record")
    val run = more?.obj("kitStage") != null || ui.busy(CHECK)
    val f = if (x != null || run) null else ended(more?.obj("kitFailed"), ui.troubles[CHECK])
    val remote = x?.text("url") != null
    val takes = x?.obj("takes")
    val unread = x?.optBoolean("unread") == true && x.optInt("bad") == 0
    fun out() = ui.lift("takeout", "kit")
    Shell(w("CheckResult"), refresh = if (x != null) ({ host.checkAgain() }) else null, foot = when {
        run -> null
        f != null -> ({
            FootBar {
                when (f.go) {
                    "retry" -> { Second(w("EditBack")) { ui.nav.pop(); host.look() }; Main(w("U3Retry")) { host.checkAgain() } }
                    "net" -> { Second(w("EditBack")) { ui.nav.pop(); host.look() }; Main(w("CheckGoSettings")) { host.go(Place("net")) } }
                    else -> Main(w("EditBack")) { ui.nav.pop(); host.look() }
                }
            }
        })
        x == null -> null
        remote -> ({ FootBar { Main(w("CheckRefetch")) { host.checkAgain() } } })
        unread -> ({ FootBar { if (takes != null) Second(w("DoExtract")) { out() }; Main(w("U3Retry")) { host.checkAgain() } } })
        takes != null -> ({ FootBar { Main(w("DoExtract")) { out() } } })
        else -> null
    }) {
        if (run || (x == null && f == null)) return@Shell item { ResHead(null, w("CheckingNow"), c.pack?.name ?: c.url) }
        if (f != null) return@Shell item { Gap(16); ErrBox(f) }
        val r = x!!
        val head = r.obj("head")
        val bad = head?.optString("kind") == "bad"
        item {
            ResHead(headIcon(head?.optString("kind")), head?.optString("title").orEmpty(), head?.optString("sub").orEmpty(), bad)
            KvRow(w("U4Source"), r.optString("name"), stack = true)
            r.text("from")?.let { KvRow(w("SourceOf"), it) }
            r.text("issuer")?.let { a -> KvRow(w("U3Issuer"), r.text("label") ?: shortHex(a), copy = a) }
            r.text("first")?.let { KvRow(w("U4RecordFirstAt"), if (r.optBoolean("more")) Words.fill("FirstAtFrom", it) else it, stack = false) }
            SideRow(host, act, w("U3File"), r.obj("cmp"), c.file) { p ->
                host.drop(c.file)
                c.file = p
                host.run { e -> e.compare(p?.file?.path.orEmpty()) }
            }
            Missed(host, r.arr("missed").objects())
            for (l in rec?.arr("lines")?.objects().orEmpty()) l.obj("add")?.let { a ->
                KvRow(l.optString("title"), l.optString("note"), stack = false)
                Bann(w("AddChainFirst"), key = w("ReadNetAdd")) { host.addChain("${a.optLong("chain")}", a.optString("registry"), "${a.optLong("fromBlock")}") }
                Gap(8)
            }
            r.obj("grant")?.let { g ->
                Gap(8)
                KvRow(w("PageCheck"), g.optString("said"), red = g.optString("kind") == "bad", stack = false)
                KvRow(w("GrantFilesRow"), if (g.optBoolean("delivers")) w("GrantFilesMatch") else w("GrantNoOriginal"))
                val hops = g.arr("hops").objects()
                hops.forEachIndexed { i, h -> Lamps(if (hops.size > 1) Words.fill("CheckHop", "${i + 1}") else w("OsSixChecks"), h.optString("said"), h.arr("lamps").objects()) }
                if (g.optBoolean("undecided")) Column(Modifier.padding(horizontal = 12.dp)) { KeySay(w("VerifyGrantAuditThere")) }
            }
            Gap(8)
            val said = r.arr("said").texts()
            if (said.isNotEmpty()) FoldRow(w("U3RawError"), Words.fill("MismatchCount", "${said.size}"), start = true) { for (t in said) Li(t, icon = Sym.error, red = true, wrap = true) }
            val rows = r.arr("records").objects()
            val names = rec?.arr("records")?.objects().orEmpty()
            if (r.optBoolean("kit") && rows.isNotEmpty()) FoldRow(w("U4RecordsTitle"), r.optString("seen"), start = !r.optBoolean("good")) {
                rows.forEachIndexed { i, y ->
                    val n = names.getOrNull(i)
                    val gone = y.text("deletedBy")
                    val sub = listOfNotNull(gone ?: y.text("at"), when (y.optString("original")) { "bad" -> w("PackageBad"); "missing" -> w("PackageMissing"); else -> null }, if (y.optBoolean("hit")) w("VerifyFileHit") else null).joinToString(" · ")
                    val st = n?.obj("state")
                    Li(middle(n?.optString("name").orEmpty(), 32), sub, icon = kindOf(y.optString("kind")), struck = gone != null, swrap = true, subRed = y.optString("original") == "bad", tr = { StateWord(json("word" to if (gone != null) w("V2Deleted") else st?.optString("word"), "bad" to (st?.optString("shade") == "bad"))) })
                    for (t in n?.arr("notes")?.objects().orEmpty()) Li(t.optString("said"), t.optString("note"), icon = Sym2.editNote, wrap = true)
                }
            }
            FoldRow(w("SetEvidence")) {
                DetailRows(rec?.arr("details")?.objects().orEmpty())
                r.text("filed")?.let { p -> Li(w("ShareResult"), icon = Sym.share, onClick = { host.files.share(File(p)) }) }
            }
        }
    }
}

@Composable
fun AuditRows(a: JSONObject?, again: (() -> Unit)?) {
    val kind = a?.optString("kind")
    Sh(w("AuditSection"), if (again == null || kind == "running") null else if (kind == "none") w("AuditDo") else w("AuditAgain")) { again?.invoke() }
    when (kind) {
        "running" -> KvRow(w("AuditWhole"), "", stack = false, value = { StateWord(json("word" to w("AuditingNow"), "run" to true), small = false) })
        "failed" -> KvRow(w("AuditWhole"), w("PsNotReadPill"), sub = a.optString("said"), red = true)
        "done" -> {
            a.obj("verdict")?.let { KvRow(w("U3Verdict"), it.optString("word"), red = it.optString("shade") == "bad") }
            a.obj("ledger")?.let { l -> KvRow(w("WbAudit"), listOf(l.optString("entries"), l.obj("state")?.optString("word").orEmpty()).filter { it.isNotEmpty() }.joinToString(" · "), red = l.obj("state")?.optString("shade") == "bad", stack = false) }
            KvRow(w("AuditTo"), a.optString("to"), stack = false)
        }
        else -> KvRow(w("AuditWhole"), w("AuditNone"))
    }
}

@Composable
fun GrantReadPage(host: Host, act: MainActivity) {
    val ui = host.ui
    val c = ui.check
    val s = ui.snap("verify")
    val more = s?.obj("more")
    val x = more?.obj("grant")
    val chk = s?.obj("shown")?.obj("check")
    val run = more?.obj("grantStage") != null || ui.busy(GRANT)
    val f = if (x != null || run) null else ended(more?.obj("grantFailed"), ui.troubles[GRANT])
    val takes = x?.obj("takes")
    val audit = chk?.obj("audit")
    fun out() = ui.lift("takeout", "grant")
    fun side(terms: Boolean): (Picked?) -> Unit = { p ->
        if (terms) { host.drop(c.gterms); c.gterms = p } else { host.drop(c.gfile); c.gfile = p }
        host.run { e -> e.compareSide(p?.file?.path.orEmpty(), terms) }
    }
    Shell(w("CheckResult"), refresh = if (x != null) ({ host.grantAgain() }) else null, foot = when {
        run -> null
        f != null -> ({
            FootBar {
                val kit = f.go == "record" && c.doc != null
                if (kit) Second(w("EditBack")) { ui.nav.pop(); host.look() } else Main(w("EditBack")) { ui.nav.pop(); host.look() }
                if (kit) Main(w("V2TabVerifyWork")) {
                    val p = c.doc!!
                    c.doc = null
                    ui.nav.swap(Place("kitread"))
                    host.checkKit(p)
                }
            }
        })
        x == null -> null
        x.optBoolean("chainOut") -> ({ FootBar { if (takes != null) Second(w("DoExtract")) { out() }; Main(w("U3Retry")) { host.grantAgain() } } })
        x.optBoolean("undecided") -> ({ FootBar { Main(w("AuditDo"), busy = audit?.optString("kind") == "running") { host.act("AuditCheck") } } })
        takes != null -> ({ FootBar { Main(w("DoExtract")) { out() } } })
        else -> null
    }) {
        if (run || (x == null && f == null)) return@Shell item { ResHead(null, w("CheckingNow"), c.doc?.name ?: w("U3CheckPaste")) }
        if (f != null) return@Shell item { Gap(16); ErrBox(f) }
        val r = x!!
        val head = r.obj("head")
        val hops = r.arr("hops").objects()
        val many = hops.size > 1
        item {
            ResHead(headIcon(head?.optString("kind")), head?.optString("title").orEmpty(), head?.optString("sub").orEmpty(), head?.optString("kind") == "bad")
            r.text("grant")?.let { KvRow(w("KindGrant"), it, red = r.optBoolean("red"), stack = false) }
            r.text("issuer")?.let { a -> KvRow(w("OsGrantor"), r.text("label") ?: shortHex(a), copy = a) }
            KvRow(w("U3Window"), r.optString("span"), stack = false)
            r.text("when")?.let { KvRow(w("WhenAsOf"), it) }
            KvRow(w("U4RecordFirstAt"), r.text("first") ?: if (r.optBoolean("undecided")) w("FirstAnchorNotRead") else "–", stack = false)
            SideRow(host, act, w("U3File"), r.obj("file"), c.gfile, side(false))
            SideRow(host, act, w("OsTerms"), r.obj("terms"), c.gterms, side(true))
            Missed(host, r.arr("missed").objects())
            Gap(8)
            for (t in r.arr("tips").objects()) {
                val i = t.optInt("hop")
                GapTips(host, listOfNotNull(t.obj("tip"))) { if (t.optBoolean("ledger")) (if (hops.getOrNull(i)?.obj("source")?.optBoolean("found") == true) w("U3TermsSwap") else w("ReadNetAdd")) to { ui.lift("ledgersrc", "$i") } else null }
            }
        }
        item {
            if (many) Sh(w("OsSixChecks"))
            hops.forEachIndexed { i, h -> Lamps(if (many) Words.fill("CheckHop", "${i + 1}") + " · " + h.optString("who") else w("OsSixChecks"), h.optString("said"), h.arr("lamps").objects()) }
            Sh(w("LedgerSources"))
            hops.forEachIndexed { i, h ->
                val src = h.obj("source")
                val found = src?.optBoolean("found") == true
                val misses = src?.arr("misses")?.texts().orEmpty()
                val fix = src?.optBoolean("settled") != true
                Li((if (many) Words.fill("CheckHop", "${i + 1}") + " · " else "") + src?.optString("level"), if (misses.isNotEmpty()) misses.joinToString("\n") else src?.optString("said").orEmpty(), icon = Sym2.book, swrap = true, subRed = misses.isNotEmpty(), onClick = if (fix) ({ ui.lift("ledgersrc", "$i") }) else null, tr = if (fix) ({ TailText(if (found) w("U3TermsSwap") else w("ReadNetAdd")) }) else null)
            }
            if (hops.lastOrNull()?.obj("source")?.optBoolean("found") == true) AuditRows(audit, if (r.optBoolean("undecided")) null else ({ host.act("AuditCheck") }))
            Gap(16)
            FoldRow(w("SetEvidence")) { DetailRows(chk?.arr("details")?.objects().orEmpty()) }
        }
    }
}

@Composable
fun LedgerSrcSheet(host: Host, act: MainActivity) {
    val ui = host.ui
    val c = ui.check
    val book = ui.arg == "book"
    val i = ui.arg.toIntOrNull() ?: 0
    val now = if (book) ui.other.src else c.srcs.getOrNull(i)
    val bad = c.typed.isNotBlank() && !"https://".startsWith(c.typed.trim().lowercase()) && !c.typed.trim().startsWith("https://", ignoreCase = true)
    fun leave() {
        c.typed = ""
        ui.drop()
    }
    fun put(x: Src?) {
        host.drop(now?.file)
        leave()
        if (book) {
            ui.other.src = x
            if (ui.nav.here.page == "bookread") host.readBook()
            return
        }
        val all = c.srcs.toMutableList()
        while (all.size <= i) all.add(null)
        if (x == null) all.removeAt(i) else all[i] = x
        c.srcs = all
        if (ui.nav.here.page == "grantread") host.grantAgain()
    }
    Sheet({ leave() }, if (book) w("RecordContent") else w("CheckIssuerLedger"), keys = {
        Leave(w("CfBack")) { leave() }
        Main(w("KitPickDone"), enabled = !bad && c.typed.trim().length > "https://".length) { put(Src(c.typed.trim().removePrefix("https://").trimEnd('/'), url = c.typed.trim())) }
    }) {
        FormCol { Field(w("SetPublish"), c.typed, { c.typed = it }, err = if (bad) w("FaultWhatRemoteNotHttps") else null, help = w("HttpsAddress"), tail = { Paste(c.typed) { c.typed = it } }) }
        Gap(8)
        Li(w("PickFile"), icon = Sym2.fileOpen, onClick = { act.pick { p -> if (p != null) put(Src(p.name, file = p)) } })
        Li(w("FolderPick"), icon = Sym.folderOpen, onClick = { act.pickFolder { p -> if (p != null) put(Src(p.name, file = p)) } })
        if (now != null) Li(w("KitRemove"), icon = Sym.delete, onClick = { put(null) })
    }
}

@Composable
fun TakeOutSheet(host: Host, act: MainActivity) {
    val ui = host.ui
    val c = ui.check
    val grant = ui.arg == "grant"
    val x = ui.snap("verify")?.obj("more")?.obj(if (grant) "grant" else "kit")
    val plan = x?.obj("takes")
    val from = if (grant) x?.text("takesFrom") else x?.text("path")
    val f = c.bad ?: ui.troubles["takeout"]
    val busy = c.taking
    fun leave() {
        c.bad = null
        ui.troubles.remove("takeout")
        ui.drop()
    }
    fun choose() = act.pickTree { t ->
        if (t == null) return@pickTree
        c.tree = t
        c.bad = null
        ui.troubles.remove("takeout")
        host.files.later { val n = host.files.treeName(t); host.main.post { c.into = n } }
    }
    fun go() {
        c.taking = true
        host.room("out") { out ->
            host.act("ExtractOriginals", "kit" to from, "to" to out, face = "takeout") { got ->
                if (!got.optBoolean("ok")) {
                    c.taking = false
                    host.run { e -> e.done(out) }
                    return@act
                }
                host.files.shelveInto(c.tree!!, File(out)) { n, raw ->
                    c.taking = false
                    host.run { e -> e.done(out) }
                    when {
                        n > 0 -> { ui.drop(); ui.say(Words.fill("SaidExtracted", "$n")) }
                        raw == null -> c.bad = Trouble("", w("FaultWhatExtractExists"), w("TakeOtherFolder"), "", "")
                        else -> c.bad = Trouble("", w("TakeFailed"), w("TakeOtherFolder"), raw, "")
                    }
                }
            }
        }
    }
    Sheet({ leave() }, w("DoExtract"), lock = busy, keys = {
        Leave(w("CfBack"), enabled = !busy) { leave() }
        if (f != null) Main(w("SwapFolder")) { choose() } else Main(if (busy) w("TakingOut") else w("ExtractGo"), enabled = c.tree != null && from != null, busy = busy) { go() }
    }) {
        ErrBox(f)
        val take = plan?.arr("take")?.objects().orEmpty()
        val left = plan?.arr("left")?.objects().orEmpty()
        KvRow(w("ExtractTo"), c.into.ifEmpty { w("PickNone") }, icon = Sym.folderOpen, onClick = { choose() })
        Sh(w("ExtractWill") + " " + Words.fill("ExtractCount", "${take.size}"))
        for (t in take) Li(middle(t.optString("name"), 34), if (t.optBoolean("renamed")) w("ExtractPackageName") else "", icon = Sym.description, swrap = true)
        if (left.isNotEmpty()) Sh(w("NotTakenOut"))
        for (t in left) Li(middle(t.optString("name"), 34), if (t.optBoolean("mismatch")) w("ExtractLeftMismatch") else w("ExtractLeftMissing"), icon = Sym.block, swrap = true)
    }
}
