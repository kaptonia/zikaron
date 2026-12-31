package com.kaptonia.zikaron.app

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.json.JSONObject

@Composable
fun rowLead(more: JSONObject?) {
    val o = more?.obj("original")
    val content = o?.text("content")
    val type = more?.optString("type").orEmpty()
    if (type == "history" && content != null && o.optBoolean("here") && o.optBoolean("photo")) Thumb(content, Modifier.size(56.dp).clip(RoundedCornerShape(8.dp)))
    else Tile(kindIcon(type, o))
}

private fun sizeOf(more: JSONObject?): String {
    val o = more?.obj("original") ?: return ""
    return if (o.optBoolean("dir")) w("Folder") else o.text("size").orEmpty()
}

@Composable
private fun WorkRow(host: Host, id: String, face: RowFace, more: JSONObject?, gone: Boolean) {
    val st = more?.obj("state")
    Li(face.title, face.sub, tall = true, struck = gone, mid = true, lead = { rowLead(more) }, onClick = { openEntry(host, id, more) }, tr = if (st == null || st.optBoolean("quiet")) null else ({ StateWord(st) }))
}

@Composable
fun NoRow() = EmptyBox(w("SearchNone"), Sym.search)

fun LazyListScope.reading(host: Host, s: JSONObject?, bad: JSONObject?): Boolean {
    if (bad != null) {
        item { EmptyBox(w("WbNotRead"), Sym2.syncProblem, bad.optString("human"), key = w("U3Retry"), tonal = true) { host.act("ReadLedger") } }
        return true
    }
    if (s == null || !s.optBoolean("read")) {
        item { LoadingBox(w("LedgerReading")) }
        return true
    }
    return false
}

@Composable
fun WorksPage(host: Host, act: MainActivity) {
    val ui = host.ui
    val l = ui.lists
    val s = ui.snap("works")
    val shown = s?.obj("shown")
    val more = s?.obj("more")
    val queue = l.tab == "queue"
    val seat = ui.shell?.obj("seat")
    val book = seat?.optBoolean("book") == true
    val write = ui.shell?.has("mayWrite") != true
    Shell(
        w("NavWorksView"), root = true,
        actions = { if (write) IconButton(onClick = { ui.lift("newfrom") }) { Icon(Sym.add, contentDescription = w("V2NewAnchor")) } },
        under = {
            val n = shown?.optInt("queued") ?: 0
            TabsRow(listOf("all" to w("U3FilterAll"), "queue" to if (n > 0) w("ItemUnanchored") + " $n" else w("ItemUnanchored")), l.tab) { l.tab = it; host.look() }
        },
        fab = if (!queue && book) Fab(Sym2.photoCamera, w("PhotoRecord")) { host.openCamera() } else null,
        refresh = { host.refreshAll() },
    ) {
        item {
            if (queue) SearchBar(l.pending, w("SearchQueue"), { l.pending = it; host.look() })
            else {
                SearchBar(l.q, w("SearchWorks"), { l.q = it; host.look() }, tail = { RangeKey(l.from, l.to) { a, b -> l.from = a; l.to = b; host.look() } })
                DateChip(l.from, l.to) { l.from = ""; l.to = ""; host.look() }
            }
            Banner(host)
        }
        if (seat?.optBoolean("key") != true && s != null) return@Shell item { EmptyBox(bare(w("U4NeedKeyWhat")), Sym.key, key = w("U4GoKeys")) { host.wizardAt(2) } }
        if (reading(host, shown, s?.obj("readBad"))) return@Shell
        if (queue) pending(host, s!!, shown!!, more) else {
            val rows = shown!!.arr("rows").objects()
            when {
                shown.optBoolean("none") -> item { EmptyBox(w("WorksNone"), Sym2.libraryBooks, w("WorksNoneSay")) }
                rows.isEmpty() -> item { NoRow() }
                else -> items(rows, key = { it.optString("id") }) { r ->
                    val id = r.optString("id")
                    val m = more?.obj(id)
                    WorkRow(host, id, rowFace(r.optString("name"), "", "", sizeOf(m), m?.text("when")), m, r.optBoolean("gone"))
                }
            }
        }
    }
}

