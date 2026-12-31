package com.kaptonia.zikaron.app

import androidx.compose.foundation.layout.Column
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.runtime.Composable
import org.json.JSONObject

private val KINDS = listOf("HTTP", "HTTPS", "SOCKS5", "SOCKS4")

@Composable
fun NetDialogs(host: Host) {
    val ui = host.ui
    val n = ui.net
    val id = n.chain
    val busy = ui.busy(NET)
    fun leave() {
        ui.dialog = ""
        ui.troubles.remove(NET)
        n.typed = ""
        n.second = ""
        n.was = ""
        n.wrong = ""
    }
    fun type(v: String) {
        n.typed = v
        n.wrong = ""
        ui.troubles.remove(NET)
    }
    val f = ui.troubles[NET]
    val err = n.wrong.ifEmpty { f?.let { it.human + it.next }.orEmpty() }.takeIf { it.isNotEmpty() }
    val done: (JSONObject) -> Unit = { got -> if (got.optBoolean("ok")) leave() }
    when (ui.dialog) {
        "logasks" -> {
            val ok = n.typed.toIntOrNull()?.let { it in 1..1000 } == true
            Tell(w("SetLogAsks"), { leave() }, leave = w("CfBack"), go = w("ReadNetSave"), can = ok && n.typed != "${netShown(ui)?.optInt("logAsks")}", onGo = { if (ok) host.act("SetLogAsks", "n" to n.typed.toInt(), face = NET, done = done) }) { Field(w("AsksField"), n.typed, { type(digits(it, 4)) }, digits = true, err = if (!ok && n.typed.isNotEmpty()) w("LogAsksRange") else err) }
        }
        "node" -> Tell(if (n.was.isEmpty()) w("NetRpcAdd") else w("EditNode"), { leave() }, leave = w("CfBack"), go = if (n.was.isEmpty()) w("ReadNetAdd") else w("ReadNetSave"), can = n.typed.isNotBlank() && n.typed.trim() != n.was && !busy, onGo = {
            val typed = n.typed.trim()
            if (typed.isEmpty() || busy) return@Tell
            if (typed == n.was) return@Tell leave()
            val urls = chainMore(ui, id)?.arr("nodes")?.objects().orEmpty().map { it.optString("url") }
            host.run { e ->
                val why = e.nodeRefused(id.toULong(), typed)
                host.main.post {
                    if (why != null) n.wrong = why
                    else host.act("SetEndpoints", "specs" to specs(id, if (n.was.isEmpty()) urls + typed else urls.map { if (it == n.was) typed else it }), face = NET) { got -> if (got.optBoolean("ok")) { leave(); host.readNet() } }
                }
            }
        }) { Field(w("NodeAddress"), n.typed, ::type, err = err) }
        "logindex" -> Tell(if (n.was.isEmpty()) w("NetLogIndexAdd") else w("EditIndex"), { leave() }, msg = w("NetLogIndexNote"), leave = w("CfBack"), go = if (n.was.isEmpty()) w("ReadNetAdd") else w("ReadNetSave"), can = n.typed.isNotBlank() && n.typed.trim() != n.was && !busy, onGo = {
            val (typed, was) = n.typed.trim() to n.was
            if (typed.isEmpty() || busy) return@Tell
            if (typed == was) return@Tell leave()
            fun add() = host.act("AddLogIndex", "chain" to "$id", "url" to typed, face = NET) { got -> if (got.optBoolean("ok")) leave() else if (was.isNotEmpty()) host.act("AddLogIndex", "chain" to "$id", "url" to was) }
            if (was.isEmpty()) add() else host.act("RemoveLogIndex", "chain" to "$id", "url" to was, face = NET) { got -> if (got.optBoolean("ok")) add() }
        }) { Field(w("NodeAddress"), n.typed, ::type, err = err) }
        "rest" -> Tell(w("AddRestTitle"), { leave() }, leave = w("CfBack"), go = w("ReadNetAdd"), can = n.typed.isNotBlank() && !busy, onGo = { if (n.typed.isNotBlank() && !busy) host.act("AddRest", "chain" to "$id", "base" to n.typed.trim(), "key" to n.second, face = NET, done = done) }) {
            Column {
                Field(w("NetRestBase"), n.typed, ::type, err = err)
                Gap(12)
                Field(w("NetRestKey"), n.second, { n.second = it; ui.troubles.remove(NET) }, secret = true)
            }
        }
        "restkey" -> Tell(w("FillKey"), { leave() }, msg = n.was, leave = w("CfBack"), go = w("ReadNetSave"), can = n.second.isNotBlank() && !busy, onGo = { if (n.second.isNotBlank() && !busy) host.act("AddRest", "chain" to "$id", "base" to n.was, "key" to n.second, face = NET, done = done) }) { Field(w("NetRestKey"), n.second, { n.second = it; ui.troubles.remove(NET) }, secret = true, err = err) }
        "dropchain" -> Tell(Words.fill("RemoveChainAsk", chainShown(ui, id)?.optString("name").orEmpty()), { leave() }, leave = w("CfBack"), go = w("KitRemove"), red = true, onGo = {
            ui.dialog = ""
            host.act("RemoveChain", "chain" to "$id", face = NET) { got -> if (got.optBoolean("ok") && ui.nav.here.page == "chain") host.back() }
        })
        "finddeposit" -> Tell(w("FindDeposit"), { leave() }, leave = w("CfBack"), go = if (busy) w("Reading") else w("FindGo"), can = n.typed.isNotBlank() && !busy, onGo = { if (n.typed.isNotBlank() && !busy) host.act("ReadBridges", "scan" to false, "find" to org.json.JSONArray().put(id).put(n.typed.trim()), face = NET, done = done) }) { Field(w("TxHashWord"), n.typed, { type(packed(it)) }, enabled = !busy, mono = true, rows = if (n.typed.length > 26) 3 else 1, err = err) }
    }
}

