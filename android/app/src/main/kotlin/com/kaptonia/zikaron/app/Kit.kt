package com.kaptonia.zikaron.app

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Checkbox
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import java.io.File
import org.json.JSONArray
import org.json.JSONObject

const val KIT = "kit"

const val PUBLISH = "publish"

const val CLEAN = "clean"

fun Host.newKit(ids: List<String> = emptyList()) {
    leaveKit()
    ui.pack.ids = ids
    go(Place("kitnew"))
}

fun Host.leaveKit() {
    ui.pack.att.forEach(::drop)
    ui.pack.blank()
    ui.troubles.remove(KIT)
}

private class One(val id: String, val content: String, val name: String, val said: String, val out: Boolean, val more: JSONObject)

private fun ones(p: Pack, more: JSONObject?): List<One> {
    val used = HashMap<String, Int>()
    return more?.arr("originals")?.objects().orEmpty().map { m ->
        val o = m.obj("original")
        val name = o?.text("name") ?: m.optString("name")
        val n = (used[name] ?: 0) + 1
        used[name] = n
        val shown = if (n == 1) name else name.replace(Regex("(\\.[^.]*)?$")) { " ($n)" + it.value }
        val id = m.optString("id")
        val here = m.optBoolean("here")
        val out = !here || id in p.off || (m.optBoolean("large") && id !in p.back)
        One(id, o?.optString("content").orEmpty(), shown, m.text("why").orEmpty(), out, m)
    }
}

private fun bytesOf(all: List<One>): Long = all.filter { !it.out }.sumOf { it.more.optLong("bytes") }

fun size(bytes: Long): String = uniffi.zikaron_mobile.sizeSaid(bytes.toULong())

@Composable
private fun RowScopeX(say: String, go: () -> Unit) = IconButton(onClick = go) { Icon(Sym.close, contentDescription = say, tint = MaterialTheme.colorScheme.onSurfaceVariant) }

