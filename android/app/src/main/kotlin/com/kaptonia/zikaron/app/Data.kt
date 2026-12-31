package com.kaptonia.zikaron.app

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import java.io.File
import org.json.JSONObject

const val DATA = "data"

const val MIRROR = "mirror"

const val HAND = "hand"

const val PEEK = "peek"

private fun data(ui: Ui): JSONObject? = ui.snap("settings")?.obj("shown")?.obj("data")

private fun dataMore(ui: Ui): JSONObject? = ui.snap("settings")?.obj("more")?.obj("data")

@Composable
fun DataPage(host: Host, act: MainActivity) {
    val ui = host.ui
    val d = data(ui)
    val m = dataMore(ui)
    val seat = ui.vault?.has("anchor") == true
    val author = ui.role != "grantee"
    val auditing = ui.flying("audit") || ui.flying("reconcile") || ui.busy(DATA)
    val hand = m?.obj("hand")
    val away = hand?.optBoolean("away") == true
    Shell(w("SetData")) {
        if (d == null || m == null) return@Shell item { LoadingBox() }
        item {
            Banner(host)
            Broken(host, ui.troubles[DATA])
            KvRow(w("U3State"), d.obj("state")?.optString("word").orEmpty(), stack = false)
            d.text("entries")?.let { KvRow(w("DataEntries"), Words.fill("U3EntriesCount", it)) }
            KvRow(w("AuLastRun"), m.text("checkedAt")?.let { it + " · " + if (m.optBoolean("checkedOk")) w("AuditPass") else w("U3CheckFail") } ?: w("NotRun"), red = m.has("checkedAt") && !m.optBoolean("checkedOk"), stack = false)
            KvRow(w("DataBackupLast"), m.text("backupAt") ?: w("DataBackupNever"), stack = false)
            if (!seat) Bann(w("SeatTaken"))
            Sh(w("WizBackupTitle"))
            Li(w("BackupExportTitle"), icon = Sym.backup, chev = true, onClick = { host.go(Place("backup")) })
            Li(w("BackupPeekTitle"), icon = Sym2.findInPage, onClick = { host.leavePeek(); ui.lift("peek") })
            Li(w("BackupRestoreTitle"), icon = Sym2.settingsBackupRestore, chev = true, onClick = { host.leavePeek(); host.go(Place("fullrestore")) })
            Sh(w("NavLogView"))
            Li(if (auditing) w("Checking") else w("TaskAudit"), enabled = seat && !auditing, onClick = { if (m.optBoolean("onChain")) host.act("CheckTail", "every" to false, face = DATA) else host.act("Reconcile", face = DATA) }, lead = { if (auditing) Spin(24) else androidx.compose.material3.Icon(Sym2.factCheck, contentDescription = null, tint = androidx.compose.material3.MaterialTheme.colorScheme.onSurfaceVariant) })
            if (author && seat) Li(w("MirrorTitle"), icon = Sym2.fileCopy, chev = true, onClick = { ui.troubles.remove(MIRROR); ui.store.other = false; ui.lift("mirror") })
            if (away) Li(w("HandAgain"), icon = Sym2.fileSave, onClick = { host.handOut() })
            else if (hand?.optBoolean("can") == true) Li(w("HandTitle"), icon = Sym2.devices, chev = true, onClick = { ui.troubles.remove(HAND); ui.lift("hand") })
            else if (seat) Li(w("HandTitle"), hand?.text("why").orEmpty(), icon = Sym2.devices, enabled = false, swrap = true)
            if (hand?.optBoolean("takes") == true) Li(w("RecvTitle"), icon = Sym2.login, chev = true, onClick = { host.leaveStoreFile(); ui.lift("recv") })
            if (author && seat) {
                val o = m.obj("originals")
                val all = o?.arr("all")?.objects().orEmpty()
                Sh(w("OriginalsKept"))
                KvRow(w("CapUsed"), o?.optString("said").orEmpty(), stack = false)
                if (all.isNotEmpty()) Li(w("OriginalsOut"), icon = Sym.download, onClick = { host.originalsOut(act, all.map { it.optString("content") }) })
                Tog(w("AlbumCopy"), ui.album, icon = Sym.photoLibrary) { host.album(it) }
            }
            Sh(w("PageKit"))
            Li(w("KitsLocal"), icon = Sym2.folderZip, chev = true, onClick = { host.go(Place("kits")) })
            Li(w("SetPublish"), icon = Sym2.public, chev = true, onClick = { host.go(Place("publish")) })
        }
        val old = d.arr("old").objects()
        if (old.isNotEmpty()) item {
            Sh(w("OldDataTitle"))
            for (o in old) Li(o.optString("day"), o.optString("said"), icon = Sym2.history, chev = true, onClick = { host.act("ViewOldData", "root" to o.optString("path")) { got -> if (got.optBoolean("ok")) { ui.lists.clear(); host.go(Place("olddata", o.optString("day"))) } } })
        }
        item {
            Gap(8)
            Li(w("U3MoreOptions"), icon = Sym2.tune, chev = true, onClick = { host.go(Place("dataadv")) })
            FoldRow(w("SetEvidence")) {
                KvRow(w("DataContent"), d.optString("content"), stack = true)
                DetailRows(m.arr("details").objects())
            }
        }
    }
}