@Composable
fun NetAddPage(host: Host) = Shell(w("ChainAddNetwork"), held = host.ui.flying("chaincheck") || host.ui.busy(WIZ), foot = { CustomFoot(host, {}, if (host.ui.shell?.optBoolean("noNodes") == true) "ChooseChain" else "AddChain") { host.back(); host.readNet() } }) { item { CustomChain(host) } }

fun Host.proxyPage() {
    val p = netMore(ui)?.obj("proxy")
    val n = ui.net
    n.mode = p?.optString("mode") ?: "system"
    n.kind = p?.text("kind")?.ifEmpty { null } ?: "HTTP"
    n.cells = listOf(p?.optString("host").orEmpty(), p?.optString("port").orEmpty(), p?.optString("user").orEmpty(), "")
    ui.troubles.remove(NET)
    go(Place("proxy"))
}

@Composable
fun ProxyPage(host: Host) {
    val ui = host.ui
    val n = ui.net
    val p = netMore(ui)?.obj("proxy")
    val saved = p?.optString("mode") == "custom"
    val kept = saved && p?.optBoolean("hasPass") == true && n.kind == p.optString("kind") && n.cells[0] == p.optString("host") && n.cells[1] == p.optString("port") && n.cells[2] == p.optString("user")
    val four = n.kind == "SOCKS4"
    val got = uniffi.zikaron_mobile.proxyCheck(n.kind, if (four) n.cells.take(3) + "" else n.cells)
    val same = kept && n.cells[3].isEmpty()
    fun put(at: Int, v: String) {
        ui.troubles.remove(NET)
        if (at == 0) uniffi.zikaron_mobile.proxySplit(n.kind, v.trim())?.let { x ->
            n.kind = x.kind
            n.cells = x.cells
            return
        }
        n.cells = n.cells.toMutableList().also { it[at] = v }
    }
    fun choose(mode: String) {
        n.mode = mode
        ui.troubles.remove(NET)
        if (mode != "custom") host.act("SetProxy", "choice" to mode, face = NET) { host.readNet() }
    }
    Shell(w("SetProxy"), foot = if (n.mode != "custom") null else ({
        FootBar { Main(w("ReadNetSave"), enabled = !same && got.whole != null && (got.cells[2].isEmpty()), busy = ui.busy(NET)) { host.act("SetProxy", "choice" to got.whole, face = NET) { a -> if (a.optBoolean("ok")) { n.cells = n.cells.take(3) + ""; host.back(); host.readNet() } } } }
    })) {
        item {
            Broken(host, ui.troubles[NET])
            Rad(w("ProxySystem"), n.mode == "system") { choose("system") }
            Rad(w("ProxyOff"), n.mode == "none") { choose("none") }
            Rad(w("ProxyManual"), n.mode == "custom") { choose("custom") }
            if (n.mode != "custom") return@item
            Seg(KINDS.map { it to it }, n.kind) { n.kind = it }
            FormCol(4) {
                Field(w("ProxyCellHost"), n.cells[0], { put(0, it) }, err = got.cells[0].ifEmpty { null }, tail = { IconButton(onClick = { host.activity?.pasted()?.let { put(0, it) } }) { Icon(Sym.contentPaste, contentDescription = w("MenuPaste")) } })
                Field(w("ProxyCellPort"), n.cells[1], { put(1, digits(it, 5)) }, digits = true, err = got.cells[1].ifEmpty { null })
                Field(if (four) w("UserIdOptional") else w("UserOptional"), n.cells[2], { put(2, it) }, err = got.cells[2].ifEmpty { null })
                if (!four) Field(if (kept) w("PassSet") else w("PassOptional"), n.cells[3], { put(3, it) }, secret = true, err = got.cells[3].ifEmpty { null })
            }
        }
    }
}

@Composable
fun MoveChainSheet(host: Host) {
    val ui = host.ui
    val m = ui.snap("settings")?.obj("more")?.obj("moving")
    val busy = ui.busy(NET)
    fun leave() {
        ui.troubles.remove(NET)
        ui.drop()
    }
    Sheet({ leave() }, w("ChainMoveTitle"), lock = busy, keys = {
        Leave(w("CfBack"), enabled = !busy) { leave() }
        Main(if (m?.optBoolean("busy") == true) w("Checking") else w("ChainMoveGo"), enabled = m?.optBoolean("ready") == true, busy = busy || m?.optBoolean("busy") == true) { host.act("MoveChain", "chain" to ui.arg, face = NET) { got -> if (got.optBoolean("ok")) { leave(); host.readNet() } } }
    }) {
        ErrBox(ui.troubles[NET])
        KvRow(w("ChainMoveNow"), m?.text("from") ?: w("SetNone"), stack = false)
        KvRow(w("ChainMoveTo"), m?.text("to").orEmpty(), stack = false)
        m?.takeIf { it.has("carry") }?.let { KvRow(w("ChainMoveFirst"), Words.fill("U3EntriesCount", "${it.optInt("carry")}")) }
        m?.text("why")?.let { Bann(it, icon = Sym.warning) }
    }
}
