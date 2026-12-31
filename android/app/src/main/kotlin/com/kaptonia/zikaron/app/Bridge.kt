package com.kaptonia.zikaron.app

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay

const val BRIDGE = "bridge"

private const val PAUSE_MS = 400L

private const val TRIAL = "bridgetrial"

fun Host.bridgeSheet(from: Long, to: Long) {
    val n = ui.net
    n.from = from
    n.to = to
    n.amount = ""
    n.sure = false
    ui.troubles.remove(BRIDGE)
    ui.lift("bridge")
    look()
}

@Composable
fun BridgeSheet(host: Host) {
    val ui = host.ui
    val n = ui.net
    val b = ui.snap("settings")?.obj("more")?.obj("bridge")
    val sending = ui.busy(BRIDGE) || b?.optBoolean("sending") == true
    val f = ui.troubles[BRIDGE]
    val trial = ui.troubles[TRIAL]?.takeIf { n.amount.isNotBlank() && b?.has("why") != true }
    val all = n.amount == "all"
    val ready = b?.has("fee") == true && b.text("bad") == null
    LaunchedEffect(n.amount, n.to) {
        if (n.amount.isBlank() || n.sure) return@LaunchedEffect
        delay(PAUSE_MS)
        host.act("Bridge", "from" to n.from, "to" to n.to, "amount" to n.amount.trim(), "estimate" to true, face = TRIAL) { if (ui.sheet != "bridge") ui.troubles.remove(TRIAL) }
    }
    LaunchedEffect(b?.text("amount")) { if (all && b?.optBoolean("all") == true) b.text("amount")?.let { n.amount = it } }
    fun leave() {
        ui.troubles.remove(BRIDGE)
        n.amount = ""
        n.sure = false
        ui.drop()
    }
    Sheet({ leave() }, if (n.sure) w("DepositSure") else b?.optString("title").orEmpty(), lock = sending, keys = {
        if (n.sure) {
            Leave(w("WizPrev"), enabled = !sending) { n.sure = false; ui.troubles.remove(BRIDGE) }
            Main(if (sending) w("DepositSending") else if (f != null) w("U3Retry") else w("BridgeGo"), busy = sending, red = true) { host.act("Bridge", "from" to n.from, "to" to n.to, "amount" to n.amount.trim(), "estimate" to false, face = BRIDGE) { got -> if (got.optBoolean("ok")) leave() } }
        } else {
            Leave(w("CfBack")) { leave() }
            Main(w("WizardNext"), enabled = ready, busy = b?.optBoolean("trying") == true) { n.sure = true }
        }
    }) {
        if (f != null) { Broken(host, f); Gap(8) }
        KvRow(w("BridgeFrom"), b?.optString("from").orEmpty())
        val others = b?.arr("others")?.objects().orEmpty()
        if (!n.sure && others.size > 1) {
            Sh(w("BridgeTo"))
            for (x in others) Rad(x.optString("name"), x.optLong("chain") == n.to) { n.to = x.optLong("chain"); host.look() }
        } else KvRow(w("BridgeTo"), b?.optString("to").orEmpty())
        if (n.sure) KvRow(w("BridgeAmount"), b?.optString("sum").orEmpty()) else FormCol {
            Field(b?.optString("label").orEmpty(), if (all) "" else n.amount, { n.amount = it.filter { c -> c.isDigit() || c == '.' }.take(40); host.look() }, err = b?.text("bad") ?: b?.text("why") ?: trial?.human, help = b?.text("have").orEmpty(), tail = { TextButton(onClick = { n.amount = "all"; host.look() }) { Text(w("U3FilterAll")) } })
        }
        if (!n.sure) (b?.text("next")?.takeIf { b.has("why") } ?: trial?.next?.takeIf { it.isNotEmpty() })?.let { Column(Modifier.padding(horizontal = 20.dp)) { KeySay(it) } }
        KvRow(w("BridgeFee"), b?.text("fee") ?: if (b?.optBoolean("trying") == true) w("U3Estimating") else "–", stack = false)
        KvRow(w("BridgeArrive"), b?.optString("arrive").orEmpty(), stack = false)
        KvRow(w("BridgeRoute"), b?.optString("route").orEmpty(), stack = false)
        b?.text("txs")?.let { KvRow(w("SendTx"), it, stack = false) }
    }
}

@Composable
fun DepositSheet(host: Host) {
    val ui = host.ui
    val chains = netMore(ui)?.arr("chains")?.objects().orEmpty()
    val m = chains.firstOrNull { c -> c.arr("moves").objects().any { it.optString("id") == ui.arg } }
    val r = m?.arr("moves")?.objects()?.firstOrNull { it.optString("id") == ui.arg }
    val x = m?.let { chainShown(ui, it.optLong("chain")) }?.arr("moves")?.objects()?.firstOrNull { it.optString("id") == ui.arg }
    Sheet({ ui.drop() }, w("DepositInfo"), keys = { Leave(w("ToastClose")) { ui.drop() } }) {
        if (r == null) return@Sheet EmptyBox(w("BridgeDone"), Sym.checkCircle)
        KvRow(w("U3State"), x?.optString("sub").orEmpty(), stack = false)
        KvRow(w("BridgeAmount"), r.optString("amount"), stack = false)
        KvRow(w("BridgeFrom"), chainShown(ui, m.optLong("chain"))?.optString("name").orEmpty())
        KvRow(w("BridgeTo"), r.optString("to"))
        KvRow(w("SentAt"), r.optString("began"), stack = false)
        r.text("tx")?.takeIf { it.isNotEmpty() }?.let { Long(w("TxHashWord"), it) }
        r.text("url")?.let { u -> Li(w("OpenExplorer"), icon = Sym2.travelExplore, onClick = { host.openUrl(u) }, tr = { Icon(Sym.openInNew, contentDescription = null) }) }
    }
}

@Composable
fun FundSheet(host: Host) {
    val ui = host.ui
    val to = ui.vault?.text("anchor") ?: return
    val id = ui.arg
    Sheet({ ui.drop() }, w("GasTopUp"), chainShown(ui, id.toLongOrNull() ?: 0)?.optString("name").orEmpty(), keys = {
        Leave(w("CfBack")) { ui.drop() }
        Main(w("IdDoCopy")) { host.copy(to) }
    }) {
        Column(Modifier.fillMaxWidth().padding(horizontal = 24.dp), horizontalAlignment = Alignment.CenterHorizontally) {
            QrCode("ethereum:$to@$id", 240, name = to)
            Text(to.chunked(21).joinToString("\n"), fontSize = 14.sp, lineHeight = 22.sp, textAlign = TextAlign.Center, fontFamily = androidx.compose.ui.text.font.FontFamily.Monospace)
            Text(w("WizGasScan"), fontSize = 12.sp, lineHeight = 16.sp, modifier = Modifier.padding(top = 8.dp))
        }
    }
}