@Composable
fun DataMorePage(host: Host) {
    val ui = host.ui
    val d = data(ui)
    val author = ui.role != "grantee"
    val seat = ui.vault?.has("anchor") == true
    val using = ui.flying("archive")
    Shell(w("U3MoreOptions")) {
        if (d == null) return@Shell item { LoadingBox() }
        item {
            Broken(host, ui.troubles[DATA])
            if (author) Tog(w("SetHideLocalDeletions"), d.optBoolean("hideLocal"), icon = Sym.visibilityOff, enabled = seat) { host.act("SetHideLocalDeletions", "on" to it, face = DATA) }
            Li(w("CleanTitle"), icon = Sym2.cleaningServices, chev = true, onClick = { host.go(Place("clean")) })
            if (!author) Li(w("V2ImportGrantDir"), icon = Sym.folderOpen, chev = true, enabled = seat, onClick = { ui.held.dir = null; ui.held.said = ""; ui.troubles.remove(ADD); ui.lift("helddir") })
            Li(w("AdoptGroup"), icon = Sym.folderOpen, chev = true, enabled = seat, onClick = { ui.lift("wizadopt") })
            Li(w("RecheckRow"), icon = Sym2.sync, chev = true, onClick = { ui.ask("recheck") })
            Sh(w("SetUsage"))
            val over = d.optBoolean("over")
            Li(w("DoMeasure"), listOfNotNull(d.optString("usage"), d.text("strays")).joinToString("\n"), swrap = true, subRed = over, enabled = seat && !using, onClick = { host.act("Measure") }, lead = { if (using) Spin(24) else androidx.compose.material3.Icon(Sym.database, contentDescription = null) })
            val cap = gb(d.optLong("cap"))
            Li(w("SetCap"), icon = Sym.toll, chev = true, enabled = seat, onClick = { ui.store.cap = cap; ui.troubles.remove(DATA); ui.ask("cap") }, tr = { TailText("$cap GB") })
        }
    }
}

private fun gb(bytes: Long): String = java.math.BigDecimal(bytes).divide(java.math.BigDecimal(1_000_000_000L)).stripTrailingZeros().toPlainString()

