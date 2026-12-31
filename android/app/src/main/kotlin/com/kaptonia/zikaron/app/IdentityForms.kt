package com.kaptonia.zikaron.app

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.json.JSONObject

const val FACENEW = "facenew"

fun Host.cell(typed: String): Unit = run { e ->
    val got = JSONObject(e.addressCell(typed))
    main.post {
        val f = ui.face
        if (f.address != typed) return@post
        f.wrong = ""
        f.mine = got.text("mine").orEmpty()
        when (got.optString("kind")) {
            "bad" -> f.wrong = got.optString("why")
            "consent" -> {
                f.address = got.optString("address")
                f.role = got.optString("role")
                f.consent = got.optString("whole")
                cell(f.address)
            }
        }
    }
}

@Composable
private fun Said(text: String) = Column(Modifier.padding(horizontal = 12.dp, vertical = 12.dp)) { KeySay(text) }

@Composable
fun FaceAccountPage(host: Host) {
    val ui = host.ui
    val f = ui.face
    val busy = ui.busy(FACENEW)
    val no = ui.shell?.obj("mayWrite")?.text("why")
    val need = listOfNotNull(w("PsPlatform").takeIf { f.platform.isEmpty() }, w("PsHandle").takeIf { f.handle.isEmpty() })
    val t = ui.troubles[FACENEW]
    fun touched() = ui.troubles.remove(FACENEW)
    Shell(w("PsBindAccount"), held = busy, foot = {
        FootBar(no ?: if (need.isEmpty()) "" else Words.fill("GrantStillNeed", need.joinToString(w("ListJoin")))) {
            Main(w("PsWrite"), enabled = no == null && need.isEmpty(), busy = busy) {
                host.act("FaceAccount", "platform" to f.platform.trim(), "handle" to f.handle, "note" to f.note.trim(), face = FACENEW) { got -> if (got.optBoolean("ok")) { host.back(); host.afterFace(got) } }
            }
        }
    }) {
        item {
            FormCol {
                Field(w("PsPlatform"), f.platform, { f.platform = it.take(32); touched() }, enabled = !busy)
                Field(w("PsHandle"), f.handle, { f.handle = it; touched() }, enabled = !busy)
                Field(w("NoteOptional"), f.note, { f.note = it; touched() }, enabled = !busy)
            }
            Gap(12)
            ErrBox(t)
            Gap(8)
            ui.snap("persona")?.obj("more")?.text("marker")?.let { Long(w("PsMarker"), it) }
            Said(w("PsSaidAccount"))
        }
    }
}

@Composable
fun FaceKeyPage(host: Host, act: MainActivity) {
    val ui = host.ui
    val f = ui.face
    val busy = ui.busy(FACENEW)
    val no = ui.shell?.obj("mayWrite")?.text("why")
    val here = f.mine.isNotEmpty()
    val whole = Regex("0x[0-9a-fA-F]{40}").matches(f.address)
    val need = listOfNotNull(w("Address").takeIf { !whole }, w("PsRole").takeIf { f.role.isEmpty() }, w("PsSig").takeIf { !here && !f.again && f.consent.isBlank() })
    fun touched() = ui.troubles.remove(FACENEW)
    fun put(v: String) {
        f.address = packed(v)
        touched()
        host.cell(f.address)
    }
    fun over(got: JSONObject) {
        if (!got.optBoolean("ok")) return
        host.back()
        host.afterFace(got)
    }
    Shell(w("PsBindKey"), held = busy, foot = {
        FootBar(no ?: if (need.isNotEmpty() && listOf(f.address, f.role, f.consent).any { it.isNotEmpty() } && f.wrong.isEmpty()) Words.fill("GrantStillNeed", need.joinToString(w("ListJoin"))) else w("ConsentLasts")) {
            Main(w("PsWrite"), enabled = no == null && need.isEmpty() && f.wrong.isEmpty(), busy = busy) {
                val cells = arrayOf<Pair<String, Any?>>("address" to f.address.lowercase(), "role" to f.role.trim(), "note" to f.note.trim())
                if (here) host.actPin(w("ConsentAsk"), Words.fill("ConsentAskBy", f.mine), "FaceKey", *cells, "consent" to "", "signHere" to true, face = FACENEW) { over(it) }
                else host.act("FaceKey", *cells, "consent" to f.consent.trim(), "signHere" to false, "pin" to "", face = FACENEW) { over(it) }
            }
        }
    }) {
        item {
            FormCol {
                Field(w("Address"), f.address, { put(it) }, enabled = !busy, mono = f.address.isNotEmpty(), rows = 2, err = f.wrong.takeIf { it.isNotEmpty() }, tail = {
                    Row {
                        IconButton(onClick = { act.pasted()?.let { put(it) } }) { Icon(Sym.contentPaste, contentDescription = w("MenuPaste")) }
                        IconButton(onClick = { startScan(host, act, "consent") { got -> put(got.optString("consent")) } }) { Icon(Sym.qrCodeScanner, contentDescription = w("ScanWord")) }
                    }
                })
                Field(w("PsRole"), f.role, { f.role = it.take(32); touched() }, enabled = !busy)
                Field(w("NoteOptional"), f.note, { f.note = it; touched() }, enabled = !busy)
                if (!here) Field(if (f.again) w("SigOptional") else w("PsSig"), f.consent, { f.consent = it; touched() }, enabled = !busy, rows = 4, mono = f.consent.isNotEmpty())
            }
            if (here) {
                Gap(8)
                KvRow(w("PsSig"), w("PsLocalKey"), sub = f.mine, stack = false)
            }
            Gap(12)
            ErrBox(ui.troubles[FACENEW])
        }
    }
}

