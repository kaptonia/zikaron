package com.kaptonia.zikaron.app

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import org.json.JSONObject

const val REROOT = "reroot"

private val COMMON = listOf("1", "10", "42161", "8453")

fun Host.rerootGo(m: JSONObject, r: JSONObject?) {
    val go = m.optString("go")
    val chain = go.substringAfterLast(':', "").toLongOrNull()
    val done: (JSONObject) -> Unit = { got -> if (got.optBoolean("ok")) sendOnce() }
    when {
        go == "write:reroot" -> act("FaceReroot", "to" to m.optString("new"), face = REROOT, done = done)
        go == "write:genesis" -> act("Genesis", "statement" to "", face = REROOT, done = done)
        go.startsWith("write:home") && chain != null -> act("FaceHome", "chain" to chain, face = REROOT, done = done)
        go == "write:origin" -> act("FaceOrigin", "from" to m.optString("old"), face = REROOT, done = done)
        go == "send" -> openSend()
        go == "reread" -> {
            ui.troubles.remove(REROOT)
            reread()
        }
        go == "fee" -> if (r?.obj("fee") == null) act("FaceRerootFee", "go" to false, face = REROOT) else ui.lift("rerootfee")
        go.startsWith("switch:") -> act("SwitchIdentity", "id" to go.substringAfter(':'), face = REROOT)
        go == "finish" -> {
            ui.face.tab = "0"
            back()
        }
    }
}

@OptIn(androidx.compose.foundation.layout.ExperimentalLayoutApi::class)
@Composable
fun RerootPage(host: Host) {
    val ui = host.ui
    val f = ui.face
    val s = ui.snap("persona")
    val m = s?.obj("shown")?.obj("reroot")
    val r = s?.obj("reroot")
    val started = m?.has("new") == true
    val busy = ui.busy(REROOT) || r?.has("busy") == true
    if (ui.fresh.page > 0 && !started) return FreshWordsPage(host, w("PsReroot"), REROOT, go = w("IdDoConfirm"), busy = ui.busy(REROOT), extra = {}, leave = { host.look() }) { answers ->
        host.act("FaceRerootMake", "answers" to answers, "label" to ui.fresh.label.trim(), "chain" to f.chain.toLong(), face = REROOT) { got -> if (got.optBoolean("ok")) { ui.fresh.clear(); host.look() } }
    }
    val trouble = if (f.chain.isEmpty()) null else uniffi.zikaron_mobile.rerootChainTrouble(f.chain)
    val waits = started && m!!.optString("go") == "reread"
    LaunchedEffect(waits, s?.obj("shown")?.optString("read"), busy) {
        if (waits && !busy) {
            kotlinx.coroutines.delay(12_000)
            host.reread()
        }
    }
    val why = m?.text("why")?.takeIf { it.isNotEmpty() }
    Shell(w("PsReroot"), foot = if (m == null) null else if (!started) ({
        FootBar {
            Main(w("RotStart"), enabled = f.chain.isNotEmpty() && trouble == null && ui.shell?.has("mayWrite") != true, busy = busy) {
                val label = ui.fresh.label
                host.freshWords(REROOT) { ui.fresh.label = label }
            }
        }
    }) else ({
        val go = m.optString("go")
        FootBar {
            if (go != "finish") Leave(w("PsLater")) { host.back() }
            Main(when {
                go.startsWith("write") -> w("PsWrite")
                go == "send" -> w("U3SendTitle")
                go == "fee" -> if (busy) w("FeeSending") else w("PsSendFee")
                go.startsWith("switch") -> w("PsToNew")
                go == "finish" -> w("WizFinish")
                else -> w("PsReread")
            }, enabled = why == null || go == "reread" || go == "fee", busy = busy) { host.rerootGo(m, r) }
        }
    })) {
        if (m == null) return@Shell item { if (s?.obj("more")?.optBoolean("reading") == true) LoadingBox(w("ReadingFaces")) else EmptyBox(w("PsNotMoved"), Sym2.moveUp, key = w("PsReread"), tonal = true) { host.reread() } }
        item {
            Banner(host)
            if (!started) {
                Long(w("PsOldRoot"), m.optString("old"))
                r?.text("home")?.let { KvRow(w("PsTabHome"), it) }
                FormCol { Field(w("RerootNameOptional"), ui.fresh.label, { ui.fresh.label = it.take(32) }) }
                Sh(w("RerootChain"))
                androidx.compose.foundation.layout.FlowRow(Modifier.padding(horizontal = 16.dp, vertical = 4.dp), horizontalArrangement = androidx.compose.foundation.layout.Arrangement.spacedBy(8.dp)) {
                    for (c in COMMON) androidx.compose.material3.FilterChip(selected = f.chain == c, onClick = { f.chain = c }, label = { androidx.compose.material3.Text(chainName(host, c)) }, leadingIcon = if (f.chain == c) ({ androidx.compose.material3.Icon(Sym.check, contentDescription = null, modifier = Modifier.size(18.dp)) }) else null)
                }
                Gap(8)
                FormCol { Field(w("PsHomeChainId"), f.chain, { f.chain = digits(it, 15) }, digits = true, err = trouble) }
                Gap(12)
                Broken(host, ui.troubles[REROOT])
                return@item
            }
            val steps = m.arr("steps").objects()
            val now = m.optInt("now")
            val fee = r?.obj("fee")
            val poor = fee != null && !fee.optBoolean("can")
            fun row(i: Int): StepRow {
                val x = steps[i]
                val st = if (x.optBoolean("done") || i < now) "done" else if (i > now) "todo" else if (poor) "bad" else if (busy || r?.optBoolean("waiting") == true || m.optString("go") == "reread") "now" else "at"
                return StepRow(x.optString("title"), st, if (i == now) r?.text("sub").orEmpty() else "")
            }
            val old = steps.indices.filter { it < 4 }
            val new = steps.indices.filter { it > 3 }
            Sh(w("PsInOld"))
            Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp)) { Steps(old.map(::row)) }
            Sh(w("PsInNew"))
            Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp)) { Steps(new.map(::row)) }
            Gap(8)
            if (poor) {
                Bann(fee!!.optString("next"), w("FaultWhatInsufficientFunds"), bad = true)
                Long(w("NewRootAddress"), fee.optString("to"))
            } else why?.let { Bann(it, icon = Sym.warning) }
            Gap(8)
            Broken(host, ui.troubles[REROOT])
            if (!poor) FoldRow(w("SetEvidence")) {
                Long(w("PsOldRoot"), m.optString("old"))
                Long(w("PsNewRoot"), m.optString("new"))
                r?.text("chain")?.let { KvRow(w("PsTabHome"), it) }
            }
        }
    }
}