@Composable
fun NewKitPage(host: Host, act: MainActivity) {
    val ui = host.ui
    val p = ui.pack
    val s = ui.snap("kit")
    val shown = s?.obj("shown")
    val more = s?.obj("more")
    val all = ones(p, more)
    val gone = all.filter { it.out && it.more.optBoolean("here") }
    val attached = shown?.arr("attached")?.objects().orEmpty()
    val trouble = shown?.text("trouble")
    val loading = more == null || more.optBoolean("loading")
    fun put(set: () -> Unit) {
        set()
        host.look()
    }
    val why = when {
        attached.any { it.optBoolean("blocked") } -> w("LandBadPathSay")
        p.seal && more?.text("toWhy") == null && more?.text("keyWhy") == null && shown?.optBoolean("recipientOk") != true -> shown?.optString("recipientWhy").orEmpty()
        else -> ""
    }
    Shell(w("U3UseForKit"), foot = {
        FootBar(why) {
            Main(w("U3KitKey"), enabled = !loading && trouble == null && shown?.optBoolean("ready") == true && !more!!.optBoolean("vetting")) {
                ui.troubles.remove(KIT)
                ui.lift("kitgo")
            }
        }
    }) {
        if (loading) return@Shell item { LoadingBox(w("LedgerReading")) }
        item {
            Banner(host)
            val n = shown!!.optInt("picked")
            Li(w("KitEntries"), trouble ?: if (n == 0) w("U3KitNothingPicked") else if (p.ids.isEmpty()) Words.fill("KitEntriesAll", "$n") else Words.fill("KitPickCount", "$n"), icon = Sym2.checklist, subRed = trouble != null, chev = trouble == null, onClick = {
                if (trouble != null) host.act("ReadLedger") else {
                    p.pick = p.ids.ifEmpty { more?.arr("ids")?.texts().orEmpty() }.toSet()
                    host.go(Place("kitpick"))
                }
            })
            shown.text("unanchored")?.let { x ->
                Gap(8)
                Bann(x, key = if (shown.optBoolean("canSend")) w("U3SendNow") else null) { host.sendAll() }
            }
            for (x in shown.arr("unread").texts()) {
                Gap(8)
                Bann(x, icon = Sym.warning)
            }
            Sh(w("KitOriginalsLabel"))
            if (all.isEmpty()) KvRow(w("Nothing"), "")
            for (o in all) if (!o.out || !o.more.optBoolean("here")) {
                Li(middle(o.name, 32), o.said.ifEmpty { o.more.obj("original")?.text("size").orEmpty() }, swrap = true, tall = true, struck = o.more.optBoolean("gone"), lead = { rowLead(json("type" to "history", "original" to o.more.obj("original"))) }, tr = if (!o.more.optBoolean("here")) null else ({ RowScopeX(w("KitRemove")) { p.off += o.id; p.back -= o.id } }))
            }
            if (gone.isNotEmpty()) Li(Words.fill("KitOriginalsRemoved", "${gone.size}"), if (gone.any { it.more.optBoolean("large") }) w("LimitedOriginals") else "", icon = Sym.undo, swrap = true, tr = { TextButton(onClick = { p.back += gone.map { it.id }; p.off = emptySet() }) { Text(w("KitOriginalsPutBack")) } })
            Sh(w("AttachOptional"), if (p.att.size > 1) w("U3AttachClear") else null) { put { p.att.forEach(host::drop); p.att = emptyList() } }
            for (a in p.att) {
                val x = attached.firstOrNull { it.optString("path") == a.file.path }
                Li(middle(a.name, 32), x?.optString("said") ?: w("Reading"), icon = Sym.description, subRed = x?.optBoolean("blocked") == true, swrap = true, tr = { RowScopeX(w("KitRemove")) { put { host.drop(a); p.att -= a } } })
            }
            MenuBox(listOf(Pick(w("PickFile"), Sym2.fileOpen) { act.pick { x -> if (x != null) put { p.att += x } } }, Pick(w("FolderPick"), Sym.folderOpen) { act.pickFolder { x -> if (x != null) put { p.att += x } } })) { open -> Li(w("ReadNetAdd"), icon = Sym.add, onClick = open) }
            FormCol { Field(w("KitNoteLabel"), p.note, { p.note = it }, rows = 2) }
            Gap(12)
            Tog(w("KitAddressed"), p.seal, icon = Sym2.encrypted) { v -> put { p.seal = v } }
            if (p.seal) FormCol(4) {
                if (p.key.isEmpty()) Field(w("KitToAddress"), p.to, { v -> put { p.to = packed(v) } }, mono = p.to.isNotEmpty(), rows = if (p.to.length > 24) 2 else 1, err = more!!.text("toWhy"), help = more.text("label").orEmpty(), tail = { AddressTail(host, p.to, "addressOrKey", { v -> put { if (v.length > 44) p.key = v else p.to = v } }) })
                if (p.to.isEmpty()) Field(w("KitToKey"), p.key, { v -> put { p.key = packed(v) } }, mono = p.key.isNotEmpty(), rows = if (p.key.length > 24) 3 else 1, err = more!!.text("keyWhy"), tail = { AddressTail(host, p.key, "addressOrKey", { v -> put { if (v.length > 44) p.key = v else p.to = v } }) })
            }
            FoldRow(w("U3MoreOptions")) {
                Tog(w("KitAsFolder"), p.folder && !p.seal, enabled = !p.seal) { v -> put { p.folder = v } }
                if (more!!.optBoolean("old")) Tog(w("KitCompanion"), p.companion) { p.companion = it }
            }
        }
    }
}

fun chosenOf(pick: Set<String>, whole: Int): List<String>? = if (pick.isEmpty()) null else if (whole in 1..pick.size) emptyList() else pick.toList()

