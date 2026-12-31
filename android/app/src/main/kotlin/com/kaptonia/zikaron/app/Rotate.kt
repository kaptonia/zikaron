package com.kaptonia.zikaron.app

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import org.json.JSONObject

const val ROT = "rot"

fun Host.rotatePage() {
    ui.own.way = "same-words"
    ui.own.source = "words"
    ui.own.given = ""
    ui.own.vetted = ""
    ui.own.to = ""
    ui.troubles.remove(ROT)
    go(Place("rotate"))
}

fun Host.rot(step: String, vararg cells: Pair<String, Any?>, done: (JSONObject) -> Unit = {}) = act("Rotate", "step" to step, *cells, face = ROT) { got -> done(got) }

private class Stop(val title: String, val say: String = "", val key: String? = null, val busy: Boolean = false, val icon: androidx.compose.ui.graphics.vector.ImageVector = Sym.info, val go: () -> Unit = {})

private fun stopOf(host: Host, r: JSONObject): Stop? {
    val ui = host.ui
    val stage = r.optString("stage")
    val seat = r.text("setUp")
    return when {
        seat == "create" -> Stop(r.optString("noLedger"), icon = Sym2.book)
        seat == "fetch" -> Stop(w("FetchLedgerTitle"), key = w("DoFetchLedger"), icon = Sym2.syncProblem) { host.go(Place("restore")) }
        stage == "owed" -> {
            val can = ui.shell?.obj("sendNow")?.optString("kind") == "can"
            Stop(w("RotOwedTitle"), w("RotOwedLede"), if (can) w("U3SendAll") else w("LampSubmitted"), busy = !can, icon = Sym.schedule) { host.sendAll() }
        }
        stage == "behind" -> Stop(bare(w("RotAuditTitle")), key = if (ui.flying("audit")) w("Checking") else w("TaskAudit"), busy = ui.flying("audit"), icon = Sym2.book) { host.act("Audit", face = ROT) }
        stage == "bookless" -> Stop(w("RotBooklessTitle"), key = w("GoNet"), icon = Sym.cloudOff) { host.go(Place("net")) }
        stage == "unseated" -> Stop(bare(w("FaultWhatRotateUnseated")), key = w("GoIdentity"), icon = Sym2.badge) { host.go(Place("identity")) }
        stage == "unentered" -> Stop(bare(w("FaultWhatRotateUnentered")), key = w("GoIdentity"), icon = Sym2.book) { ui.face.tab = "2"; host.go(Place("identity")) }
        stage == "takenUp" -> Stop(w("PsTakenUp"), w("RotTakenSay"), icon = Sym.error)
        else -> null
    }
}

private fun LazyListScope.picking(host: Host, act: MainActivity, r: JSONObject) = item {
    val ui = host.ui
    val o = ui.own
    val words = r.optBoolean("words")
    val half = r.optBoolean("half")
    val given = !words || o.way == "given"
    val busy = ui.busy(ROT)
    val no = r.obj("newWords")
    if (half) {
        KvRow(w("RotConfirmHow"), w("RotModeLocal"))
        KvRow(w("RotSource"), w("RotSourceNew"))
        r.text("wordsNote")?.let { Bann(it) }
        return@item
    }
    if (words) {
        Rad(w("RotModeLocal"), !given, enabled = !busy) { o.way = "same-words"; host.look() }
        Rad(w("RotModeGiven"), given, enabled = !busy) { o.way = "given"; host.look() }
    } else KvRow(w("RotConfirmHow"), w("RotModeGiven"))
    if (given) {
        FormCol { Field(w("RotNewKey"), o.given, { o.given = packed(it); ui.troubles.remove(ROT) }, enabled = !busy, rows = 2, mono = o.given.isNotEmpty(), err = r.text("vetFailed")?.takeIf { ui.troubles[ROT] != null }, tail = { AddressTail(host, o.given, "address", { v -> o.given = v; ui.troubles.remove(ROT) }) }) }
    } else {
        Sh(w("RotSource"))
        Seg(listOf("same-words" to w("RotSourceSame"), "new-words" to w("RotSourceNew")), if (o.way == "new-words") "new-words" else "same-words", enabled = !busy) { o.way = it; host.look() }
        if (o.way == "new-words" && no?.optBoolean("may") == false) Bann(no.optString("next"), no.optString("why"), bad = true)
    }
}