@Composable
private fun chainName(host: Host, id: String): String = host.ui.snap("settings")?.obj("more")?.obj("network")?.arr("chains")?.objects()?.firstOrNull { it.optString("chain") == id }?.optString("name")?.ifEmpty { null } ?: when (id) {
    "1" -> w("DeployMainnet")
    "10" -> "OP Mainnet"
    "42161" -> "Arbitrum One"
    else -> "Base"
}

@Composable
fun RerootFeeSheet(host: Host) {
    val ui = host.ui
    val fee = ui.snap("persona")?.obj("reroot")?.obj("fee")
    val busy = ui.busy(REROOT)
    fun leave() {
        ui.drop()
    }
    Sheet({ leave() }, w("PsStepFee"), lock = busy, keys = {
        Leave(w("CfBack"), enabled = !busy) { leave() }
        Main(if (busy) w("FeeSending") else w("PsSendFee"), enabled = fee?.optBoolean("can") == true, busy = busy) { host.act("FaceRerootFee", "go" to true, face = REROOT) { got -> if (got.optBoolean("ok")) { ui.drop(); host.reread() } } }
    }) {
        Broken(host, ui.troubles[REROOT]) { leave() }
        KvRow(Words.fill("PsTransfer", fee?.optString("give").orEmpty()), "")
        KvRow(w("NetGroup"), fee?.optString("chain").orEmpty(), stack = false)
        KvRow(w("U3FeeCap"), fee?.optString("cost").orEmpty(), stack = false)
        fee?.text("to")?.let { Long(w("NewRootAddress"), it) }
    }
}