@Composable
fun KitPickPage(host: Host) {
    val ui = host.ui
    val p = ui.pack
    val s = ui.snap("ledger")
    val rows = s?.obj("shown")?.arr("rows")?.objects()
    val more = s?.obj("more")
    val whole = ui.snap("kit")?.obj("more")?.optInt("all") ?: 0
    Shell(w("KitPickTitle"), foot = {
        FootBar {
            val chosen = chosenOf(p.pick, whole)
            Main(w("KitPickDone"), enabled = chosen != null) {
                p.ids = chosen.orEmpty()
                p.off = emptySet()
                p.back = emptySet()
                host.back()
            }
        }
    }) {
        item {
            SearchBar(p.pq, w("SearchLedger"), { p.pq = it; host.look() }, tail = { RangeKey(p.pfrom, p.pto) { a, b -> p.pfrom = a; p.pto = b; host.look() } })
            DateChip(p.pfrom, p.pto) { p.pfrom = ""; p.pto = ""; host.look() }
            Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp), verticalAlignment = Alignment.CenterVertically) {
                Text(Words.fill("KitPickCount", "${p.pick.size}"), fontSize = 14.sp, lineHeight = 20.sp, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.weight(1f))
                TextButton(onClick = { p.pick = emptySet() }, enabled = p.pick.isNotEmpty()) { Text(w("KitPickNone")) }
                TextButton(onClick = { p.pick += rows.orEmpty().map { it.optString("id") } }, enabled = !rows.isNullOrEmpty()) { Text(w("U3FilterAll")) }
            }
        }
        if (rows == null) return@Shell item { LoadingBox() }
        if (rows.isEmpty()) return@Shell item { NoRow() }
        items(rows, key = { it.optString("id") }) { r ->
            val id = r.optString("id")
            val m = more?.obj(id)
            val on = id in p.pick
            val face = rowFace(r.optString("summary"), m?.optString("tag").orEmpty(), r.optString("no"), m?.text("when"))
            Li(face.title, face.sub, wrap = true, struck = r.optBoolean("gone"), lead = { Checkbox(on, onCheckedChange = null) }, onClick = { p.pick = if (on) p.pick - id else p.pick + id })
        }
    }
}