private fun LazyListScope.walking(host: Host, r: JSONObject) = item {
    val ui = host.ui
    val o = ui.own
    r.text("wordsNote")?.let { Bann(it); Gap(8) }
    val failed = ui.troubles.peek(ROT) != null
    Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp)) {
        Steps(r.arr("steps").objects().map { x ->
            val lamp = x.obj("lamp")
            val now = x.optBoolean("now")
            val run = lamp?.optBoolean("busy") == true || (now && (r.optBoolean("busy") || ui.busy(ROT)))
            val said = (listOf(x.optString("said")) + x.arr("says").objects().map { y -> listOf(y.optString("title"), y.optString("said")).filter { it.isNotEmpty() }.joinToString(" · ") }).filter { it.isNotEmpty() }.joinToString("\n")
            StepRow(x.optString("title"), if (lamp?.optString("tone") == "ok") "done" else if (now && failed) "bad" else if (now && run) "now" else if (lamp?.optString("tone") == "bad") "bad" else if (now) "at" else "todo", said)
        })
    }
    r.obj("short")?.let { s ->
        Bann(s.text("said").orEmpty(), s.optString("title"), bad = true, key = if (s.has("to")) w("IdDoCopy") else null) { host.copy(s.optString("to")) }
        Gap(8)
    }
    r.text("unread")?.let { Bann(it, icon = Sym.cloudOff); Gap(8) }
    if (r.optString("stage") == "sweep" && r.has("handed")) FormCol { Field(w("RotSweepTo"), o.to.ifEmpty { r.text("sweepTo").orEmpty() }, { o.to = packed(it); ui.troubles.remove(ROT) }, enabled = !ui.busy(ROT), rows = 2, mono = true, tail = { AddressTail(host, o.to, "address", { v -> o.to = v }) }) }
    if (r.has("newKey") || r.has("oldKey")) FoldRow(w("SetEvidence")) {
        r.text("oldKey")?.let { Long(w("PsOffice"), it) }
        r.text("newKey")?.let { Long(w("RotNewKey"), it) }
    }
}

private fun chainRows(r: JSONObject): List<Pair<String, String>> = r.arr("lacks").objects().map { it.optString("name") to it.optString("said") }

