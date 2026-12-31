package com.kaptonia.zikaron.app

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import java.io.File
import org.json.JSONObject

const val REVOKE = "revoke"

const val PACK = "pack"

const val MOVE = "move"

fun Host.fixOf(f: Trouble): Pair<String, () -> Unit>? = when (f.go) {
    "net" -> w("GoNet") to { go(Place("net")) }
    "identity" -> w("GoIdentity") to { go(Place("identity")) }
    "idkeys" -> w("GoIdKeys") to { go(Place("keys")) }
    "data" -> w("DoFetchLedger") to { go(Place("restore")) }
    "copy" -> if (f.with.isEmpty()) null else w("IdDoCopy") to { copy(f.with) }
    else -> null
}

@Composable
fun Broken(host: Host, f: Trouble?, before: () -> Unit = {}) {
    val fix = f?.let { host.fixOf(it) }
    ErrBox(f, key = fix?.first) {
        before()
        fix?.second?.invoke()
    }
}

private fun whom(r: JSONObject?, address: String): String = r?.text("label") ?: shortHex(address)

@Composable
private fun GrantRow(host: Host, r: JSONObject, m: JSONObject?, going: Boolean, sub: Boolean) {
    val st = r.obj("state")
    val chain = r.obj("onChain")
    val live = st?.optString("kind") == "live"
    val bad = st?.optString("kind") == "unnoticed"
    val up = m?.text("up")
    val tail = when {
        going -> json("word" to w("RevokingNow"), "run" to true)
        !live -> json("word" to st?.optString("word"), "bad" to bad)
        up != null -> json("word" to up, "bad" to true)
        chain?.optString("shade") != "ok" -> json("word" to chain?.optString("word"), "run" to (chain?.optString("shade") == "blue"), "bad" to (chain?.optString("shade") == "bad"))
        m?.optBoolean("superseded") == true -> json("word" to w("GrantReplacedBy"))
        else -> null
    }
    val left = m?.text("left")
    val name = m?.text("name")?.takeIf { sub } ?: r.text("link") ?: m?.text("name") ?: r.optString("work")
    Li(middle(name, 30), listOfNotNull(whom(m, r.optString("grantee")), left ?: r.optString("span")).joinToString(" · "), icon = Sym2.approvalDelegation, swrap = true, onClick = { host.go(Place("grant", r.optString("id"))) }, tr = if (tail == null) null else ({ StateWord(tail) }))
}

@Composable
fun GrantsPage(host: Host, sub: Boolean) {
    val ui = host.ui
    val d = ui.deal
    val s = ui.snap("grants")
    val shown = s?.obj("shown")
    val more = s?.obj("more")
    val write = ui.shell?.has("mayWrite") != true
    val moving = more?.optBoolean("moving") == true && ui.busy(MOVE)
    Shell(
        if (sub) w("RelicensedTitle") else w("KindGrant"), root = !sub,
        fab = if (sub) null else Fab(Sym.add, w("V2NewGrant")) { host.newGrant() },
        refresh = { host.refreshAll() },
    ) {
        item {
            SearchBar(d.q, w("SearchGrants"), { d.q = it; host.look() }, tail = { RangeKey(d.from, d.to) { a, b -> d.from = a; d.to = b; host.look() } })
            DateChip(d.from, d.to) { d.from = ""; d.to = ""; host.look() }
            Banner(host)
        }
        val kind = more?.optString("kind")
        if (kind == null || kind == "unread") return@Shell item { LoadingBox(w("TaskGrants")) }
        if ((shown!!.has("migrate") || moving) && d.q.isEmpty() && d.from.isEmpty()) item {
            Li(w("MigrateTitle"), icon = Sym2.moveUp, enabled = write && !moving, chev = !moving, onClick = { host.act("MigrateGrants", face = MOVE) }, tr = { if (moving) StateWord(json("word" to w("SetMigrating"), "run" to true)) else TailText(shown.optString("migrate")) })
            Broken(host, ui.troubles[MOVE])
            Gap(8)
        }
        when (kind) {
            "none" -> item { EmptyBox(w("U3NoGrants"), Sym2.approvalDelegation) }
            "nohit" -> item { NoRow() }
            else -> items(shown.arr("rows").objects(), key = { it.optString("id") }) { r ->
                val id = r.optString("id")
                GrantRow(host, r, more.obj("rows")?.obj(id), more.obj("revoking")?.optString("id").equals(id, ignoreCase = true), sub)
            }
        }
    }
}