@Composable
fun KitGoSheet(host: Host) {
    val ui = host.ui
    val p = ui.pack
    val s = ui.snap("kit")
    val more = s?.obj("more")
    val all = ones(p, more)
    val into = all.filter { !it.out }
    val stage = more?.obj("stage")
    val busy = ui.busy(KIT)
    val f = ui.troubles[KIT]
    fun leave() {
        ui.troubles.remove(KIT)
        ui.drop()
    }
    fun begin() {
        ui.working[KIT] = true
        host.files.later {
            val came = ArrayList<File>()
            fun drop() = came.forEach { x -> host.run { e -> e.done(x.path) } }
            runCatching {
                for (o in into) came.add(host.files.originalFile(o.content))
                host.main.post {
                    host.act(
                        "ExportKit", "from" to "", "to" to "", "ids" to p.ids.joinToString(","), "attach" to (came.map { it.path } + p.att.map { it.file.path }).joinToString("\n"), "note" to p.note, "out" to more?.optString("out"), "form" to if (p.folder && !p.seal) "folder" else "file",
                        "recipient" to if (p.seal) p.to else "", "recipientKey" to if (p.seal) p.key else "", "originals" to "listed", "companion" to (more?.optBoolean("old") == true && p.companion), "since" to "", "until" to "", "leaveOut" to JSONArray(), face = KIT,
                    ) { got ->
                        drop()
                        if (got.optBoolean("ok")) host.after {
                            val id = ui.snap("kit")?.obj("more")?.obj("made")?.text("id")
                            ui.drop()
                            host.leaveKit()
                            ui.nav.swap(Place(if (id == null) "kits" else "kitone", id?.let { "fresh $it" }.orEmpty()))
                            host.look()
                        }
                    }
                }
            }.onFailure { x ->
                drop()
                host.main.post {
                    ui.working.remove(KIT)
                    host.fail(KIT, Trouble("", w("OriginalShut"), w("FaultNextNonceUsed"), host.raw(x), ""))
                }
            }
        }
    }
    val fix = when (f?.code) {
        "ADDRESS_NOT_ANCHORED" -> w("UseKeyInstead") to { p.to = ""; leave(); host.look() }
        else -> f?.let { host.fixOf(it) }
    }
    Sheet({ leave() }, if (busy) w("PhoneExporting") else if (f != null) w("NotExported") else w("U3UseForKit"), lock = busy, keys = if (busy) null else ({
        Leave(w("CfBack")) { leave() }
        Main(fix?.first ?: if (f != null) w("U3Retry") else w("U3KitKey")) { if (fix != null) { leave(); fix.second() } else { ui.troubles.remove(KIT); begin() } }
    })) {
        if (busy) {
            val at = stage?.optInt("at") ?: 0
            Column(Modifier.padding(horizontal = 24.dp)) {
                Steps(stage?.arr("steps")?.texts().orEmpty().mapIndexed { i, t -> StepRow(t, if (i < at) "done" else if (i == at) "now" else "todo", if (i == at && stage!!.optInt("of") > 0) "${stage.optInt("done")} / ${stage.optInt("of")}" else "") })
            }
            if (stage == null) LoadingBox()
            return@Sheet
        }
        ErrBox(f)
        if (f != null) return@Sheet
        KvRow(w("LedgerEntries"), Words.fill("U3EntriesCount", "${s?.obj("shown")?.optInt("picked")}"))
        KvRow(upper(w("CodeTheOriginal")), if (into.isEmpty()) w("Nothing") else Words.fill("CleanCount", "${into.size}") + " · " + size(bytesOf(all)))
        if (p.seal) KvRow(if (p.to.isNotEmpty()) w("KitToAddress") else w("KitToKey"), more?.text("label")?.takeIf { p.to.isNotEmpty() } ?: shortHex(p.to.ifEmpty { p.key }), stack = false)
        KvRow(w("BackupFileName"), more?.optString("file").orEmpty(), stack = false)
        KvRow(w("IdStore"), w("KitsLocal"), stack = false)
    }
}

private fun copyIcon(k: JSONObject) = if (k.optBoolean("folder")) Sym2.folder else if (k.optBoolean("sealed")) Sym.lock else Sym2.folderZip

private fun copyState(k: JSONObject): String = when (k.optString("state")) {
    "gone" -> w("CleanMissing")
    "changed" -> w("CleanChanged")
    else -> k.optString("size")
}

@Composable
fun KitsPage(host: Host) {
    val more = host.ui.snap("kit")?.obj("more")
    val rows = more?.arr("copies")?.objects().orEmpty()
    Shell(w("KitsLocal"), fab = Fab(Sym.add, w("IdExportGroup")) { host.newKit() }) {
        if (more?.optBoolean("copiesRead") != true) return@Shell item { LoadingBox(w("Reading")) }
        if (rows.isEmpty()) return@Shell item { EmptyBox(w("KitsNone"), Sym2.folderZip) }
        items(rows, key = { it.optString("path") }) { k -> Li(middle(k.optString("name"), 34), k.optString("day") + " · " + copyState(k), icon = copyIcon(k), chev = true, onClick = { host.go(Place("kitone", k.optString("id"))) }) }
    }
}

