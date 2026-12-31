package com.kaptonia.zikaron.app

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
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
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import java.io.File
import org.json.JSONObject

const val BADGE = "badge"

const val ADD = "add"

const val UP = "up"

@Composable
fun GapTips(host: Host, tips: List<JSONObject>, act: (JSONObject) -> Pair<String, () -> Unit>? = { null }) {
    for (t in tips) {
        val key = act(t) ?: if (t.text("go") == "net") w("CheckGoSettings") to { host.go(Place("net")) } else null
        Bann(t.optString("next"), t.optString("head"), bad = t.optBoolean("bad"), raw = t.optString("raw"), key = key?.first) { key?.second?.invoke() }
        Gap(8)
    }
}

@Composable
private fun HeldRow(host: Host, r: JSONObject) {
    val st = r.obj("state")
    val shade = st?.optString("shade")
    val more = host.ui.snap("held")?.obj("more")?.obj("rows")?.obj(r.optString("id").lowercase())
    val word = st?.optString("word").orEmpty().substringBefore(" · ")
    Li(middle(more?.optString("name") ?: r.optString("name"), 30), listOf(more?.optString("issuer") ?: r.optString("issuer"), r.optString("span")).filter { it.isNotEmpty() }.joinToString(" · "), icon = Sym2.approvalDelegation, swrap = true, onClick = { host.go(Place("heldone", r.optString("id"))) }, tr = if (shade == "ok" || word.isEmpty()) null else ({
        StateWord(json("word" to word, "bad" to (shade == "bad"), "run" to (shade == "blue")))
    }))
}

private fun LazyListScope.heldRows(host: Host, shown: JSONObject, more: JSONObject) {
    val rows = shown.arr("groups").objects().flatMap { it.arr("rows").objects() }
    if (host.ui.held.by != "issuer") return items(rows, key = { it.optString("id") }) { HeldRow(host, it) }
    val at = rows.associateBy { it.optString("id").lowercase() }
    for (g in more.arr("groups").objects()) {
        val ids = g.arr("ids").texts()
        item(key = "g" + ids.firstOrNull()) { Li(g.optString("name"), g.optString("said"), icon = Sym2.badge, subRed = g.optBoolean("bad")) }
        items(ids, key = { it }) { id -> at[id.lowercase()]?.let { HeldRow(host, it) } }
    }
    val loose = more.arr("loose").texts()
    if (loose.isNotEmpty()) item { Sh(w("U4NotChecked")) }
    items(loose, key = { it }) { id -> at[id.lowercase()]?.let { HeldRow(host, it) } }
}

@Composable
fun HeldPage(host: Host, act: MainActivity) {
    val ui = host.ui
    val h = ui.held
    val s = ui.snap("held")
    val shown = s?.obj("shown")
    val more = s?.obj("more")
    val run = more?.obj("review")
    val sub = if (run != null) w("ReviewingNow") + run.optInt("of").let { n -> if (n > 0) " ${run.optInt("done")} / $n" else "" } else more?.text("last")?.let { Words.fill("LastChecked", it) }.orEmpty()
    var menu by remember { mutableStateOf(false) }
    Shell(
        w("NavMyGrantsView"), sub, root = true,
        actions = {
            IconButton(onClick = { menu = true }) {
                Icon(Sym.moreVert, contentDescription = w("NavMore"))
                DropdownMenu(menu, { menu = false }) { DropdownMenuItem(text = { Text(w("RelicensedTitle")) }, onClick = { menu = false; host.go(Place("relicensed")) }) }
            }
        },
        under = { TabsRow(listOf("all" to w("U3FilterAll"), "issuer" to w("U4ByIssuer")), h.by) { h.by = it; host.look() } },
        fab = Fab(Sym.add, w("V2AddGrant")) { host.addHeld() },
        refresh = { host.act("ReviewVault") },
    ) {
        item {
            SearchBar(h.q, w("SearchVault"), { h.q = it; host.look() }, tail = { RangeKey(h.from, h.to) { a, b -> h.from = a; h.to = b; host.look() } })
            DateChip(h.from, h.to) { h.from = ""; h.to = ""; host.look() }
            Banner(host)
            for (b in shown?.arr("rejected")?.objects().orEmpty()) {
                Bann(w("U4RejectedNext"), b.optString("file"), bad = true, raw = b.optString("raw"))
                Gap(8)
            }
        }
        when (more?.optString("kind")) {
            null, "unread" -> item { LoadingBox(w("Reading")) }
            "none" -> item { EmptyBox(w("U4VaultEmpty"), Sym2.approvalDelegation) }
            "nohit" -> item { NoRow() }
            else -> heldRows(host, shown!!, more)
        }
    }
}

