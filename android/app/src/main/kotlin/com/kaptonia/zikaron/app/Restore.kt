package com.kaptonia.zikaron.app

import androidx.compose.foundation.lazy.items
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

const val RESTORE = "restore"

@Composable
fun RestorePage(host: Host, act: MainActivity) {
    val ui = host.ui
    val s = ui.snap("settings")
    val data = s?.obj("shown")?.obj("data")
    val need = data?.text("fetch")
    val busy = ui.busy(RESTORE)
    val bar = ui.shell?.obj("banner")
    val broken = bar?.optString("kind") == "broken"
    val asks = need != null || broken
    val file = ui.restoreFile
    fun go(aside: Boolean) {
        val f = file ?: return
        host.act(if (aside) "FetchAside" else "FetchLedger", "from" to f.file.path, "password" to ui.restorePassword, face = RESTORE) { got ->
            host.after {
                val clash = ui.snap("settings")?.obj("conflict")
                if (got.optBoolean("ok") && clash == null) {
                    host.run { e -> e.done(f.file.path) }
                    ui.restoreFile = null
                    ui.restorePassword = ""
                } else if (!aside && clash != null) ui.lift("clash")
            }
        }
    }
    Shell(w("DoFetchLedger"), held = busy, refresh = if (need != null) ({ host.act("CheckTail", "every" to true) }) else null, foot = if (!asks) null else ({
        FootBar { Main(if (busy) w("Fetching") else w("DoFetchLedger"), enabled = file != null && ui.restorePassword.isNotEmpty(), busy = busy) { go(false) } }
    })) {
        if (s == null) return@Shell item { LoadingBox() }
        if (asks) item {
            Gap(8)
            val newer = broken || (bar?.optString("word").orEmpty() != w("FetchLedgerTitle"))
            Bann(if (newer) w("FetchBeforeWrite") else w("FetchLedgerHint"), need ?: bar?.optString("word").orEmpty(), bad = newer)
            FormCol(20) {
                PickField(w("DataBackupFile"), file?.let { middle(it.name, 34, 12) }.orEmpty(), Sym2.fileOpen, enabled = !busy) {
                    act.pick { p ->
                        if (p == null) return@pick
                        file?.let { old -> host.run { e -> e.done(old.file.path) } }
                        ui.restoreFile = p
                        ui.troubles.remove(RESTORE)
                    }
                }
                Field(w("BackupPasswordPlain"), ui.restorePassword, { ui.restorePassword = it; ui.troubles.remove(RESTORE) }, enabled = !busy, secret = true)
            }
            Gap(16)
            ErrBox(ui.troubles[RESTORE])
        } else item {
            if (bar == null) EmptyBox(w("FetchChecked"), Sym.checkCircle, w("FetchNothing"))
            else {
                Gap(8)
                Bann("", bar.optString("word"))
            }
        }
        val old = data?.arr("old")?.objects().orEmpty()
        if (old.isNotEmpty()) {
            item { Sh(w("OldDataTitle")) }
            items(old) { o -> Li(o.optString("day"), o.optString("said"), icon = Sym2.history, chev = true, onClick = {
                host.act("ViewOldData", "root" to o.optString("path")) { got -> if (got.optBoolean("ok")) { ui.lists.clear(); host.go(Place("olddata", o.optString("day"))) } }
            }) }
        }
    }
}

@Composable
fun ClashSheet(host: Host) {
    val ui = host.ui
    val s = ui.snap("settings")
    val rows = s?.obj("conflict")?.arr("lines")?.objects().orEmpty()
    val busy = ui.busy(RESTORE)
    Sheet({ ui.drop() }, Words.fill("ConflictTitle", "${rows.size}"), lock = busy, keys = {
        Leave(w("CfBack"), enabled = !busy) { ui.drop() }
        Main(w("DoFetchReplace"), busy = busy, red = true) {
            val f = ui.restoreFile ?: return@Main
            host.act("FetchAside", "from" to f.file.path, "password" to ui.restorePassword, face = RESTORE) { got ->
                ui.drop()
                if (!got.optBoolean("ok")) return@act
                host.run { e -> e.done(f.file.path) }
                ui.restoreFile = null
                ui.restorePassword = ""
            }
        }
    }) {
        Row(Modifier.fillMaxWidth().padding(horizontal = 24.dp, vertical = 8.dp)) {
            Text(w("U3Entry"), fontSize = 14.sp, lineHeight = 20.sp, fontWeight = FontWeight.Medium, color = MaterialTheme.colorScheme.primary, modifier = Modifier.weight(1f))
            Text(w("U3QueuedAt"), fontSize = 14.sp, lineHeight = 20.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
        for (r in rows) rowFace(r.optString("name"), r.optString("tag")).let { face -> Li(face.title, face.sub, tr = { TailText(r.optString("when")) }) }
    }
}

@Composable
fun OldDataPage(host: Host) {
    val ui = host.ui
    val s = ui.snap("ledger")
    val more = s?.obj("more")
    val rows = s?.obj("shown")?.arr("rows")?.objects()
    val word = ui.shell?.obj("banner")?.optString("word").orEmpty()
    Shell(w("OldDataTitle")) {
        if (word.isNotEmpty()) item { Gap(8); Bann("", word); Gap(8) }
        if (rows == null) item { LoadingBox() }
        else if (rows.isEmpty()) item { EmptyBox(w("WbRecentNone")) }
        else items(rows, key = { it.optString("id") }) { r ->
            val m = more?.obj(r.optString("id"))
            val st = m?.obj("state")
            val face = rowFace(r.optString("summary"), m?.optString("tag").orEmpty(), "", m?.text("when"))
            Li(face.title, face.sub, struck = r.optBoolean("gone"), icon = kindIcon(m?.optString("type").orEmpty(), m?.obj("original")), tr = if (st == null || st.optBoolean("quiet")) null else ({ StateWord(st) }))
        }
    }
}