private fun Host.revoke(id: String) {
    ui.deal.case = ""
    ui.deal.caseName = ""
    ui.troubles.remove(REVOKE)
    ui.lift("revoke", id)
    look()
}

private fun Host.codeOf(id: String, then: (String) -> Unit) = act("CopyGrantCode", "grant" to id) { got -> got.obj("answer")?.text("code")?.let(then) }

private fun Host.pack(id: String) {
    leavePack()
    ui.lift("grantpack", id)
}

fun Host.leavePack() {
    val d = ui.deal
    val made = d.made
    if (d.seal && made != null) run { e -> e.done(made.file.path) }
    d.made = null
    d.original = false
    d.seal = false
    ui.troubles.remove(PACK)
}

@Composable
fun GrantPage(host: Host, act: MainActivity, id: String) {
    val ui = host.ui
    val s = ui.snap("grants")
    val x = s?.obj("shown")?.obj("detail")?.takeIf { it.optString("id").equals(id, ignoreCase = true) }
    val m = s?.obj("more")?.obj("one")?.takeIf { x != null }
    val rv = s?.obj("more")?.obj("revoking")?.takeIf { it.optString("id").equals(id, ignoreCase = true) }
    val write = ui.shell?.has("mayWrite") != true
    Shell(w("KindGrant"), refresh = { host.refreshAll() }, foot = if (x == null) null else ({
        FootBar {
            Second(w("V2ExportGrantFile")) { host.pack(id) }
            Main(w("V2CopyCode")) { host.codeOf(id) { host.copy(it) } }
        }
    })) {
        if (x == null || m == null) return@Shell item { if (s?.obj("more")?.optString("kind").orEmpty() in listOf("", "unread")) LoadingBox(w("TaskGrants")) else EmptyBox(w("GrantNotHere"), Sym2.approvalDelegation) }
        val badge = m.optString("badge")
        val gone = m.optBoolean("superseded")
        val one = m.obj("one")
        item {
            Banner(host)
            Column(Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, top = 12.dp, bottom = 8.dp)) {
                Text(m.optString("name"), fontSize = 24.sp, lineHeight = 32.sp)
                if (rv != null) StateWord(json("word" to w("RevokingNow"), "run" to true), small = false)
                else if (badge != "unnoticed") Text(listOfNotNull(m.optString("badgeSaid"), m.text("left")).joinToString(" · "), fontSize = 14.sp, lineHeight = 20.sp, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(top = 4.dp))
            }
            if (badge == "unnoticed" && rv == null) {
                Bann(w("SaidNotNoticed"), bad = true, key = if (write) w("Resend") else null) { host.revoke(id) }
                Gap(8)
            }
            m.text("up")?.let { Bann(it, bad = true); Gap(8) }
        }
        item {
            KvRow(w("U3ToWhom"), whom(m, m.optString("grantee")), copy = m.optString("grantee"), stack = false)
            val span = m.obj("window")
            KvRow(w("U3Window"), span?.optString("said") ?: w("CountdownNoWindow"), sub = span?.optString("for").orEmpty(), stack = if (span == null) false else null)
            val on = x.obj("onChain")
            val first = one?.text("first")
            if (first != null) KvRow(w("U4RecordFirstAt"), first, stack = false)
            else KvRow(w("NavAnchoring"), "", stack = false, value = { StateWord(on?.obj("state")?.let { json("word" to it.optString("word"), "run" to (it.optString("shade") == "blue"), "bad" to (it.optString("shade") == "bad")) }) })
            if (first == null && on?.optBoolean("send") == true) Box(Modifier.fillMaxWidth().padding(horizontal = 16.dp), contentAlignment = Alignment.CenterEnd) { SmallKey(w("U3SendNow"), enabled = ui.shell?.obj("maySend")?.optBoolean("ok") == true) { host.sendAll() } }
            val work = m.text("workEntry")
            KvRow(w("U3Work"), middle(m.optString("name"), 28), icon = if (work == null) null else Sym.chevronRight, onClick = if (work == null) null else ({ host.go(Place("work", work)) }), stack = false)
            KvRow(w("ExclusiveMark"), x.optString("exclusive"))
            KvRow(w("U3TermsDoc"), m.text("doc")?.let { middle(it, 28) } ?: w("TermsTyped"), stack = false)
            m.text("scope")?.let { KvRow(w("U3ScopeNote"), it) }
            x.obj("other")?.let { o ->
                val to = o.text("id")
                KvRow(o.optString("label"), o.optString("said"), icon = if (to == null) null else Sym.chevronRight, onClick = if (to == null) null else ({ host.go(Place("grant", to)) }))
            }
        }
        item {
            Sh(w("RecordActs"))
            Li(w("GrantCodeQr"), icon = Sym.qrCode2, chev = true, onClick = {
                ui.deal.code = ""
                ui.lift("grantqr", id)
                host.codeOf(id) { if (ui.sheet == "grantqr" && ui.arg == id) ui.deal.code = it }
            })
            if (m.optBoolean("renews") && rv == null) Li(w("Renew"), icon = Sym2.moreTime, chev = true, enabled = write, onClick = { host.renew(id) })
            val told = ui.deal.told[id] == true
            Li(w("DoReadStory"), if (told) x.text("history") ?: w("Reading") else "", icon = Sym2.history, swrap = true, onClick = {
                ui.deal.told[id] = true
                host.act("ReadStory", "grant" to id)
            })
            if (rv != null) Li(w("PageRevoke"), icon = Sym.block, chev = true, onClick = { ui.lift("revoke", id) })
            else if (badge != "revoked" && badge != "unnoticed") Li(w("PageRevoke"), icon = Sym.block, enabled = write, onClick = { host.revoke(id) })
            val txs = one?.arr("txs")?.objects().orEmpty()
            txs.lastOrNull { it.has("url") }?.let { t -> Li(w("OpenExplorer"), icon = Sym2.travelExplore, onClick = { host.openUrl(t.optString("url")) }, tr = { Icon(Sym.openInNew, contentDescription = null, tint = MaterialTheme.colorScheme.onSurfaceVariant) }) }
            FoldRow(w("SetEvidence")) {
                Long(w("U3ToWhom"), m.optString("grantee"))
                Long(w("ContentHash"), m.optString("work"))
                Long(w("U3TermsHash"), m.optString("terms"))
                m.text("upstream")?.let { Long(w("U4Upstream"), it) }
                Long(w("DetailPick"), id)
                one?.let { o ->
                    KvRow(w("V2RecordNo"), o.optString("no"))
                    Long(w("EntryAuthor"), o.optString("author"))
                    o.text("prev")?.let { Long(w("EntryPrev"), it) }
                    o.text("rawType")?.let { KvRow(w("U3TypeAsWritten"), it, mono = true) }
                    KvRow(w("CanonBytes"), "${o.optLong("bytes")}")
                }
                for (t in txs) Long(Words.fill("TxOnChain", t.optString("chain")), t.optString("tx"))
            }
        }
    }
}