@Composable
fun LampRows(lamps: List<JSONObject>, all: Boolean) {
    for (l in lamps) if (all || l.optString("kind") == "bad") KvRow(l.optString("name"), l.text("state") ?: l.text("why").orEmpty().ifEmpty { w("AuditPass") }, red = l.optString("kind") == "bad", stack = false)
}

private fun Host.notesOf(id: String, m: JSONObject) {
    ui.held.note = m.text("note").orEmpty()
    ui.held.issuer = m.text("issuerNote").orEmpty()
    ui.ask("heldnotes", id)
}

@Composable
fun HeldNotesDialog(host: Host) {
    val ui = host.ui
    val h = ui.held
    val id = ui.dialogArg
    fun leave() {
        ui.dialog = ""
        h.note = ""
        h.issuer = ""
    }
    Tell(w("NotesHere"), { leave() }, leave = w("CfBack"), go = w("ReadNetSave"), onGo = {
        val (a, b) = h.note.trim() to h.issuer.trim()
        host.run { e -> e.setNotes(id, a, b) }
        leave()
        ui.say(w("SettingSaved"))
    }) {
        Column {
            Gap(8)
            Field(w("V2GrantNote"), h.note, { h.note = it })
            Gap(12)
            Field(w("V2IssuerNote"), h.issuer, { h.issuer = it })
        }
    }
}