@Composable
fun DataDialogs(host: Host) {
    val ui = host.ui
    when (ui.dialog) {
        "recheck" -> Tell(w("RecheckAsk"), { ui.dialog = "" }, msg = w("RecheckSay"), leave = w("CfBack"), go = w("DoRecheckAll"), onGo = {
            ui.dialog = ""
            host.act("RecheckAll")
        })
        "cap" -> {
            val s = ui.store
            val n = s.cap.toBigDecimalOrNull()
            val err = if (s.cap.isEmpty()) null else if (n == null) w("CapNumber") else if (n.signum() <= 0) w("Tail018") else ui.troubles[DATA]?.human
            Tell(w("SetCap"), { ui.dialog = ""; ui.troubles.remove(DATA) }, leave = w("CfBack"), go = w("ReadNetSave"), can = n != null && n.signum() > 0, onGo = { if (n != null && n.signum() > 0) host.act("SetCap", "bytes" to n.multiply(java.math.BigDecimal(1_000_000_000L)).toLong(), face = DATA) { got -> if (got.optBoolean("ok")) ui.dialog = "" } }) { Field(w("CapGb"), s.cap, { v -> s.cap = v.filter { it.isDigit() || it == '.' }.take(12); ui.troubles.remove(DATA) }, digits = true, err = err) }
        }
    }
}

fun Host.leavePeek() {
    drop(ui.store.file)
    ui.store.file = null
    ui.store.password = ""
    ui.troubles.remove(PEEK)
}

fun Host.leaveStoreFile() = leavePeek()

@Composable
fun PeekSheet(host: Host, act: MainActivity) {
    val ui = host.ui
    val s = ui.store
    val busy = ui.busy(PEEK)
    val got = ui.vault?.obj("backupPeek")?.takeIf { s.other }
    fun leave() {
        host.leavePeek()
        s.other = false
        ui.drop()
    }
    Sheet({ leave() }, w("BackupPeekTitle"), lock = busy, keys = {
        if (got != null) Main(w("WizFinish")) { leave() } else {
            Leave(w("CfBack"), enabled = !busy) { leave() }
            Main(if (busy) w("Reading") else w("NavLook"), enabled = s.file != null && s.password.isNotEmpty(), busy = busy) { host.act("PeekBackup", "path" to s.file!!.file.path, "password" to s.password, face = PEEK) { a -> if (a.optBoolean("ok")) s.other = true } }
        }
    }) {
        if (got != null) {
            KvRow(w("DataBackupFile"), s.file?.name.orEmpty(), stack = true)
            KvRow(w("DataContent"), got.optString("said"), stack = true)
            return@Sheet
        }
        ErrBox(ui.troubles[PEEK])
        FormCol {
            PickField(w("DataBackupFile"), s.file?.let { middle(it.name, 34, 12) }.orEmpty(), Sym2.fileOpen, enabled = !busy) { act.pick { p -> if (p != null) { host.drop(s.file); s.file = p; ui.troubles.remove(PEEK) } } }
            Field(w("BackupPasswordPlain"), s.password, { s.password = it; ui.troubles.remove(PEEK) }, enabled = !busy, secret = true)
        }
    }
}

@Composable
fun MirrorSheet(host: Host, act: MainActivity) {
    val ui = host.ui
    val m = dataMore(ui)?.obj("mirror")
    val busy = ui.busy(MIRROR) || ui.store.saving
    val no = ui.shell?.obj("mayWrite")?.text("why")
    fun leave() {
        ui.troubles.remove(MIRROR)
        ui.store.other = false
        ui.drop()
    }
    Sheet({ leave() }, w("MirrorTitle"), w("MirrorNote"), lock = busy, say = no.orEmpty(), keys = {
        Leave(w("CfBack"), enabled = !busy) { leave() }
        Main(if (busy) w("WritingNow") else w("FolderPick"), enabled = no == null, busy = busy) { act.pickTree { t -> if (t != null) host.mirrorOut(t) } }
    }) {
        if (ui.store.other) Bann(w("FaultNextMirrorOther"), w("FaultWhatMirrorOther"), bad = true)
        Broken(host, ui.troubles[MIRROR])
        KvRow(w("MirrorLastOut"), m?.text("at") ?: w("DataBackupNever"), stack = false)
        KvRow(w("MirrorSince"), Words.fill("U3EntriesCount", "${m?.optInt("behind") ?: 0}"))
    }
}