private fun LazyListScope.pending(host: Host, s: JSONObject, shown: JSONObject, more: JSONObject?) {
    val ui = host.ui
    s.obj("queueBad")?.let { f -> return item { Gap(8); ErrBox(troubleOf(f)) } }
    val may = ui.shell?.obj("maySend")?.optBoolean("ok") == true
    val can = s.obj("sendNow")?.takeIf { it.optString("kind") == "can" }?.optInt("n") ?: 0
    val last = s.obj("last")
    if (can > 0) item {
        Row(Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, top = 12.dp, bottom = 16.dp), verticalAlignment = Alignment.CenterVertically) {
            Column(Modifier.weight(1f)) {
                Text(w("U3BatchLabel"), fontSize = 14.sp, lineHeight = 20.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                FigureText("$can", w("UnitEntries"))
                val gas = shown.optString("batch").substringAfter(" · ", "")
                if (gas.isNotEmpty()) Text(gas, fontSize = 14.sp, lineHeight = 20.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
            if (may) FilledTonalButton(onClick = { host.sendAll() }) { Text(w("U3SendAll")) }
        }
    }
    if (last != null) item {
        val offer = last.optString("offer")
        val bump = may && (offer == "resend" || offer == "unheld")
        Li(w("U3LastSend"), if (offer == "unheld") w("BatchNotOnChain") else last.text("why") ?: last.optString("said"), swrap = true, chev = !bump, onClick = if (bump) null else ({ ui.lift("last") }), tr = if (!bump) null else ({
            SmallKey(if (offer == "unheld") w("U3ResendKey") else w("U3BumpKey")) { ui.troubles.remove(SEND); ui.lift("bump"); host.look() }
        }))
        if (last.optBoolean("run") && ui.shell?.optBoolean("noNodes") == true) {
            Gap(8)
            Bann(w("QueueNoNodes"), icon = Sym.error)
        }
    }
    val rows = shown.arr("queue").objects()
    when {
        shown.optInt("queued") == 0 -> item { EmptyBox(w("U3QueueEmpty"), Sym.checkCircle) }
        rows.isEmpty() -> item { NoRow() }
        else -> items(rows, key = { "q" + it.optString("id") }) { r ->
            val id = r.optString("id")
            val m = more?.obj(id)
            WorkRow(host, id, rowFace(r.optString("summary"), r.optString("tag"), "", r.optString("at").take(16)), m, false)
        }
    }
}

@Composable
private fun TxRows(txs: List<JSONObject>) {
    txs.forEachIndexed { i, t -> KvRow(if (txs.size > 1) Words.fill("TxNumber", "${i + 1}") else w("SendTx"), t.optString("tx"), copy = t.optString("tx"), stack = true, mono = true) }
}

@Composable
fun LastSheet(host: Host) {
    val ui = host.ui
    val l = ui.snap("works")?.obj("last")
    Sheet({ ui.drop() }, w("U3LastSend")) {
        if (l == null) return@Sheet
        KvRow(w("NavAnchoring"), if (l.optString("offer") == "unheld") w("NotOnChain") else l.optString("said"))
        l.text("why")?.let { KvRow(if (l.optString("offer") == "unheld") w("U3NoEstimateWhy") else w("Resend"), it, stack = true) }
        TxRows(l.arr("txs").objects())
    }
}

@Composable
fun BumpSheet(host: Host) {
    val ui = host.ui
    val s = ui.snap("send")
    val b = s?.obj("shown")?.obj("bump")
    val out = b?.optBoolean("unheld") == true
    val busy = ui.busy(SEND)
    val f = ui.troubles[SEND]
    val key = if (out) w("U3ResendKey") else w("U3BumpKey")
    fun leave() {
        ui.troubles.remove(SEND)
        ui.drop()
    }
    Sheet({ leave() }, if (out) w("U3ResendKey") else w("U3BumpTitle"), lock = busy, keys = {
        Leave(w("CfBack"), enabled = !busy) { leave() }
        Main(if (!busy) key else if (ui.resending) w("BumpNextRound") else w("U3Sending"), enabled = b != null, busy = busy) {
            ui.resending = s?.obj("shown")?.optBoolean("sending") == true
            host.act("BumpFee", "tx" to b?.optString("tx"), "cap" to b?.optString("cap"), face = SEND) { got ->
                if (got.optBoolean("ok")) {
                    ui.drop()
                    ui.say(Words.fill("SaidSubmitted", "${b?.optInt("entries")}"))
                }
            }
        }
    }) {
        ErrBox(f)
        if (f != null) Gap(8)
        if (b == null) {
            KvRow(w("Resend"), ui.snap("works")?.obj("last")?.text("why") ?: w("FaultNextPriceNotAbove"), stack = true)
            return@Sheet
        }
        KvRow(w("LedgerEntries"), Words.fill("U3EntriesCount", "${b.optInt("entries")}"))
        b.text("old")?.let { KvRow(w("U3BumpOldCap"), it) }
        KvRow(w("U3BumpPriceNow"), b.optString("price"))
        KvRow(w("U3BumpNewCap"), b.optString("new"))
        b.text("left")?.let { KvRow(w("SetNodes"), it, stack = true) }
        FoldRow(w("SetEvidence")) {
            if (s.has("gasLimit")) KvRow(w("U3GasUsed"), "${s.optLong("gasLimit")}")
            val txs = s.arr("stuckTxs").texts()
            txs.forEachIndexed { i, t -> KvRow(if (txs.size > 1) Words.fill("TxNumber", "${i + 1}") else w("SendTx"), t, copy = t, stack = true, mono = true) }
        }
    }
}