@Composable
fun KitOnePage(host: Host, act: MainActivity, arg: String) {
    val ui = host.ui
    val fresh = arg.startsWith("fresh ")
    val id = arg.removePrefix("fresh ")
    val more = ui.snap("kit")?.obj("more")
    val k = more?.arr("copies")?.objects()?.firstOrNull { it.optString("id").equals(id, ignoreCase = true) }
    val here = k != null && k.optString("state") != "gone"
    val folder = k?.optBoolean("folder") == true
    fun save() {
        val f = File(k!!.optString("path"))
        if (folder) act.pickTree { t -> if (t != null) host.files.shelveInto(t, f, whole = true) { n, raw -> if (n > 0) ui.say(w("FileSaved")) else host.trouble(Trouble("", if (raw == null) w("FaultWhatExtractExists") else w("FileUnsaved"), w("TakeOtherFolder"), raw.orEmpty(), "")) } }
        else host.storeFile(f) { ui.say(w("FileSaved")) }
    }
    Shell(w("PageKit"), foot = if (!here) null else ({ FootBar { if (folder) Main(w("SaveCopy"), icon = Sym2.save) { save() } else Main(w("PhoneShare"), icon = Sym.share) { host.files.share(File(k!!.optString("path"))) } } })) {
        if (k == null) return@Shell item { if (more?.optBoolean("copiesRead") == true) EmptyBox(w("SaidKitDroppedPlain"), Sym2.folderZip) else LoadingBox(w("Reading")) }
        item {
            val sealed = k.optBoolean("sealed")
            if (fresh) ResHead(Sym.check, if (sealed) w("SaidKitAddressed") else w("KitMadeShort"), more?.obj("made")?.optString("said")?.substringAfter(" · ", "").orEmpty())
            else Column(Modifier.fillMaxWidth().padding(16.dp)) {
                Text(k.optString("name"), fontSize = 22.sp, lineHeight = 28.sp)
                Text(if (k.optString("state") != "here") copyState(k) else listOf(if (folder) w("Folder") else w("OneFile"), if (sealed) w("SealedMark") else "").filter { it.isNotEmpty() }.joinToString(" · "), fontSize = 14.sp, lineHeight = 20.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            val left = if (fresh) more?.obj("made")?.arr("left")?.objects().orEmpty() else emptyList()
            if (left.isNotEmpty()) {
                Sh(w("LeftOutHere"))
                for (x in left) Li(middle(x.optString("name"), 36), x.optString("why"), icon = Sym.description, swrap = true)
                Sh(w("BasicInfo"))
            }
            if (fresh) KvRow(w("BackupFileName"), k.optString("name"), stack = false) else {
                KvRow(w("ExportedOn"), k.optString("day"))
                if (k.has("entries")) KvRow(w("LedgerEntries"), Words.fill("U3EntriesCount", "${k.optInt("entries")}"))
                if (!sealed) KvRow(w("U3File"), "${k.optInt("files")}")
            }
            if (here) KvRow(w("SizeWord"), k.optString("size"))
            k.text("note")?.let { KvRow(w("KitNoteLabel"), it) }
            Sh(w("RecordActs"))
            if (here && !folder) Li(w("SaveCopy"), icon = Sym2.save, chev = true, onClick = { save() })
            val link = k.text("link")
            Li(w("KitLink"), link ?: w("KitNoLink"), icon = Sym2.link, chev = true, onClick = {
                ui.pack.link = k.text("typed").orEmpty()
                ui.ask("kitlink", id)
            })
            if (link != null) Li(w("LinkCode"), icon = Sym.qrCode2, chev = true, onClick = { host.go(Place("linkcode", listOf(link, if (sealed) "" else "open").joinToString("\n"))) })
            Li(if (k.optString("state") == "here") w("DoDropCopy") else w("DropFromList"), icon = Sym.delete, onClick = { ui.ask("kitdrop", id) })
            Gap(16)
            FoldRow(w("SetEvidence")) {
                Long(w("U3KitOut"), k.optString("path"))
                Long(w("KitId"), id)
            }
        }
    }
}

private fun copyOf(ui: Ui): JSONObject? = ui.snap("kit")?.obj("more")?.arr("copies")?.objects()?.firstOrNull { it.optString("id").equals(ui.dialogArg, ignoreCase = true) }

private fun notHttps(typed: String): Boolean = typed.trim().let { it.isNotEmpty() && !"https://".startsWith(it) && !it.startsWith("https://") }

@Composable
fun KitLinkDialog(host: Host) {
    val ui = host.ui
    val p = ui.pack
    val k = copyOf(ui) ?: return
    val bad = notHttps(p.link)
    Tell(w("KitLink"), { ui.dialog = "" }, msg = if (k.optBoolean("folder") && ui.snap("kit")?.obj("more")?.has("publish") == true) w("KitLinkHint") else "", leave = w("CfBack"), go = w("DoSaveLink"), can = !bad, onGo = {
        if (bad) return@Tell
        host.act("SetKitLink", "path" to k.optString("path"), "link" to p.link.trim()) { got -> if (got.optBoolean("ok")) { ui.dialog = ""; ui.say(w("LinkSaved")) } }
    }) { Field(w("KitLink"), p.link, { p.link = it }, err = if (bad) w("FaultWhatRemoteNotHttps") else null, help = w("HttpsAddress")) }
}

@Composable
fun KitDropDialog(host: Host) {
    val ui = host.ui
    val k = copyOf(ui) ?: return
    val here = k.optString("state") == "here"
    Tell(if (here) w("DoDropCopy") else w("DropFromList"), { ui.dialog = "" }, msg = k.optString("name") + "\n" + if (here) w("DropCopySay") else w("DropFromListSay"), leave = w("CfBack"), go = if (here) w("DropCopyGo") else w("KitRemove"), red = here, onGo = {
        ui.dialog = ""
        host.act("DropKitCopy", "path" to k.optString("path")) { got -> if (got.optBoolean("ok") && ui.nav.here.page == "kitone") host.back() }
    })
}

@Composable
fun LinkCodePage(host: Host, act: MainActivity, arg: String) {
    val (url, open) = arg.split('\n').let { it[0] to it.getOrElse(1) { "" } }
    ShowQr(host, act, Shown(url, w("LinkCode"), "", listOfNotNull(url, if (open.isEmpty()) null else w("LinkCodeSay")), "link-QR.png", w("CopyThis")))
}

@Composable
fun PublishPage(host: Host) {
    val ui = host.ui
    val p = ui.pack
    val more = ui.snap("kit")?.obj("more")
    val rows = more?.arr("copies")?.objects().orEmpty().filter { it.optString("state") != "gone" }
    val k = rows.firstOrNull { it.optString("path") == p.local } ?: rows.firstOrNull { it.optBoolean("folder") } ?: rows.firstOrNull()
    val url = more?.text("publish").orEmpty()
    val run = more?.optBoolean("checking") == true
    val done = more?.obj("published")?.takeIf { it.optString("local") == k?.optString("path") && !run }
    val f = if (run) null else more?.obj("publishFailed")?.let(::troubleOf) ?: ui.troubles[PUBLISH]
    val file = k != null && !k.optBoolean("folder")
    Shell(w("SetPublish"), foot = {
        FootBar(if (url.isNotEmpty() && rows.isEmpty() && more?.optBoolean("copiesRead") == true) w("FaultNextPublishNoKit") else "") {
            Main(if (run) w("FetchingFiles") else w("DoCheckShort"), enabled = url.isNotEmpty() && k != null && !file, busy = run) { host.act("CheckPublished", "local" to k!!.optString("path"), face = PUBLISH) }
        }
    }) {
        item {
            Li(url.ifEmpty { w("SetNone") }, icon = Sym.addLink, wrap = true, chev = true, onClick = {
                p.link = url
                ui.ask("publish")
            })
            Sh(w("DoCheckPublished"))
            Li(w("SetPublishLocal"), k?.optString("name") ?: w("KitsNone"), icon = if (k == null) Sym2.folder else copyIcon(k), chev = rows.isNotEmpty(), onClick = if (rows.isEmpty()) null else ({ ui.lift("publishlocal") }))
            Gap(8)
            if (file) Bann(w("PublishFileKit"), bad = true)
            else if (f != null) Broken(host, f)
            else if (done != null) {
                val ok = done.optBoolean("ok")
                Li(if (ok) w("PublishOk") else w("PublishPartial"), done.optString("said"), icon = if (ok) Sym.checkCircle else Sym.error, red = !ok, swrap = true)
                val (miss, differ) = done.arr("missing").texts() to done.arr("differ").texts()
                if (miss.isNotEmpty()) KvRow(w("U4OriginalMissing"), miss.joinToString("\n"), stack = true, mono = true)
                if (differ.isNotEmpty()) KvRow(w("NetSaidDiffered"), differ.joinToString("\n"), stack = true, mono = true)
            }
        }
    }
}

@Composable
fun PublishDialog(host: Host) {
    val ui = host.ui
    val p = ui.pack
    val bad = notHttps(p.link)
    Tell(w("SetPublish"), { ui.dialog = "" }, leave = w("CfBack"), go = w("DoSetPublish"), can = !bad, onGo = {
        if (bad) return@Tell
        host.act("SetPublish", "url" to p.link.trim()) { got -> if (got.optBoolean("ok")) ui.dialog = "" }
    }) { Field(w("SetPublish"), p.link, { p.link = it }, err = if (bad) w("FaultWhatRemoteNotHttps") else null, help = w("HttpsAddress")) }
}

@Composable
fun PublishLocalSheet(host: Host) {
    val ui = host.ui
    val rows = ui.snap("kit")?.obj("more")?.arr("copies")?.objects().orEmpty().filter { it.optString("state") != "gone" }
    Sheet({ ui.drop() }, w("SetPublishLocal")) {
        for (k in rows) Rad(middle(k.optString("name"), 34), k.optString("path") == ui.pack.local, k.optString("day") + " · " + if (k.optBoolean("folder")) w("Folder") else w("OneFile")) {
            ui.pack.local = k.optString("path")
            ui.drop()
        }
    }
}

@Composable
fun CleanPage(host: Host) {
    val ui = host.ui
    val more = ui.snap("kit")?.obj("more")
    val c = more?.obj("clean")
    val busy = ui.busy(CLEAN)
    val done = c?.optBoolean("done") == true
    val rm = c?.arr("remove")?.objects().orEmpty()
    val keep = c?.arr("keep")?.objects().orEmpty()
    LaunchedEffect(Unit) { host.act("CleanExports", "yes" to "") }
    val list = c == null || (more.optBoolean("cleaning") && !busy && !done)
    Shell(w("CleanTitle"), foot = if (list) null else if (done) ({ FootBar { Main(w("WizFinish")) { host.back() } } }) else if (rm.isEmpty()) null else ({ FootBar { Main(if (busy) w("DeletingNow") else w("V2DeleteGo"), busy = busy, red = true) { host.act("CleanExports", "yes" to "yes", face = CLEAN) } } })) {
        if (list) return@Shell item { LoadingBox(w("CleanListing")) }
        if (rm.isEmpty() && keep.isEmpty()) return@Shell item { EmptyBox(w("CleanNone"), Sym2.inventory2) }
        item {
            Broken(host, ui.troubles[CLEAN])
            if (done) ResHead(if (keep.any { it.optBoolean("bad") }) Sym.info else Sym.check, Words.fill("SaidCleaned", "${rm.size}", "${keep.size}"), w("CleanEarlier"))
            if (rm.isNotEmpty()) Sh(if (done) w("V2Deleted") else w("CleanWill") + " ${rm.size}")
            for (x in rm) Li(middle(x.optString("name"), 36), x.optString("said"), icon = if (x.optString("name").contains(".zk")) Sym2.folderZip else Sym2.folder)
            if (keep.isNotEmpty()) Sh(w("CleanKept"))
            for (x in keep) Li(middle(x.optString("name"), 36), x.optString("said"), icon = if (x.optString("name").contains(".zk")) Sym2.folderZip else Sym2.folder, subRed = x.optBoolean("bad"))
        }
    }
}