@Composable
fun RotatePage(host: Host, act: MainActivity) {
    val ui = host.ui
    val o = ui.own
    val s = ui.snap("send")
    val r = s?.obj("rotation")
    val busy = ui.busy(ROT) || r?.optBoolean("busy") == true
    val face = ui.fresh
    if (face.page > 0) return FreshWordsPage(host, w("RotTitle"), ROT, note = r?.obj("newWords")?.text("unhomed").orEmpty(), go = w("IdDoConfirm"), busy = ui.busy(ROT), leave = { host.look() }) { answers ->
        host.rot("begin", "source" to "new-words", "answers" to answers) { got -> if (got.optBoolean("ok")) { face.clear(); host.look() } }
    }
    LaunchedEffect(Unit) { host.rot("look") }
    val stage = r?.optString("stage").orEmpty()
    val stop = r?.let { stopOf(host, it) }
    val chain = r?.optLong("chainId") ?: 0
    val vetted = r?.text("vetted")?.takeIf { it.equals(o.given.trim(), ignoreCase = true) && stage == "ready" }
    val later = @Composable { Leave(w("WizLater")) { host.back() } }
    fun hand(to: String) = host.rot("hand", "to" to to) { got -> if (got.optBoolean("ok")) host.after { ui.snap("send")?.obj("rotation")?.takeIf { it.optString("stage") == "declare" }?.let { x -> host.rot("declare", "chain" to x.optLong("chainId")) } } }
    Shell(
        w("RotTitle"), refresh = { host.rot("look") },
        actions = { if (r?.optBoolean("mayCancel") == true && !busy) MenuBox(listOf(Pick(w("RotCancel"), Sym.undo) { host.rot("cancel") })) { open -> androidx.compose.material3.IconButton(onClick = open) { androidx.compose.material3.Icon(Sym.moreVert, contentDescription = w("NavMore")) } } },
        foot = if (r == null) null else ({
            FootBar(when {
                stop != null || stage == "declared" -> ""
                vetted != null -> w("RotConfirmWarn")
                stage == "ready" && o.way != "given" && r.optBoolean("words") && r.obj("newWords")?.optBoolean("may") != false -> w("RotBooksLater")
                else -> ""
            }) {
                val waits = w("UpWaiting")
                when {
                    stop != null -> if (stop.key == null) Main(w("ToastClose")) { host.back() } else { later(); Main(stop.key, busy = stop.busy || ui.busy(ROT)) { stop.go() } }
                    r.optBoolean("undoing") -> { later(); Main(w("RotUndoing"), busy = true) {} }
                    stage == "declared" -> {
                        Second(w("RotWithdraw"), enabled = !busy) { host.rot("withdraw", "chain" to chain) }
                        Main(w("RotGoOn"), busy = busy) { r.text("to")?.let { to -> host.rot("vet", "to" to to) { got -> if (got.optBoolean("ok")) hand(to) } } }
                    }
                    vetted != null -> {
                        Leave(w("WizPrev"), enabled = !busy) { o.given = "" }
                        Main(w("RotConfirmTitle"), busy = busy, red = true) { hand(vetted) }
                    }
                    stage == "ready" -> {
                        val given = !r.optBoolean("words") || o.way == "given"
                        val half = r.optBoolean("half")
                        val fresh = o.way == "new-words" && !half
                        val may = r.obj("newWords")?.optBoolean("may") != false
                        Main(if (given && busy) w("RotVetting") else if ((given && !half) || fresh) w("WizardNext") else w("RotStart"), enabled = half || (given && Regex("0x[0-9a-fA-F]{40}").matches(o.given.trim())) || (!given && (!fresh || may)), busy = busy) {
                            when {
                                half -> host.rot("begin", "source" to "new-words")
                                given -> host.rot("vet", "to" to o.given.trim().lowercase())
                                fresh -> host.freshWords(ROT)
                                else -> host.rot("begin", "source" to "same-words")
                            }
                        }
                    }
                    stage == "done" -> Main(w("WizFinish")) { host.back() }
                    r.has("unread") || stage == "unread" -> { later(); Main(w("RotReread"), busy = busy) { host.rot("look") } }
                    stage == "sweep" -> {
                        val x = r.obj("sweep")
                        val out = r.has("handed")
                        val to = o.to.ifEmpty { r.text("sweepTo").orEmpty() }
                        Second(w("RotLeave"), enabled = !busy) { host.rot("leave", "chain" to x!!.optLong("chain")) }
                        Main(if (busy) waits else if (out) w("RotSweepOutGo") else w("RotFund"), enabled = x?.has("value") == true && (!out || to.isNotEmpty()), busy = busy) {
                            fun send() = host.rot("sweep", "chain" to x!!.optLong("chain"), "value" to x.optString("value"))
                            if (out && !to.equals(r.text("sweepTo"), ignoreCase = true)) host.rot("sweepTo", "to" to to) { got -> if (got.optBoolean("ok")) send() } else send()
                        }
                    }
                    stage == "declare" -> { later(); Main(if (busy) waits else w("Continue"), busy = busy) { host.rot("declare", "chain" to chain) } }
                    stage == "write" -> { later(); Main(w("Continue"), busy = busy) { host.rot("write") } }
                    stage == "accede" -> { later(); Main(if (busy) waits else w("RotAccede"), busy = busy) { host.rot("accede", "chain" to chain) } }
                    stage == "anchoring" -> {
                        val can = ui.shell?.obj("sendNow")?.optString("kind") == "can"
                        later()
                        Main(if (can) w("Continue") else w("LampSubmitted"), busy = !can) { host.openSend() }
                    }
                    else -> Main(w("ToastClose")) { host.back() }
                }
            }
        }),
    ) {
        if (r == null) return@Shell item { LoadingBox() }
        item { Banner(host) }
        if (stop != null) return@Shell item {
            ResHead(stop.icon, stop.title, stop.say, bad = stage == "takenUp")
            Broken(host, ui.troubles[ROT])
            if (stage == "takenUp") {
                KvRow(w("NetGroup"), r.optString("chain"))
                r.text("to")?.let { Long(w("RotTakenBy"), it) }
            }
            for ((name, said) in chainRows(r)) KvRow(name, said, stack = false)
        }
        if (stage == "declared") return@Shell item {
            ResHead(Sym.warning, w("RotDeclaredTitle"), w("RotDeclaredSay"))
            KvRow(w("NetGroup"), r.optString("chain"))
            r.text("to")?.let { Long(w("RotDeclaredTo"), it) }
            Broken(host, ui.troubles[ROT])
        }
        if (vetted != null) return@Shell item {
            KvRow(w("RotConfirmHow"), w("RotConfirmGiven"))
            Long(w("RotNewKey"), vetted)
            Broken(host, ui.troubles[ROT])
        }
        if (stage == "ready") picking(host, act, r) else walking(host, r)
        item { Gap(8); if (stage != "ready" || ui.troubles[ROT] != null) Broken(host, ui.troubles[ROT]?.takeIf { stage != "ready" || r.text("vetFailed") == null }) }
    }
}