fun Host.mirrorOut(tree: android.net.Uri) {
    ui.store.saving = true
    ui.store.other = false
    ui.troubles.remove(MIRROR)
    fun unsaved(why: String) = fail(MIRROR, Trouble("", w("FileUnsaved"), w("TakeOtherFolder"), why, ""))
    files.mirrorTaken(tree, ui.vault?.let { meNow(ui)?.text("authorRoot") }.orEmpty()) { taken, why ->
        if (!taken && why == null) return@mirrorTaken mirrorFill(tree, ::unsaved)
        ui.store.saving = false
        ui.store.other = taken
        why?.let(::unsaved)
    }
}

private fun Host.mirrorFill(tree: android.net.Uri, unsaved: (String) -> Unit) {
    run { e ->
        val room = e.mirrorRoom()
        main.post {
            act("ExportMirror", "to" to room, face = MIRROR) { got ->
                if (!got.optBoolean("ok")) {
                    ui.store.saving = false
                    return@act
                }
                files.mirrorInto(tree, File(got.text("path") ?: room)) { n, why ->
                    ui.store.saving = false
                    if (why == null) {
                        ui.drop()
                        ui.say(Words.fill("MirrorDone", "$n"))
                    } else {
                        unsaved(why)
                        act("Measure")
                    }
                }
            }
        }
    }
}

@Composable
fun HandSheet(host: Host) {
    val ui = host.ui
    val h = dataMore(ui)?.obj("hand")
    val busy = ui.busy(HAND)
    fun leave() {
        ui.troubles.remove(HAND)
        ui.drop()
    }
    Sheet({ leave() }, w("HandTitle"), lock = busy, keys = {
        Leave(w("CfBack"), enabled = !busy) { leave() }
        Main(if (busy) w("WritingNow") else w("HandGo"), enabled = h?.optBoolean("can") == true, busy = busy, red = true) { host.handOut() }
    }) {
        ErrBox(ui.troubles[HAND])
        KvRow(w("NavLogView"), Words.fill("U3EntriesCount", "${h?.optInt("entries")}"))
        if ((h?.optInt("queued") ?: 0) > 0) KvRow(w("ItemUnanchored"), Words.fill("U3EntriesCount", "${h?.optInt("queued")}"))
        androidx.compose.material3.Text(w("HandSay"), fontSize = 14.sp, lineHeight = 20.sp, color = androidx.compose.material3.MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(horizontal = 24.dp, vertical = 8.dp))
    }
}

fun Host.handOut() {
    ui.troubles.remove(HAND)
    ui.working[HAND] = true
    run { e ->
        try {
            val file = File(e.handOut())
            main.post {
                val a = activity
                if (a == null) {
                    ui.working.remove(HAND)
                    return@post
                }
                a.place(file.name, "save-hand") { uri ->
                    if (uri == null) {
                        ui.working.remove(HAND)
                        ui.drop()
                        return@place run { x -> x.handStored("untouched") }
                    }
                    files.storeInto(uri, file) { got ->
                        ui.working.remove(HAND)
                        ui.drop()
                        run { x -> x.handStored(if (got == Stored.Done) "whole" else "unsure") }
                        if (got is Stored.Failed) trouble(Trouble("", w("HandUnsure"), "", got.raw, ""))
                    }
                }
            }
        } catch (x: uniffi.zikaron_mobile.MobileException) {
            main.post {
                ui.working.remove(HAND)
                fail(HAND, Trouble("", said(x), "", "", ""))
            }
        }
    }
}

@Composable
fun RecvSheet(host: Host, act: MainActivity) {
    val ui = host.ui
    val s = ui.store
    val busy = ui.busy(HAND)
    fun leave() {
        host.leavePeek()
        ui.troubles.remove(HAND)
        ui.drop()
    }
    Sheet({ leave() }, w("RecvTitle"), lock = busy, keys = {
        Leave(w("CfBack"), enabled = !busy) { leave() }
        Main(if (busy) w("Checking") else w("RecvGo"), enabled = s.file != null && ui.troubles.peek(HAND) == null, busy = busy) { host.takeHand(s.file!!) { leave() } }
    }) {
        ErrBox(ui.troubles[HAND])
        FormCol { PickField(w("RecvFile"), s.file?.let { middle(it.name, 30) }.orEmpty(), Sym2.fileOpen, enabled = !busy) { act.pick { p -> if (p != null) { host.drop(s.file); s.file = p; ui.troubles.remove(HAND) } } } }
    }
}

