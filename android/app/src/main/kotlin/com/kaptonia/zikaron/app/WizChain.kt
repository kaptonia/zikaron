package com.kaptonia.zikaron.app

import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import org.json.JSONArray

private const val CHAIN = 1
private const val FROM = 2
private const val NODES = 3
private const val INDEXES = 5
private const val CONTRACTS = 6

fun Chain.begin() {
    if (cells.isEmpty()) cells = uniffi.zikaron_mobile.chainBlank()
    missing = false
    asked = false
}

private fun Chain.type(host: Host, at: Int, typed: String) {
    cells = uniffi.zikaron_mobile.chainTyped(cells, at.toULong(), typed)
    host.ui.troubles.remove(WIZ)
    asked = false
}

@Composable
fun CustomChain(host: Host) {
    val ui = host.ui
    val x = ui.wiz.chain
    val own = ui.snap("wizard")?.obj("own")
    val busy = ui.flying("chaincheck") || ui.busy(WIZ)
    val fixed = x.kind != "own"
    val cell = { i: Int -> x.cells.getOrElse(i) { "" } }
    val blank = { i: Int -> if (x.missing && cell(i).isBlank()) " " else null }
    val presets = uniffi.zikaron_mobile.chainPresets()
    Seg(presets.map { it.name to it.name } + ("own" to w("WizFillIn")), x.kind, enabled = !busy) { k ->
        x.kind = k
        x.missing = false
        x.asked = false
        x.cells = presets.firstOrNull { it.name == k }?.cells ?: uniffi.zikaron_mobile.chainBlank()
        ui.troubles.remove(WIZ)
        host.look()
    }
    if (!busy) ErrBox(ui.troubles[WIZ])
    val judged = own?.arr("judged")?.objects().orEmpty()
    val labels = own?.arr("labels")?.texts().orEmpty()
    FormCol(20) {
        Field(w("ReadNetName"), cell(0), { x.type(host, 0, it) }, enabled = !busy && !fixed)
        Field(w("BasisChain"), cell(CHAIN), { x.type(host, CHAIN, it) }, enabled = !busy && !fixed, digits = true, err = blank(CHAIN))
        Field(w("BasisFrom"), cell(FROM), { x.type(host, FROM, it) }, enabled = !busy && !fixed, digits = true, err = blank(FROM))
        Field(w("NetRpcTitle"), cell(NODES), { x.type(host, NODES, it) }, enabled = !busy, rows = if (fixed) 3 else 2, err = blank(NODES), help = w("OnePerLine"))
        Field(optional(w("NetLogIndexTitle")), cell(INDEXES), { x.type(host, INDEXES, it) }, enabled = !busy)
        for (k in 0 until 3) {
            val at = CONTRACTS + k
            val why = judged.getOrNull(k)?.takeIf { !busy && !it.optBoolean("ok") }?.optString("why")
            Field(labels.getOrElse(k) { "" }, cell(at), { x.type(host, at, it) }, enabled = !busy && !fixed, mono = true, err = why ?: blank(at), tail = {
                when {
                    busy -> Spin(20)
                    judged.getOrNull(k)?.optBoolean("ok") == true -> Icon(Sym.check, contentDescription = null, tint = MaterialTheme.colorScheme.onSurfaceVariant)
                    !fixed -> IconButton(onClick = { host.activity?.pasted()?.let { x.type(host, at, it) } }) { Icon(Sym.contentPaste, contentDescription = w("MenuPaste"), tint = MaterialTheme.colorScheme.onSurfaceVariant) }
                }
            })
        }
    }
}

@Composable
fun CustomFoot(host: Host, prev: @Composable () -> Unit, verb: String = "ChooseChain", next: () -> Unit) {
    val ui = host.ui
    val x = ui.wiz.chain
    val busy = ui.flying("chaincheck") || ui.busy(WIZ)
    val holes = listOf(CHAIN, FROM, NODES, CONTRACTS, CONTRACTS + 1, CONTRACTS + 2).any { x.cells.getOrElse(it) { "" }.isBlank() }
    FootBar {
        prev()
        Main(if (busy) w("ChainTesting") else w("WizardNext"), enabled = !(ui.troubles.peek(WIZ) != null && x.asked) && !(x.missing && holes), busy = busy) {
            if (holes) {
                x.missing = true
                return@Main
            }
            x.missing = false
            x.asked = true
            val c = x.cells
            host.act(
                verb, "name" to c[0], "chain" to c[CHAIN], "fromBlock" to c[FROM], "nodes" to c[NODES], "rest" to "", "logIndexes" to c[INDEXES],
                "indexCleared" to (ui.snap("wizard")?.obj("own")?.optBoolean("cleared") == true), "registry" to c[CONTRACTS], "revocations" to c[CONTRACTS + 1], "book" to c[CONTRACTS + 2], face = WIZ,
            ) { got -> if (got.optBoolean("ok")) next() }
        }
    }
}

fun cellsJson(x: Chain): JSONArray = JSONArray(x.cells)

fun Host.addChain(id: String = "", registry: String = "", from: String = "") {
    val x = ui.wiz.chain
    x.clear()
    x.begin()
    if (id.isNotEmpty()) x.cells = x.cells.toMutableList().also {
        it[CHAIN] = id
        it[FROM] = from
        it[CONTRACTS] = registry
    }
    ui.troubles.remove(WIZ)
    go(Place("netadd"))
}
