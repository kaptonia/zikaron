package com.kaptonia.zikaron.app

import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import org.json.JSONObject

const val NET = "net"

fun netShown(ui: Ui): JSONObject? = ui.snap("settings")?.obj("shown")?.obj("network")

fun netMore(ui: Ui): JSONObject? = ui.snap("settings")?.obj("more")?.obj("network")

fun chainShown(ui: Ui, id: Long): JSONObject? = netShown(ui)?.arr("chains")?.objects()?.firstOrNull { it.optLong("chain") == id }

fun chainMore(ui: Ui, id: Long): JSONObject? = netMore(ui)?.arr("chains")?.objects()?.firstOrNull { it.optLong("chain") == id }

fun Host.readNet() {
    act("ReadChains")
    act("ReadChain")
    act("ReadChainGas")
}

@Composable
private fun Fault(host: Host) {
    val f = netMore(host.ui)?.obj("fault") ?: return
    val asks = f.optString("does") == "asks"
    ErrBox(Trouble("", f.optString("title"), f.optString("next"), f.optString("detail"), ""), key = if (asks) w("SetLogAsks") else w("SetProxy")) { if (asks) host.askLogs() else host.go(Place("proxy")) }
    Gap(8)
}

private fun Host.askLogs() {
    ui.net.typed = "${netShown(ui)?.optInt("logAsks") ?: 0}"
    ui.net.wrong = ""
    ui.ask("logasks")
}

private fun stateOf(c: JSONObject, reading: Boolean): String = if (reading) w("Reading") else c.obj("online")?.optString("word") ?: w("SetNotRead")

@Composable
private fun ReadOnce(host: Host, unread: Boolean) {
    val asked = remember { booleanArrayOf(false) }
    LaunchedEffect(unread) {
        if (!unread || asked[0]) return@LaunchedEffect
        asked[0] = true
        host.act("ReadChains")
    }
}

@Composable
fun NetPage(host: Host) {
    val ui = host.ui
    val s = netShown(ui)
    val reading = s?.optBoolean("reading") == true
    val hasKey = ui.vault?.has("anchor") == true
    ReadOnce(host, s != null && !reading && s.arr("chains").objects().any { !it.has("online") })
    Shell(w("SetChain"), if (reading) w("Reading") else s?.obj("state")?.optString("word").orEmpty(), refresh = { host.readNet() }) {
        if (s == null) return@Shell item { LoadingBox() }
        item {
            Banner(host)
            Fault(host)
        }
        val chains = s.arr("chains").objects()
        if (chains.isEmpty()) item { EmptyBox(w("SetNetworkNone"), Sym.cloudOff) }
        items(chains, key = { it.optString("chain") }) { c ->
            val down = c.obj("online")?.optString("kind") == "down"
            Li(c.optString("name"), listOf(c.obj("tag")?.optString("word").orEmpty(), stateOf(c, reading)).filter { it.isNotEmpty() }.joinToString(" · "), swrap = true, subRed = down && c.obj("online")?.optString("shade") == "bad", chev = true, onClick = { host.go(Place("chain", c.optString("chain"))) }, tr = c.obj("gas")?.obj("state")?.takeIf { hasKey }?.let { g -> { TailText(g.optString("word")) } })
        }
        item {
            Li(w("ChainAddNetwork"), icon = Sym.add, onClick = { host.addChain() })
            Sh(w("NetReadAnchor"))
            Tog(w("SetAutoAnchor"), s.optBoolean("autoAnchor")) { host.act("SetAutoAnchor", "on" to it, face = NET) }
            Tog(w("NetRestMode"), s.optBoolean("restOn")) { host.act("SetRestMode", "on" to it, face = NET) }
            KvRow(w("SetProxy"), s.optString("proxy"), icon = Sym.chevronRight, onClick = { host.proxyPage() }, stack = false)
            KvRow(w("SetLogAsks"), "${s.optInt("logAsks")}", icon = Sym.chevronRight, onClick = { host.askLogs() })
            Broken(host, ui.troubles[NET])
        }
    }
}

@Composable
private fun Node(url: String, sub: String, bad: Boolean, edit: (() -> Unit)?, say: String, drop: () -> Unit) = Li(url, sub, wrap = true, subRed = bad, onClick = edit, tr = { IconButton(onClick = drop) { Icon(Sym.close, contentDescription = say, tint = MaterialTheme.colorScheme.onSurfaceVariant) } })

fun specs(chain: Long, nodes: List<String>): String = if (nodes.isEmpty()) "$chain=" else nodes.joinToString(" ") { "$chain=$it" }