fun Host.originalsOut(act: MainActivity, contents: List<String>) = act.pickTree { t ->
    if (t == null) return@pickTree
    val s = ui.store
    s.stop = false
    s.at = 0
    s.all = contents.size
    ui.lift("originals")
    files.later { val n = files.treeName(t); main.post { s.out = n } }
    files.storeOriginals(t, contents, { s.stop }, { n -> main.post { s.at = n } }) { n, got ->
        ui.drop()
        when (got) {
            is Stored.Failed -> trouble(Trouble("", w("OriginalNotSaved"), w("FaultNextNonceUsed"), got.raw, ""))
            else -> ui.say(Words.fill("OriginalsSaved", "$n"))
        }
    }
}

@Composable
fun OriginalsSheet(host: Host) {
    val s = host.ui.store
    Sheet({}, w("OriginalsOut"), lock = true, keys = { Leave(w("CfBack"), enabled = !s.stop) { s.stop = true } }) {
        Box(Modifier.padding(horizontal = 24.dp, vertical = 12.dp)) { ProgressBar(if (s.all == 0) 0f else s.at / s.all.toFloat()) }
        KvRow(w("Exported"), "${s.at} / ${s.all}")
        KvRow(w("IdStore"), s.out, stack = false)
    }
}

const val FULL = "fullrestore"

@Composable
fun FullRestorePage(host: Host, act: MainActivity) {
    val ui = host.ui
    val s = ui.store
    val busy = ui.busy(FULL)
    Shell(w("BackupRestoreTitle"), held = busy, foot = {
        FootBar { Main(if (busy) w("Resealing") else w("PinRecoverTitle"), enabled = s.file != null && s.password.isNotEmpty(), busy = busy, red = true) { host.act("PeekBackup", "path" to s.file!!.file.path, "password" to s.password, face = FULL) { got -> if (got.optBoolean("ok")) ui.lift("fullreplace") } } }
    }) {
        item {
            FormCol {
                PickField(w("DataBackupFile"), s.file?.let { middle(it.name, 34, 12) }.orEmpty(), Sym2.fileOpen, enabled = !busy) { act.pick { p -> if (p != null) { host.drop(s.file); s.file = p; ui.troubles.remove(FULL) } } }
                Field(w("BackupPasswordPlain"), s.password, { s.password = it; ui.troubles.remove(FULL) }, enabled = !busy, secret = true)
            }
            Gap(16)
            ErrBox(ui.troubles[FULL])
        }
    }
}

@Composable
fun FullReplaceSheet(host: Host) {
    val ui = host.ui
    val s = ui.store
    Sheet({ ui.drop() }, w("BackupConfirmTitle"), lock = ui.busy(FULL), keys = {
        Leave(w("CfBack")) { ui.drop() }
        Main(w("DoReplace"), red = true, busy = ui.busy(FULL)) {
            host.actPin(w("BackupConfirmTitle"), "", "RestoreBackup", "path" to s.file?.file?.path.orEmpty(), "password" to s.password, "how" to "settings", face = FULL) { got ->
                ui.drop()
                if (got.optBoolean("ok")) host.leavePeek()
            }
        }
    }) {
        KvRow(w("BackupConfirmFile"), s.file?.name.orEmpty(), stack = true)
        KvRow(w("DataContent"), ui.vault?.obj("backupPeek")?.optString("said").orEmpty(), stack = true)
        if (ui.kept) Bann(w("OriginalsShutAfter"), icon = Sym.warning)
    }
}