@Composable
fun HeldOnePage(host: Host, act: MainActivity, id: String) {
    val ui = host.ui
    val s = ui.snap("held")
    val more = s?.obj("more")
    val x = s?.obj("shown")?.obj("detail")?.takeIf { it.optString("id").equals(id, ignoreCase = true) }
    val m = more?.obj("one")?.takeIf { x != null }
    val run = more?.obj("review") != null
    Shell(
        w("KindGrant"), if (run) w("ReviewingNow") else m?.text("last")?.let { Words.fill("LastChecked", it) }.orEmpty(),
        actions = { if (m != null) IconButton(onClick = { host.notesOf(id, m) }) { Icon(Sym.edit, contentDescription = w("NotesHere")) } },
        refresh = { host.act("ReviewVault") },
    ) {
        if (x == null || m == null) return@Shell item { if (more == null || more.optString("kind") == "unread") LoadingBox(w("Reading")) else EmptyBox(w("DetailGone"), Sym2.approvalDelegation) }
        item {
            Column(Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, top = 12.dp, bottom = 12.dp)) {
                Text(m.optString("name"), fontSize = 24.sp, lineHeight = 32.sp)
                Text(m.optString("issuer"), fontSize = 14.sp, lineHeight = 20.sp, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(top = 4.dp))
            }
            if (m.optBoolean("notMine")) {
                Bann(w("NotIssuedToMeNext"), w("NotIssuedToMe"), bad = true)
                Gap(8)
            }
            GapTips(host, m.arr("tips").objects()) { t ->
                if (t.optString("go") == "verify") w("V2TabCheckGrant") to { host.act("CopyGrantCode", "grant" to id) { got -> got.obj("answer")?.text("code")?.let { host.checkGrant("code" to it) } } } else null
            }
            KvRow(w("U3Window"), x.optString("span"), stack = false)
            KvRow(w("U4Remaining"), m.optString("left"), red = m.optBoolean("over"), stack = false)
            KvRow(w("U4RecordFirstAt"), m.text("first") ?: w("SetNotRead"), stack = false)
            KvRow(w("U4Upstream"), m.text("upName") ?: w("U4NoUpstream"), stack = false)
            m.text("doc")?.let { KvRow(w("U3TermsDoc"), middle(it, 28), stack = false) }
            val lamps = m.arr("lamps").objects()
            LampRows(lamps, false)
            if (lamps.isNotEmpty()) FoldRow(w("CheckResult"), x.obj("state")?.optString("word").orEmpty()) { LampRows(lamps, true) }
        }
        item {
            Sh(w("RecordActs"))
            Li(if (run) w("CheckingNow") else w("U4ReviewAll"), enabled = !run, onClick = { host.act("ReviewVault") }, lead = { if (run) Spin(24) else Icon(Sym.refresh, contentDescription = null, tint = MaterialTheme.colorScheme.onSurfaceVariant) })
            Li(w("V2MakeBadge"), icon = Sym.qrCode2, chev = true, onClick = { host.badge(id) })
            Li(w("V2ExportGrantFile"), icon = Sym.iosShare, chev = true, onClick = {
                host.leavePack()
                ui.lift("grantpack", id)
            })
            if (x.optBoolean("relicense") && !m.optBoolean("notMine")) Li(w("V2RelicenseOthers"), icon = Sym2.approvalDelegation, chev = true, onClick = { host.newGrant(m.optString("work"), m.optString("name"), id) })
            Li(w("UpstreamDirName"), m.text("dirName") ?: w("SetNone"), icon = Sym.folderOpen, chev = true, onClick = {
                ui.held.up = null
                ui.troubles.remove(UP)
                ui.lift("upstream", id)
            })
            m.text("explorer")?.let { url -> Li(w("OpenExplorer"), icon = Sym2.travelExplore, onClick = { host.openUrl(url) }, tr = { Icon(Sym.openInNew, contentDescription = null, tint = MaterialTheme.colorScheme.onSurfaceVariant) }) }
            FoldRow(w("SetEvidence")) {
                Long(w("U3Issuer"), x.optString("author"))
                Long(w("U4ToMe"), m.optString("grantee"))
                Long(w("DetailPick"), id)
                Long(w("ContentHash"), m.optString("work"))
                Long(w("U3TermsHash"), m.optString("terms"))
                more.text("hopsSaid")?.let { KvRow(w("U3Hops"), it) }
            }
        }
    }
}

fun Host.badge(id: String) {
    ui.held.badge()
    ui.lift("badge", id)
    makeBadge(id)
}

fun badgeName(id: String): String = "badge-${id.removePrefix("0x").take(10)}"

private fun Host.badgeOf(id: String): Boolean = ui.sheet == "badge" && ui.arg == id

private fun Host.makeBadge(id: String): Unit = room("out") { out ->
    act("ExportBadge", "grant" to id, "out" to out, face = BADGE) { got ->
        val paths = got.arr("paths").texts()
        val here = badgeOf(id)
        if (!got.optBoolean("ok") || paths.isEmpty() || !here) {
            run { e -> e.done(out) }
            if (!here) ui.troubles.remove(BADGE)
            if (!here && ui.sheet == "badge") makeBadge(ui.arg)
            return@act
        }
        ui.held.paths = paths
        act("CopyGrantCode", "grant" to id) { c -> if (badgeOf(id)) ui.held.text = c.obj("answer")?.text("code").orEmpty() }
    }
}

fun Host.leaveBadge() {
    ui.held.paths.firstOrNull()?.let { p -> run { e -> e.done(p) } }
    ui.held.badge()
    ui.troubles.remove(BADGE)
}