@Composable
fun ChainPage(host: Host, id: Long) {
    val ui = host.ui
    val c = chainShown(ui, id)
    val m = chainMore(ui, id)
    val hasKey = ui.vault?.has("anchor") == true
    val reading = netShown(ui)?.optBoolean("reading") == true
    val test = netMore(ui)?.optBoolean("test") == true
    fun ask(dialog: String, was: String = "") {
        ui.net.chain = id
        ui.net.typed = was
        ui.net.was = was
        ui.net.second = ""
        ui.net.wrong = ""
        ui.troubles.remove(NET)
        ui.ask(dialog)
    }
    ReadOnce(host, c != null && !reading && !c.has("online"))
    Shell(c?.optString("name").orEmpty(), refresh = { host.readNet() }) {
        if (c == null || m == null) return@Shell item { LoadingBox() }
        item {
            Banner(host)
            val t = m.obj("trouble")
            if (t != null) ErrBox(Trouble("", t.optString("title"), t.optString("next"), t.optString("detail"), "")) else Fault(host)
            Broken(host, ui.troubles[NET])
            KvRow(w("U3State"), stateOf(c, reading), red = c.obj("online")?.optString("shade") == "bad", stack = false)
            c.obj("tag")?.let { KvRow(w("ChainUse"), it.optString("word")) }
            if (hasKey) c.obj("gas")?.let { KvRow(w("GasHeld"), it.obj("state")?.optString("word").orEmpty(), red = it.obj("state")?.optString("shade") == "bad", stack = false) }
            if (hasKey) {
                Sh("Gas")
                val moves = c.arr("moves").objects()
                val rows = m.arr("moves").objects().associateBy { it.optString("id") }
                for (x in moves) {
                    val r = rows[x.optString("id")]
                    val run = x.obj("state")?.optString("shade") == "blue"
                    Li(x.optString("head"), x.optString("sub"), swrap = true, chev = r != null, lead = { if (run) Spin(24) else Icon(if (x.obj("state")?.optString("shade") == "ok") Sym.checkCircle else Sym.warning, contentDescription = null) }, onClick = if (r == null) null else ({ ui.lift("deposit", x.optString("id")) }))
                }
                Li(w("GasTopUp"), icon = Sym.qrCode2, chev = true, onClick = { ui.lift("fund", "$id") })
                for (b in c.arr("bridges").objects()) Li(b.optString("title"), b.optString("why"), icon = Sym.swapVert, swrap = true, enabled = b.optBoolean("open"), chev = true, onClick = { host.bridgeSheet(id, b.optLong("to")) })
                if (m.optBoolean("lanes")) Li(w("FindDeposit"), icon = Sym2.manageSearch, onClick = { ask("finddeposit") })
            }
            Sh(w("NetRpcTitle"))
            val nodes = m.arr("nodes").objects()
            val urls = nodes.map { it.optString("url") }
            for (n in nodes) {
                val u = n.optString("url")
                Node(u, n.text("why").orEmpty(), n.has("why"), { ask("node", u) }, w("RemoveNode")) { host.act("SetEndpoints", "specs" to specs(id, urls - u), face = NET) }
            }
            Li(w("NetRpcAdd"), icon = Sym.add, onClick = { ask("node") })
            Sh(w("NetLogIndexTitle"))
            for (x in c.arr("indexes").objects()) {
                val u = x.optString("url")
                Node(u, if (x.optBoolean("used")) "" else w("NetLogIndexIdle"), false, { ask("logindex", u) }, w("RemoveIndex")) { host.act("RemoveLogIndex", "chain" to "$id", "url" to u, face = NET) }
            }
            Li(w("NetLogIndexAdd"), icon = Sym.add, onClick = { ask("logindex") })
            if (netShown(ui)?.optBoolean("restOn") == true) {
                Sh("REST API")
                for (x in c.arr("rest").objects()) {
                    val base = x.optString("base")
                    val none = x.optString("key").isEmpty()
                    Node(base, listOf(x.optString("service"), if (none) w("NetRestNoKey") else w("KeySet") + x.optString("key").takeLast(4)).filter { it.isNotEmpty() }.joinToString(" · "), false, if (none) ({ ask("restkey", base) }) else null, w("RemoveRestWord")) { host.act("RemoveRest", "chain" to "$id", "base" to base, face = NET) }
                }
                Li(w("AddRestTitle"), icon = Sym.add, onClick = { ask("rest") })
            }
            val write = c.optBoolean("write")
            if (!write && !m.optBoolean("test")) {
                Sh(w("RecordActs"))
                if (!test) Li(w("ChainMakeWrite"), icon = Sym.swapHoriz, chev = true, onClick = { ui.net.chain = id; ui.troubles.remove(NET); ui.lift("movechain", "$id"); host.look() })
                if (c.optBoolean("removable")) Li(w("KitRemove"), icon = Sym.delete, onClick = { ask("dropchain") })
            }
            Gap(8)
            FoldRow(w("SetEvidence")) {
                KvRow(w("BasisChain"), "$id")
                if (m.has("from")) KvRow(w("BasisFrom"), "${m.optLong("from")}")
                for (x in m.arr("contracts").objects()) Long(x.optString("title"), x.optString("said"))
            }
        }
    }
}
