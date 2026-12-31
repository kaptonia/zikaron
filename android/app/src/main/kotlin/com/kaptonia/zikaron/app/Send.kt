package com.kaptonia.zikaron.app

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.json.JSONObject

const val SEND = "send"

@Composable
private fun Small(text: String) = Text(text, fontSize = 12.sp, lineHeight = 16.sp, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(horizontal = 24.dp, vertical = 4.dp))

@Composable
private fun Why(host: Host, f: Trouble) {
    val fix = if (f.go == "net") w("GoNetSettings") to { host.go(Place("net")) } else host.fixOf(f)
    ErrBox(f, key = fix?.first) {
        if (f.go != "copy") host.ui.drop()
        fix?.second?.invoke()
    }
}

@Composable
fun SendSheet(host: Host) {
    val ui = host.ui
    val s = ui.snap("send")
    val x = s?.obj("shown") ?: JSONObject()
    val sending = ui.busy(SEND) || x.optBoolean("sending")
    val estimating = x.optBoolean("estimating") || s?.optBoolean("following") == true
    val gas = x.text("gas")
    val unsent = ui.troubles[SEND]
    val noest = s?.obj("estimateFailed")?.let(::troubleOf)?.takeIf { gas == null && !estimating && unsent == null }
    val why = unsent ?: noest
    val lots = s?.optInt("lots") ?: 0
    val title = when {
        unsent != null -> w("LampRefused")
        noest != null -> w("U3NoEstimateTitle")
        lots + ui.sent > 1 -> Words.fill("SendCount", "${ui.sent + 1}", "${lots + ui.sent}")
        else -> w("U3SendTitle")
    }
    fun leave() {
        ui.troubles.remove(SEND)
        ui.sent = 0
        ui.drop()
        host.look()
    }
    Sheet({ leave() }, title, lock = sending, keys = {
        Leave(w("CfBack"), enabled = !sending) { leave() }
        if (why != null) Main(w("U3Retry"), busy = estimating) {
            ui.troubles.remove(SEND)
            host.act("EstimateGas", "count" to x.optInt("count"))
        } else Main(if (sending) w("U3Sending") else if (gas == null) w("U3Estimating") else w("U3SendGo"), busy = sending || gas == null) {
            host.act("SendBatch", "count" to x.optInt("count"), face = SEND) { got ->
                if (!got.optBoolean("ok")) return@act
                ui.drop()
                ui.say(Words.fill("SaidSubmitted", "${x.optInt("count")}"))
                ui.sent++
                host.after {
                    if (lots > 1 && ui.shell?.obj("sendNow")?.optString("kind") == "can") host.openSend(ui.sent) else ui.sent = 0
                }
            }
        }
    }) {
        if (why != null) {
            Why(host, why)
            Gap(8)
        }
        KvRow(w("LedgerEntries"), x.optString("first"))
        if (why == null) {
            KvRow(w("U3GasUsed"), gas ?: w("U3Estimating"))
            KvRow(w("U3FeeCap"), if (gas == null) w("U3Estimating") else x.optString("cap"))
            x.text("source")?.let { Small(it) }
            x.text("left")?.let { Small(it) }
            s?.text("next")?.let { Small(Words.fill("PsSendThen", it)) }
        }
    }
}

@Composable
fun UpgradeSheet(host: Host) {
    val ui = host.ui
    val u = ui.snap("send")?.obj("shown")?.obj("upgrade") ?: JSONObject()
    val done = u.optBoolean("done")
    val handed = u.optBoolean("handed")
    val walks = u.optBoolean("walking")
    val note = u.text("note")
    val stopped = u.text("stopped") ?: ui.troubles["upgrade"]?.human
    val ready = u.optBoolean("ready")
    fun leave() {
        ui.troubles.remove("upgrade")
        ui.drop()
        host.look()
    }
    Sheet({ leave() }, w("UpTitle"), keys = {
        if (done || handed) Main(w("WizFinish")) { leave() }
        else {
            Leave(w("WizLater")) { leave() }
            if (!walks) Main(if (ready) w("UpConfirmGo") else w("U3Estimating"), enabled = ui.shell?.obj("maySend")?.optBoolean("ok") == true, busy = !ready && stopped == null) { host.act("Upgrade", face = "upgrade") }
        }
    }) {
        if (handed) return@Sheet Bann(w("FaultNextUpgradeHanded"), w("FaultWhatUpgradeHanded"), bad = true)
        Column(Modifier.padding(horizontal = 24.dp)) {
            var first = true
            Steps(u.arr("steps").objects().map { x ->
                val st = x.obj("state")
                val kind = st?.optString("kind")
                val ok = kind == "ok"
                val mine = !ok && first
                if (mine) first = false
                val said = st?.optString("word").orEmpty()
                StepRow(x.optString("title"), if (ok || done) "done" else if (mine && walks) "now" else if (mine && stopped != null) "bad" else "todo", if (mine && stopped != null) Words.fill("UpStoppedAt", stopped) else said)
            })
            if (!done && !walks && note != null) Text(note, fontSize = 16.sp, lineHeight = 24.sp, modifier = Modifier.padding(top = 8.dp))
        }
    }
}