@Composable
fun BadgeSheet(host: Host) {
    val ui = host.ui
    val h = ui.held
    val id = ui.arg
    val x = ui.snap("held")?.obj("more")?.obj("one")
    val name = x?.optString("name").orEmpty()
    val f = ui.troubles[BADGE]
    val ready = h.text.isNotEmpty()
    val big = ready && uniffi.zikaron_mobile.qrTrouble(h.text) != null
    val file = badgeName(id)
    fun picture(then: (File) -> Unit) = host.files.later {
        val at = File(host.files.fresh(), "$file.png")
        runCatching { at.outputStream().use { out -> qrPicture(h.text, name, emptyList())?.compress(android.graphics.Bitmap.CompressFormat.PNG, 100, out) } }.onSuccess { host.main.post { then(at) } }.onFailure { e -> host.main.post { host.trouble(Trouble("", w("FileUnsaved"), w("FaultNextNonceUsed"), e.message ?: e.toString(), "")) } }
    }
    fun leave() {
        ui.drop()
        host.leaveBadge()
    }
    val fix = f?.let { host.fixOf(it) }
    Sheet({ leave() }, if (ready) w("BadgeTitle") else w("V2MakeBadge"), keys = {
        Leave(w("CfBack")) { leave() }
        when {
            big -> Main(w("V2ExportGrantFile")) {
                leave()
                host.leavePack()
                ui.lift("grantpack", id)
            }
            ready -> Main(w("V2CopyCode")) { host.copy(h.text) }
            else -> Main(if (f == null) w("MakingNow") else fix?.first ?: w("U3Retry"), busy = f == null) { if (fix != null) { leave(); fix.second() } else host.badge(id) }
        }
    }) {
        when {
            f != null -> ErrBox(f)
            !ready -> LoadingBox(w("BadgeMaking"))
            big -> EmptyBox(w("Tail088"), Sym.qrCode2, w("UseExportInstead"))
            else -> {
                Column(Modifier.fillMaxWidth().padding(horizontal = 24.dp).clickable(onClickLabel = w("SeeWhole")) { ui.cover(Place("bigcode", listOf(name, h.text).joinToString("\n"))) }, horizontalAlignment = Alignment.CenterHorizontally) {
                    QrCode(h.text, 280, name = name)
                    Text(name, fontSize = 16.sp, lineHeight = 24.sp, modifier = Modifier.padding(top = 8.dp, bottom = 8.dp))
                }
                x?.obj("badge")?.let { KvRow(w("U3Hops"), it.optString("hops")) }
                Li(w("PhoneShare"), icon = Sym.share, onClick = { picture { f2 -> host.files.share(f2, "image/png") } })
                Li(w("SaveQrImage"), icon = Sym.download, onClick = { picture { f2 -> host.storeFile(f2) { ui.say(w("ImageSaved")) } } })
                h.paths.firstOrNull { it.endsWith(".txt") }?.let { t -> Li(w("SaveTextFile"), icon = Sym.description, onClick = { host.storeFile(File(t), "$file.txt") { ui.say(w("FileSaved")) } }) }
            }
        }
    }
}

@Composable
fun UpstreamSheet(host: Host, act: MainActivity) {
    val ui = host.ui
    val h = ui.held
    val id = ui.arg
    val had = ui.snap("held")?.obj("more")?.obj("one")?.text("dirName")
    val busy = ui.busy(UP)
    fun drop(p: Picked?) {
        if (p != null) host.run { e -> e.done(p.file.path) }
    }
    fun leave() {
        drop(h.up)
        h.up = null
        ui.troubles.remove(UP)
        ui.drop()
    }
    fun save(path: String) = host.act("SetUpstream", "grant" to id, "dir" to path, face = UP) { got ->
        if (!got.optBoolean("ok")) return@act
        h.up = null
        ui.drop()
        host.act("ReviewVault")
    }
    fun take(p: Picked?) {
        if (p == null) return
        drop(h.up)
        h.up = p
    }
    Sheet({ leave() }, w("UpstreamDirName"), lock = busy, keys = {
        Leave(w("CfBack"), enabled = !busy) { leave() }
        Main(w("DoSetUpstream"), enabled = h.up != null, busy = busy) { h.up?.let { save(it.file.path) } }
    }) {
        ErrBox(ui.troubles[UP])
        (h.up?.name ?: had)?.let { KvRow(w("PickedNow"), middle(it, 28), stack = false) }
        Li(w("FolderPick"), icon = Sym.folderOpen, enabled = !busy, onClick = { act.pickFolder("up") { take(it) } })
        Li(w("PickKitOrGrant"), icon = Sym2.folderZip, enabled = !busy, onClick = { act.pick("up") { take(it) } })
        if (had != null) Li(w("PickClear"), icon = Sym.close, enabled = !busy, onClick = { save("") })
    }
}