@Composable
fun GrantQrSheet(host: Host, act: MainActivity) {
    val ui = host.ui
    val id = ui.arg
    val name = ui.snap("grants")?.obj("more")?.obj("one")?.optString("name").orEmpty()
    CodeSheet(host, w("GrantCodeQr"), name, ui.deal.code, "${badgeName(id)}.png", w("CodeNoLedger")) { host.pack(id) }
}

@Composable
fun CodeSheet(host: Host, title: String, name: String, code: String, file: String, say: String, instead: () -> Unit) {
    val ui = host.ui
    val big = code.isNotEmpty() && uniffi.zikaron_mobile.qrTrouble(code) != null
    fun picture(then: (File) -> Unit) = host.files.later {
        val at = File(host.files.fresh(), fileName(file))
        runCatching { at.outputStream().use { out -> qrPicture(code, name, listOf(say))?.compress(android.graphics.Bitmap.CompressFormat.PNG, 100, out) } }.onSuccess { host.main.post { then(at) } }.onFailure { x -> host.main.post { host.trouble(Trouble("", w("FileUnsaved"), w("FaultNextNonceUsed"), x.message ?: x.toString(), "")) } }
    }
    Sheet({ ui.drop() }, title, middle(name, 40), keys = {
        Leave(w("CfBack")) { ui.drop() }
        if (big) Main(w("V2ExportGrantFile")) { instead() }
        else {
            Second(w("SaveImage"), icon = Sym.download, enabled = code.isNotEmpty()) { picture { f -> host.storeFile(f) { ui.say(w("ImageSaved")) } } }
            Main(w("PhoneShare"), icon = Sym.share, enabled = code.isNotEmpty()) { picture { f -> host.files.share(f, "image/png") } }
        }
    }) {
        when {
            code.isEmpty() -> LoadingBox()
            big -> EmptyBox(w("Tail088"), Sym.qrCode2, w("UseExportInstead"))
            else -> Column(Modifier.fillMaxWidth().padding(horizontal = 24.dp), horizontalAlignment = Alignment.CenterHorizontally) {
                QrCode(code, 320, name = name)
                Text(say, fontSize = 14.sp, lineHeight = 20.sp, color = MaterialTheme.colorScheme.onSurfaceVariant, textAlign = TextAlign.Center, modifier = Modifier.padding(top = 12.dp))
            }
        }
    }
}

