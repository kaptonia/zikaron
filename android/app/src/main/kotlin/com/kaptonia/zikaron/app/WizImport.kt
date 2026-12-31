package com.kaptonia.zikaron.app

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.json.JSONObject

const val FACE = "import"

private const val SHORT = 8

@Composable
fun pwTail(a: String, b: String): (@Composable () -> Unit)? = if (b.isNotEmpty() && a == b) ({ Icon(Sym.check, contentDescription = null, tint = MaterialTheme.colorScheme.onSurfaceVariant) }) else null

fun pwShort(a: String, b: String): String? = if (b.isNotEmpty() && a.length < SHORT) w("FaultWhatPasswordShort") else null

fun pwOther(a: String, b: String): String? = if (b.isNotEmpty() && b.length >= a.length && a != b) w("FaultWhatPasswordsDiffer") else null

fun pwFit(a: String, b: String): Boolean = a.length >= SHORT && a == b

@Composable
fun ImportKey(host: Host, act: MainActivity, leave: () -> Unit, came: (Boolean) -> Unit) {
    val ui = host.ui
    val m = ui.wiz.import
    val busy = ui.busy(FACE)
    val touched = { ui.troubles.remove(FACE); m.refused = "" }
    fun clear() {
        m.file?.let { p -> host.run { e -> e.done(p.file.path) } }
        m.clear()
        ui.troubles.remove(FACE)
    }
    val need = when (m.tab) {
        "words" -> if (m.words.all { it.isNotBlank() }) "" else w("IdTabWords")
        "hex" -> if (m.hex.isBlank()) w("IdTabHex") else if (m.password.isEmpty()) w("KeyFilePassword") else if (m.again.isEmpty()) w("IdPasswordAgain") else ""
        else -> if (m.file == null) w("IdTabFile") else if (m.filePassword.isEmpty()) w("IdFilePassword") else ""
    }
    val fit = when (m.tab) {
        "words" -> wordsReady(m.words)
        "hex" -> pwFit(m.password, m.again)
        else -> true
    }
    if (m.tab != "file") Secure()
    Page(w("IdImportTitle"), { clear(); leave() }, held = busy, foot = {
        FootBar(if (need.isEmpty() || busy) "" else Words.fill("GrantStillNeed", need)) {
            Main(if (busy) quiet(w("VaultBusy")) else w("IdDoImportGo"), enabled = need.isEmpty() && fit && m.refused != m.sig(), busy = busy) {
                val sig = m.sig()
                val cells = arrayListOf<Pair<String, Any?>>("seat" to if (m.tab == "words") "author" else m.seat, "label" to m.label.trim(), "network" to ui.shown("wizard").optString("network"))
                fun go() = host.act("ImportIdentity", *cells.toTypedArray(), face = FACE) { got ->
                    if (!got.optBoolean("ok")) {
                        m.refused = sig
                        return@act
                    }
                    val key = m.tab == "hex"
                    clear()
                    came(key)
                }
                when (m.tab) {
                    "words" -> {
                        cells += "words" to m.words.joinToString(" ") { it.trim() }
                        go()
                    }
                    "hex" -> host.room("out") { dir ->
                        cells += "key" to m.hex.trim()
                        cells += "keyfile" to json("password" to m.password, "again" to m.again, "dir" to dir)
                        go()
                    }
                    else -> {
                        cells += "path" to m.file?.file?.path.orEmpty()
                        cells += "password" to m.filePassword
                        go()
                    }
                }
            }
        }
    }) {
        TabsRow(listOf("words" to w("IdTabWords"), "hex" to w("IdTabHex"), "file" to w("IdTabFile")), m.tab) { k -> if (!busy) { m.tab = k; touched() } }
        ui.troubles[FACE]?.let {
            Gap(12)
            ErrBox(it)
        }
        Gap(12)
        when (m.tab) {
            "words" -> {
                Box(Modifier.padding(horizontal = 16.dp)) { ImportBoard(m.words, !busy, { act.pasted()?.let { m.words = wordsTyped(emptyWords(), 0, it).first; touched() } }) { m.words = it; touched() } }
                FormCol(20) { Field(optional(w("IdLabel")), m.label, { m.label = it.take(40); touched() }, enabled = !busy) }
            }
            "hex" -> {
                FormCol(8) {
                    Field(w("IdTabHex"), m.hex, { m.hex = it.filterNot(Char::isWhitespace); touched() }, enabled = !busy, secret = true, help = w("IdHexHint"), tail = {
                        IconButton(onClick = { act.pasted()?.let { m.hex = it.filterNot(Char::isWhitespace); touched() } }, enabled = !busy) { Icon(Sym.contentPaste, contentDescription = w("MenuPaste"), tint = MaterialTheme.colorScheme.onSurfaceVariant) }
                    })
                }
                Seat(m, busy, touched)
                FormCol {
                    Field(optional(w("IdLabel")), m.label, { m.label = it.take(40); touched() }, enabled = !busy)
                    Field(w("KeyFilePassword"), m.password, { m.password = it; touched() }, enabled = !busy, secret = true, help = w("IdPasswordHint"), err = pwShort(m.password, m.again))
                    Field(w("IdPasswordAgain"), m.again, { m.again = it; touched() }, enabled = !busy, secret = true, err = pwOther(m.password, m.again), tail = pwTail(m.password, m.again))
                }
            }
            else -> {
                FormCol(8) {
                    PickField(w("IdTabFile"), m.file?.let { middle(it.name, 28) }.orEmpty(), Sym2.fileOpen, enabled = !busy) {
                        act.pick { p ->
                            if (p == null) return@pick
                            m.file?.let { old -> host.run { e -> e.done(old.file.path) } }
                            m.file = p
                            touched()
                        }
                    }
                    Field(w("IdFilePassword"), m.filePassword, { m.filePassword = it; touched() }, enabled = !busy, secret = true)
                }
                Seat(m, busy, touched)
                FormCol { Field(optional(w("IdLabel")), m.label, { m.label = it.take(40); touched() }, enabled = !busy) }
            }
        }
        if (m.tab == "words" || m.seat == "author") Text(w("OneWriter"), fontSize = 14.sp, lineHeight = 20.sp, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(start = 16.dp, end = 16.dp, top = 16.dp))
    }
}

@Composable
private fun Seat(m: Import, busy: Boolean, touched: () -> Unit) {
    Text(w("IdImportSeat"), fontSize = 14.sp, lineHeight = 20.sp, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(start = 16.dp, end = 16.dp, top = 20.dp))
    Seg(listOf("author" to w("IdSeatAuthor"), "grantee" to w("IdSeatGrantee")), m.seat, enabled = !busy) { m.seat = it; touched() }
}

@Composable
fun KeyUnsaved(host: Host) {
    val ui = host.ui
    Tell(w("KeyFileUnsaved"), { ui.dialog = ""; host.keyStored(false) }, msg = w("KeyFileWhy"), leave = w("WizLater"), go = w("ReadNetSave"), onGo = { ui.dialog = ""; host.storeKey() })
}

fun faultOf(got: JSONObject): Trouble? = got.obj("fault")?.let(::troubleOf)