fun Host.addHeld(code: String = "", file: Picked? = null) {
    leaveAdd()
    ui.held.code = code
    ui.held.file = file
    go(Place("addheld"))
}

fun Host.leaveAdd() {
    ui.held.file?.let { f -> run { e -> e.done(f.file.path) } }
    ui.held.add()
    ui.troubles.remove(ADD)
}

@Composable
fun AddHeldPage(host: Host, act: MainActivity) {
    val ui = host.ui
    val h = ui.held
    val seen = ui.snap("held")?.obj("more")?.obj("add")
    val busy = ui.busy(ADD)
    val f = ui.troubles[ADD]
    val file = h.file
    val bad = file != null && seen?.optString("kind") == "bad"
    fun typed(v: String) {
        h.code = v
        ui.troubles.remove(ADD)
    }
    fun take(id: String) {
        val (note, who) = h.note.trim() to h.issuer.trim()
        host.leaveAdd()
        if (note.isNotEmpty() || who.isNotEmpty()) host.run { e ->
            val was = JSONObject(e.snapshot("held", json("open" to id).toString())).obj("more")?.obj("one")
            e.setNotes(id, note.ifEmpty { was?.text("note").orEmpty() }, who.ifEmpty { was?.text("issuerNote").orEmpty() })
        }
        ui.nav.swap(Place("heldone", id))
        host.look()
        host.act("ReviewVault")
    }
    fun go() {
        if (file != null) host.act("ImportGrant", "path" to file.file.path, face = ADD) { got -> got.obj("answer")?.text("grant")?.takeIf { got.optBoolean("ok") }?.let(::take) }
        else host.scan(h.code, "grant") { got ->
            if (got.optString("kind") == "no") host.fail(ADD, Trouble("", got.optString("said"), w("FaultNextPayloadRefused"), "", ""))
            else host.act("ImportGrant", "code" to got.optString("code"), face = ADD) { a -> a.obj("answer")?.text("grant")?.takeIf { a.optBoolean("ok") }?.let(::take) }
        }
    }
    Shell(w("V2AddGrant"), held = busy, foot = { FootBar { Main(if (busy) w("CheckingNow") else w("V2AddGrantGo"), enabled = !bad && (file != null || h.code.isNotBlank()), busy = busy) { go() } } }) {
        item {
            Banner(host)
            if (f != null) {
                val kit = f.code == "ADDRESSED_ELSEWHERE" && file != null
                ErrBox(f, key = if (kit) w("V2TabVerifyWork") else null) {
                    if (kit) {
                        h.file = null
                        host.checkKit(file!!)
                    }
                }
            }
            FormCol {
                if (file == null) Field(w("U3CheckPaste"), h.code, { typed(it) }, enabled = !busy, rows = 4, mono = h.code.isNotEmpty(), help = if (h.code.startsWith("zikaron-grant:")) w("V2CodeCarriesNoLedger") else "", tail = {
                    androidx.compose.foundation.layout.Row {
                        if (h.code.isNotEmpty()) IconButton(onClick = { typed("") }) { Icon(Sym.close, contentDescription = w("PickClear")) } else {
                            IconButton(onClick = { act.pasted()?.let { typed(it) } }) { Icon(Sym.contentPaste, contentDescription = w("MenuPaste")) }
                            IconButton(onClick = { startScan(host, act, "grant") { got -> typed(got.optString("code")) } }) { Icon(Sym.qrCodeScanner, contentDescription = w("ScanWord")) }
                        }
                    }
                })
                if (h.code.isEmpty()) {
                    PickField(w("GrantFileRow"), file?.let { middle(it.name, 30) }.orEmpty(), if (file == null) Sym2.fileOpen else Sym.close, enabled = !busy, hint = w("PickFile"), err = if (bad) listOf(seen?.optString("said"), seen?.text("next")).filterNotNull().joinToString("") else null) {
                        if (file != null) host.leaveAdd() else act.pick { p -> h.file = p; host.look() }
                    }
                    if (file != null && !bad) KeySay(if (seen?.optString("kind") == "ok") seen.optString("said") else w("CheckingNow"))
                }
            }
            Sh(w("NotesHere"))
            FormCol(0) {
                Field(w("GrantNoteOptional"), h.note, { h.note = it }, enabled = !busy)
                Field(w("IssuerNoteOptional"), h.issuer, { h.issuer = it }, enabled = !busy)
            }
        }
    }
}