@Composable
fun GrantPackSheet(host: Host) {
    val ui = host.ui
    val d = ui.deal
    val held = ui.role == "grantee" && ui.nav.here.page == "heldone"
    val id = ui.arg
    val m = if (held) ui.snap("held")?.obj("more")?.obj("one") else ui.snap("grants")?.obj("more")?.obj("one")
    val name = if (held) ui.snap("held")?.obj("more")?.obj("one")?.optString("name").orEmpty() else m?.optString("name").orEmpty()
    val grantee = m?.optString("grantee").orEmpty()
    val o = if (held) null else m?.obj("original")
    val busy = ui.busy(PACK)
    val f = ui.troubles[PACK]
    val made = d.made
    fun leave() {
        host.leavePack()
        ui.drop()
    }
    fun export(original: String, to: String, over: () -> Unit) = host.act("ExportGrantFile", "id" to id, "to" to to, "original" to original, "sealTo" to if (d.seal) grantee else "", face = PACK) { got ->
        over()
        got.text("path")?.takeIf { got.optBoolean("ok") }?.let { p -> d.made = Picked(File(p).name, File(p), File(p).length()) }
    }
    fun begin() {
        ui.troubles.remove(PACK)
        ui.working[PACK] = true
        host.files.later {
            runCatching {
                val e = host.engine ?: throw java.io.IOException("the engine is not up")
                val to = if (d.seal) e.room("out") else ""
                val from = if (d.original && o != null) host.files.originalFile(o.optString("content")) else null
                host.main.post { export(from?.path.orEmpty(), to) { from?.let { x -> host.run { e2 -> e2.done(x.path) } } } }
            }.onFailure { x ->
                host.main.post {
                    ui.working.remove(PACK)
                    host.fail(PACK, Trouble("", w("OriginalShut"), w("FaultNextNonceUsed"), host.raw(x), ""))
                }
            }
        }
    }
    val fix = f?.let { host.fixOf(it) }
    Sheet({ leave() }, if (made != null) w("GrantPackageOut") else if (f != null) w("NotExported") else w("V2ExportGrantFile"), middle(name, 40), lock = busy, keys = {
        if (made != null) {
            Second(w("ReadNetSave")) { host.storeFile(made.file) { ui.say(w("FileSaved")) } }
            Main(w("PhoneShare"), icon = Sym.share) { host.files.share(made.file) }
        } else {
            Leave(w("CfBack"), enabled = !busy) { leave() }
            Main(if (busy) w("PhoneExporting") else fix?.first ?: if (f != null) w("U3Retry") else w("IdExportGroup"), busy = busy) { if (fix != null) { leave(); fix.second() } else begin() }
        }
    }) {
        if (made != null) {
            Li(made.name, listOf(size(made.bytes), if (d.seal) w("SealedMark") else "").filter { it.isNotEmpty() }.joinToString(" · "), icon = Sym2.folderZip, wrap = true)
            return@Sheet
        }
        ErrBox(f)
        if (f != null) Gap(8)
        if (!held) {
            val ok = o?.optBoolean("ok") == true
            Tog(w("GrantPkgOriginal"), d.original && ok, s = if (ok) listOfNotNull(o?.text("name")?.let { middle(it, 28) }, o?.text("size")).joinToString(" · ") else o?.text("why").orEmpty(), enabled = ok && !busy) { d.original = it; ui.troubles.remove(PACK) }
        }
        Tog(w("GrantPkgSealed"), d.seal, s = whom(m, grantee), enabled = !busy) { d.seal = it; ui.troubles.remove(PACK) }
    }
}