@Composable
fun FaceDialogs(host: Host) {
    val ui = host.ui
    val f = ui.face
    val (one, what) = ui.dialogArg.split('\n').let { it[0] to it.getOrElse(1) { "" } }
    fun leave() {
        ui.dialog = ""
        ui.troubles.remove(FACES)
        f.name = ""
    }
    when (ui.dialog) {
        "facename" -> Tell(if (ui.snap("persona")?.obj("more")?.optBoolean("named") == true) w("PsChangeName") else w("PsSetName"), { leave() }, leave = w("CfBack"), go = w("PsWrite"), can = f.name.isNotBlank() && !ui.busy(FACES), onGo = {
            if (f.name.isNotEmpty() && !ui.busy(FACES)) host.act("FaceName", "name" to f.name, face = FACES) { got -> if (got.optBoolean("ok")) { leave(); host.afterFace(got) } }
        }) { Field(w("FaceSummaryPersona"), f.name, { f.name = it; ui.troubles.remove(FACES) }, err = ui.troubles[FACES]?.human, tail = { Text("${f.name.codePointCount(0, f.name.length)} / 32", fontSize = 12.sp, modifier = Modifier.padding(end = 12.dp)) }) }
        "facerelease" -> Tell(w("FaceSummaryRelease"), { leave() }, msg = what + "\n" + w("PsSaidRelease"), leave = w("CfBack"), go = w("PsReleaseGo"), red = true, onGo = {
            leave()
            host.act("FaceRelease", "subject" to one, face = FACES) { host.afterFace(it) }
        })
        "facereseat" -> Tell(w("PsReseat"), { leave() }, msg = listOf(what, ui.snap("persona")?.obj("shown")?.arr("blocks")?.objects()?.flatMap { it.arr("lines").objects() }?.firstOrNull { it.optString("name").endsWith(one) }?.optString("sub").orEmpty()).filter { it.isNotEmpty() }.joinToString("\n"), leave = w("CfBack"), go = w("PsReseat"), onGo = {
            leave()
            host.act("FaceReseat", "entry" to one, face = FACES) { host.afterFace(it) }
        })
        "faceenter" -> {
            val t = ui.troubles[FACES]
            val name = ui.snap("persona")?.obj("more")?.arr("books")?.objects()?.firstOrNull { it.optString("chain") == one }?.optString("name").orEmpty()
            val busy = ui.busy(FACES)
            Tell(w("PsEnter"), { leave() }, msg = if (t == null) name + "\n" + w("EnterAtMost") else "", leave = if (busy) w("ToastClose") else w("CfBack"), go = if (busy) w("Entering") else if (t != null) w("U3Retry") else w("PsEnter"), onGo = {
                if (!busy) host.act("Rotate", "step" to "enroll", "chain" to one.toLong(), face = FACES) { got -> if (got.optBoolean("ok")) { if (ui.dialog == "faceenter") leave(); host.reread() } }
            }, extra = if (t == null) null else ({ Broken(host, t) { leave() } }))
        }
    }
}

@Composable
fun FaceHomeSheet(host: Host) {
    val ui = host.ui
    val f = ui.face
    val more = ui.snap("persona")?.obj("more")
    val home = more?.optLong("home") ?: 0
    val busy = ui.busy(FACES)
    fun leave() {
        ui.troubles.remove(FACES)
        ui.drop()
    }
    Sheet({ leave() }, if (home != 0L) w("PsMove") else w("PsOpen"), lock = busy, keys = {
        Leave(w("CfBack"), enabled = !busy) { leave() }
        Main(if (busy) w("ReadingBook") else w("PsWrite"), enabled = f.chain.isNotEmpty(), busy = busy) { host.act("FaceHome", "chain" to f.chain.toLong(), face = FACES) { got -> if (got.optBoolean("ok")) { ui.drop(); host.afterFace(got) } } }
    }) {
        Broken(host, ui.troubles[FACES]) { leave() }
        for (b in more?.arr("books")?.objects().orEmpty()) {
            val c = b.optString("chain")
            val now = b.optLong("chain") == home
            Rad(b.optString("name"), f.chain == c, if (now) w("PsCurrentHome") else if (!b.optBoolean("ok")) w("PsEnterFirst") else "", enabled = !now && b.optBoolean("ok") && !busy) { f.chain = c }
        }
    }
}