@Composable
fun HeldDirSheet(host: Host, act: MainActivity) {
    val ui = host.ui
    val h = ui.held
    val busy = ui.busy(ADD)
    val f = ui.troubles[ADD]
    val done = h.said.isNotEmpty()
    fun leave() {
        h.dir?.let { d -> host.run { e -> e.done(d.file.path) } }
        h.dir = null
        h.said = ""
        h.left = emptyList()
        ui.troubles.remove(ADD)
        ui.drop()
    }
    Sheet({ leave() }, if (done) w("ImportResult") else w("V2ImportGrantDir"), lock = busy, keys = {
        if (done) Main(w("WizFinish")) { leave() } else {
            Leave(w("CfBack"), enabled = !busy) { leave() }
            Main(if (busy) w("ImportingNow") else w("V2ImportGrantDirGo"), enabled = h.dir != null, busy = busy) {
                host.act("ImportGrantDir", "dir" to h.dir!!.file.path, face = ADD) { got ->
                    if (!got.optBoolean("ok")) return@act
                    val left = got.arr("left").objects()
                    host.act("ReviewVault")
                    if (left.isEmpty()) return@act leave()
                    h.left = left
                    h.said = Words.fill("SaidHeldPartlyShort", "${got.obj("answer")?.arr("held")?.length() ?: 0}", "${left.size}")
                }
            }
        }
    }) {
        if (done) {
            Text(h.said, fontSize = 16.sp, lineHeight = 24.sp, modifier = Modifier.padding(horizontal = 24.dp, vertical = 8.dp))
            for (x in h.left) Li(middle(x.optString("name"), 34), x.optString("why"), icon = Sym.error, swrap = true)
            return@Sheet
        }
        ErrBox(f)
        Li(w("Folder"), h.dir?.name ?: w("PickNone"), icon = Sym2.folder, enabled = !busy, onClick = { act.pickFolder { p -> if (p != null) { h.dir = p; ui.troubles.remove(ADD) } } }, tr = { TailText(if (h.dir == null) w("KitPickOpen") else w("U3TermsSwap")) })
    }
}

@Composable
fun RelicensePage(host: Host, act: MainActivity, id: String) {
    val ui = host.ui
    val s = ui.snap("held")
    val r = s?.obj("shown")?.obj("relicense")
    val more = s?.obj("more")?.obj("relicense")
    val stop = r?.text("stop")
    Shell(w("U4RelicenseTitle"), foot = if (r == null || stop != null) null else ({ GrantFoot(host) })) {
        if (r == null) return@Shell item { LoadingBox() }
        item {
            Banner(host)
            KvRow(w("U3Issuer"), more?.optString("issuer") ?: r.optString("issuer"))
            KvRow(w("U4WindowCap"), r.optString("span"), stack = false)
            Gap(8)
            when (stop) {
                "key" -> Bann(w("U4NeedKeyNext"), w("U4NeedKeyWhat"), key = w("U4GoKeys")) { host.wizardAt(2) }
                "genesis" -> Bann(w("NeedLedgerRelicense"), w("U4NeedLedgerWhat"), key = w("WizGenesisTitle")) { host.wizardAt(4) }
                "fetch" -> Bann("", r.optString("stopSaid"), key = w("DoFetchLedger")) { host.go(Place("restore")) }
                else -> {
                    val n = more?.optInt("waits") ?: 0
                    if (n > 0) Li(Words.fill("U4RecentQueued", "$n"), icon = Sym.schedule, chev = true, onClick = { host.go(Place("relicensed")) })
                    GrantFields(host, act, more?.optString("name") ?: r.optString("name"))
                }
            }
        }
    }
}
