package com.kaptonia.zikaron.app

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.ui.Alignment
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.foundation.layout.Box
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.json.JSONObject

private val TURNS = listOf("SetUpdateCheck", "SetUpdateFetch", "SetUpdateSmall")

private fun Host.toPoint(p: JSONObject) {
    when (p.optString("go")) {
        "step" -> wizardAt(p.optInt("step") + 1)
        "backup" -> go(Place("backup"))
        "network" -> go(Place("net"))
        "fetch" -> go(Place("restore"))
    }
}

@Composable
private fun Update(host: Host, act: MainActivity) {
    val ui = host.ui
    val u = ui.snap("settings")?.obj("update") ?: return
    val key = u.obj("key")
    val state = u.optString("state")
    val run = state in listOf("asking", "fetching", "verifying")
    val bad = state in listOf("sums", "chain", "broken", "unreached", "unread")
    val line = u.optString("line")
    var shut by remember { mutableStateOf(false) }
    fun press() {
        shut = false
        val does = key?.optString("does").orEmpty()
        ui.troubles.remove("update")
        host.act(does, face = "update")
    }
    if (line.isEmpty() && key != null) Li(key.optString("word"), onClick = { press() })
    else Li(line, u.optString("small"), red = bad && state in listOf("sums", "chain"), swrap = true, tr = if (key == null) (if (run) ({ Spin(24) }) else null) else ({ SmallKey(key.optString("word")) { press() } }))
    if (u.has("permille")) Box(Modifier.padding(horizontal = 16.dp, vertical = 4.dp)) { ProgressBar(u.optInt("permille") / 1000f) }
    u.text("said")?.let { Li(it, w("NotInstalledKept"), icon = Sym.error, swrap = true) }
    ErrBox(ui.troubles["update"])
    if (u.optBoolean("allow") && !shut) Tell(w("AllowInstallTitle"), { shut = true }, msg = w("AllowInstallSay"), leave = w("CfBack"), go = w("CheckGoSettings"), onGo = {
        shut = true
        Install.allow(act)
    })
}

@Composable
fun AboutPage(host: Host, act: MainActivity) {
    val ui = host.ui
    val a = ui.snap("settings")?.obj("shown")?.obj("about")
    val m = ui.snap("settings")?.obj("more")?.obj("about")
    val checking = ui.flying("selfcheck")
    Shell(w("PageAbout")) {
        if (a == null || m == null) return@Shell item { LoadingBox() }
        item {
            val c = MaterialTheme.colorScheme
            Column(Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, top = 16.dp, bottom = 8.dp), horizontalAlignment = Alignment.CenterHorizontally) {
                AppMark(72)
                Text("Zikaron", fontSize = 22.sp, lineHeight = 28.sp, modifier = Modifier.padding(top = 12.dp))
                Text(Words.fill("AboutVersion", a.optString("version")) + if (m.optBoolean("small")) " " + w("PreviewKind") else "", fontSize = 14.sp, lineHeight = 20.sp, color = c.onSurfaceVariant, modifier = Modifier.padding(top = 4.dp))
                m.text("updated")?.let { Text(Words.fill("AboutUpdated", it), fontSize = 14.sp, lineHeight = 20.sp, color = c.onSurfaceVariant) }
            }
            Sh(w("UpdateRow"))
            Update(host, act)
            val turns = a.arr("turns").objects()
            turns.forEachIndexed { i, t -> Tog(t.optString("title"), t.optBoolean("on"), s = t.optString("sub"), enabled = t.optBoolean("enabled")) { v -> host.act(TURNS[i], "on" to v) } }
            val points = a.arr("points").objects()
            Sh(w("SetMissing"))
            for (p in points) {
                val ok = p.obj("state")?.optString("shade") == "ok"
                Li(p.obj("state")?.optString("word").orEmpty(), chev = !ok, onClick = if (ok) null else ({ host.toPoint(p) }), tr = { if (ok) Icon(Sym.check, contentDescription = w("PointReady"), tint = c.onSurfaceVariant) else TailText(w("SetNone")) })
            }
            Gap(16)
            Li(w("DoWizardAgain"), chev = true, onClick = { host.wizardAt(1) })
            Li(w("TaskSelfCheck"), if (checking) w("SelfChecking") else a.text("selfCheck") ?: w("NotSelfChecked"), swrap = true, enabled = !checking, onClick = { host.act("SelfCheck") }, tr = if (checking) ({ Spin(24) }) else null)
            Gap(16)
            Li(w("SetOwnLicence"), chev = true, onClick = { host.go(Place("ownlicence")) })
            Li(w("SetNotices"), chev = true, onClick = { host.go(Place("parts")) })
            FoldRow(w("SetEvidence")) { DetailRows(m.arr("details").objects()) }
        }
    }
}

@Composable
private fun Doc(text: String) = Selectable(Modifier.padding(horizontal = 16.dp, vertical = 8.dp)) { Text(text, fontSize = 12.sp, lineHeight = 18.sp, fontFamily = FontFamily.Monospace, color = MaterialTheme.colorScheme.onSurfaceVariant) }

@Composable
fun OwnLicencePage() {
    val all = remember { uniffi.zikaron_mobile.ownLicences() }
    Shell(w("SetOwnLicence")) { for (x in all) item { Sh(x.name); Doc(x.text) } }
}

private var parts: List<uniffi.zikaron_mobile.Part>? = null

@Composable
fun PartsPage(host: Host) {
    val all = remember { parts ?: uniffi.zikaron_mobile.thirdPartyParts().also { parts = it } }
    var q by remember { mutableStateOf("") }
    val rows = all.filter { q.isBlank() || (it.name + " " + it.terms).contains(q.trim(), ignoreCase = true) }
    Shell(w("SetNotices")) {
        item { SearchBar(q, w("SearchParts"), { q = it }) }
        if (rows.isEmpty()) return@Shell item { EmptyBox(w("PartsNone"), Sym.search) }
        items(rows, key = { it.name + it.version }) { x -> Li(x.name, x.terms, chev = true, onClick = { host.go(Place("part", x.name + " " + x.version)) }, tr = { TailText(x.version) }) }
    }
}

@Composable
fun PartPage(arg: String) {
    val x = remember(arg) { (parts ?: uniffi.zikaron_mobile.thirdPartyParts().also { parts = it }).firstOrNull { it.name + " " + it.version == arg } }
    Shell(x?.name ?: arg, x?.terms.orEmpty()) { for (t in x?.texts.orEmpty()) item { Doc(t); Gap(8) } }
}