@Composable
fun RevokeSheet(host: Host, act: MainActivity) {
    val ui = host.ui
    val d = ui.deal
    val id = ui.arg
    val more = ui.snap("grants")?.obj("more")
    val one = more?.obj("one")
    val r = ui.snap("send")?.obj("shown")?.obj("revoke")
    val rv = more?.obj("revoking")?.takeIf { it.optString("id").equals(id, ignoreCase = true) }
    val busy = ui.busy(REVOKE) || rv != null
    val f = ui.troubles[REVOKE]
    val again = one?.optString("badge") == "unnoticed"
    val sends = one?.optBoolean("sends") == true || again
    val wrong = d.case.isNotEmpty() && !Regex("0x[0-9a-f]{64}").matches(d.case)
    LaunchedEffect(one?.optString("badge")) { if (one?.optString("badge") == "revoked") ui.drop() }
    fun leave() {
        ui.troubles.remove(REVOKE)
        ui.drop()
    }
    Sheet({ leave() }, if (busy) w("U3RevokeTitle") else if (again) w("ResendNotice") else if (f != null) w("NotRevoked") else w("U3RevokeTitle"), keys = {
        if (busy) {
            Leave(w("ToastClose")) { ui.drop() }
            Main(w("RevokingNow"), busy = true) {}
        } else {
            Leave(w("CfBack")) { leave() }
            val fix = f?.takeIf { it.go != "copy" }?.let { host.fixOf(it) }
            Main(fix?.first ?: if (again) w("Resend") else if (f != null) w("U3Retry") else w("U3RevokeGo"), enabled = !wrong, red = !again && fix == null) {
                if (fix != null) {
                    leave()
                    return@Main fix.second()
                }
                host.act("Revoke", "grant" to id, "case" to d.case, face = REVOKE) { got ->
                    if (got.optBoolean("ok") && (got.optBoolean("withdrawn") || !sends)) {
                        if (ui.sheet == "revoke") ui.drop()
                        if (ui.shell?.optBoolean("auto") == true && !sends) host.sendOnce()
                    }
                }
            }
        }
    }) {
        if (busy && sends) {
            val at = rv?.optInt("step") ?: 0
            Column(Modifier.padding(horizontal = 24.dp)) {
                Steps(listOf("StageReadChain", "RevokeStepWrite", "RevokeStepNotice").mapIndexed { i, k -> StepRow(w(k), if (i < at) "done" else if (i == at) "now" else "todo") })
            }
            return@Sheet
        }
        if (again && f == null) {
            Bann(w("SaidNotNoticed"), bad = true)
            Gap(8)
        }
        if (f != null) {
            ErrBox(f, key = if (f.go == "copy" && f.with.isNotEmpty()) w("IdDoCopy") else null) { host.copy(f.with) }
            Gap(8)
        }
        KvRow(w("U3Work"), middle(r?.optString("record") ?: one?.optString("name").orEmpty(), 30), stack = false)
        KvRow(w("U3OldWindow"), r?.optString("window").orEmpty(), stack = false)
        KvRow(w("U3ToWhom"), whom(one, one?.optString("grantee").orEmpty()), stack = false)
        r?.text("also")?.let { Column(Modifier.padding(horizontal = 20.dp, vertical = 4.dp)) { KeySay(it) } }
        if (sends) Column(Modifier.padding(horizontal = 20.dp, vertical = 4.dp)) { KeySay(w("RevokePays")) }
        if (!again) FormCol {
            Field(w("CaseOptional"), d.case, { d.case = packed(it); d.caseName = "" }, rows = if (d.case.length > 26) 3 else 1, mono = d.case.isNotEmpty(), err = if (wrong) w("FaultWhatContentShape") else null, help = d.caseName, tail = {
                if (d.case.isNotEmpty()) IconButton(onClick = { d.case = ""; d.caseName = "" }) { Icon(Sym.close, contentDescription = w("PickClear")) }
                else IconButton(onClick = {
                    act.pick { p ->
                        if (p != null) host.files.later {
                            val got = uniffi.zikaron_mobile.fileHash(p.file.path)
                            host.engine?.done(p.file.path)
                            host.main.post { if (got == null) ui.say(w("FileUnread"), w("FileUnreadNext"), bad = true) else { d.case = got.hash; d.caseName = p.name } }
                        }
                    }
                }) { Icon(Sym2.fileOpen, contentDescription = w("PickFile")) }
            })
        }
    }
}
