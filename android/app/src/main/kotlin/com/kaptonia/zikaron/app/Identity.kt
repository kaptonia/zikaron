package com.kaptonia.zikaron.app

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import org.json.JSONObject

const val FACES = "faces"

fun Host.reread() {
    act("FaceReread")
    act("FaceBooks")
}

fun Host.afterFace(got: JSONObject) {
    if (!got.optBoolean("ok")) return
    sendOnce()
}

fun Host.pressed(k: JSONObject) {
    val does = k.optString("does")
    val x = k.obj("sheet")
    val f = ui.face
    when {
        does == "reread" -> reread()
        does == "copy" -> k.text("copy")?.let(::copy)
        does == "send" -> openSend()
        does == "reroot" -> go(Place("reroot"))
        does.startsWith("released:") -> act("SetShowReleased", "on" to does.endsWith("true"))
        does.startsWith("act:") -> ui.snap("persona")?.arr("carries")?.objects()?.firstOrNull { it.optString("name") == k.optString("name") }?.obj("act")?.let { a ->
            val cells = a.keys().asSequence().filter { it != "do" }.map { it to a.opt(it) }.toList().toTypedArray()
            act(a.optString("do"), *cells, face = FACES) { got -> afterFace(got) }
        }
        does.startsWith("sheet:") -> when (x?.optString("name")) {
            "name" -> {
                f.blank()
                ui.ask("facename")
            }
            "account" -> {
                f.blank()
                f.platform = x.optString("platform")
                f.handle = x.optString("handle")
                go(Place("faceaccount"))
            }
            "key" -> {
                f.blank()
                f.address = x.optString("address")
                f.role = x.optString("role")
                f.again = f.address.isNotEmpty()
                go(Place("facekey"))
                if (f.again) cell(f.address)
            }
            "release" -> ui.ask("facerelease", listOf(x.optString("subject"), x.optString("what")).joinToString("\n"))
            "reseat" -> ui.ask("facereseat", listOf(x.optString("entry"), x.optString("what")).joinToString("\n"))
            "home" -> {
                val books = ui.snap("persona")?.obj("more")?.arr("books")?.objects().orEmpty().filter { it.optBoolean("ok") }
                val home = ui.snap("persona")?.obj("more")?.optLong("home") ?: 0
                f.chain = books.filter { it.optLong("chain") != home }.singleOrNull()?.optString("chain").orEmpty()
                ui.troubles.remove(FACES)
                ui.lift("facehome")
            }
            "enter" -> {
                ui.troubles.remove(FACES)
                ui.ask("faceenter", x.optString("chain"))
            }
        }
    }
}

private val FACE_ICONS = mapOf("name" to Sym2.badge, "account" to Sym2.link, "key" to Sym.accountBalanceWallet, "pending" to Sym.schedule, "unseated" to Sym.error, "opening" to Sym2.history, "book" to Sym2.menuBook)

@Composable
private fun Row1(host: Host, l: JSONObject, open: (() -> Unit)?) {
    val pills = l.arr("pills").objects()
    val key = l.obj("key")
    val kind = l.optString("name").substringBefore(':')
    val word = pills.joinToString(" · ") { it.optString("word") }
    val bad = pills.any { it.optString("shade") == "bad" }
    val run = pills.any { it.optString("shade") == "blue" }
    val row = kind in listOf("name", "account", "key")
    val sub = listOf(l.optString("sub"), if (row && kind != "name" && !bad && !run && word == w("BadgeLive")) "" else if (kind == "name" && !bad && !run) "" else if (key != null || kind == "book") word else "").filter { it.isNotEmpty() }.joinToString(" · ")
    val quiet = row && !bad && !run
    Li(l.optString("title"), sub, icon = if (run) null else FACE_ICONS[kind], lead = if (run) ({ Spin(24) }) else null, red = bad, subRed = bad && (key != null || kind == "book"), swrap = true, onClick = open ?: key?.let { k -> { host.pressed(k) } }, tr = when {
        kind == "name" && quiet && word.isNotEmpty() -> ({ TailText(word) })
        key != null && !quiet -> ({ SmallKey(key.optString("word"), enabled = key.optBoolean("on")) { host.pressed(key) } })
        word.isNotEmpty() && kind != "book" && !quiet -> ({ StateWord(json("word" to word, "bad" to bad)) })
        else -> null
    })
}

private fun gate(host: Host, blocks: List<JSONObject>): String = host.ui.shell?.obj("mayWrite")?.text("why") ?: blocks.flatMap { b -> listOfNotNull(b.obj("head")) + b.arr("lines").objects().mapNotNull { it.obj("key") } }.firstOrNull { !it.optBoolean("on") && it.optString("why").isNotEmpty() }?.optString("why").orEmpty()

private fun LazyListScope.overview(host: Host, blocks: List<JSONObject>, more: JSONObject?) {
    val lines = blocks.first { it.optString("name") == "overview" }.arr("lines").objects()
    fun line(name: String) = lines.firstOrNull { it.optString("name") == name }
    val counts = more?.obj("counts")
    val home = more?.has("home") == true
    item {
        line("unprovenHint")?.let {
            Bann(it.optString("title"), icon = Sym.warning, key = w("PsReread")) { host.reread() }
            Gap(8)
        }
        line("persona")?.let { KvRow(it.optString("title"), it.optString("said"), copy = it.text("copy"), stack = false) }
        line("label")?.let { KvRow(it.optString("title"), it.optString("said"), stack = false) }
        line("home")?.let { KvRow(it.optString("title"), it.optString("said"), sub = it.arr("pills").objects().joinToString(" · ") { p -> p.optString("word") }, stack = false, icon = Sym.chevronRight, onClick = { host.ui.face.tab = "2"; host.look() }) }
        if (home && counts != null) KvRow(w("PsTabNames"), Words.fill("FacesCounts", "${counts.optInt("accounts")}", "${counts.optInt("keys")}"), icon = Sym.chevronRight, onClick = { host.ui.face.tab = "1"; host.look() }, stack = false)
        val un = (counts?.optInt("pending") ?: 0) + (counts?.optInt("unseated") ?: 0)
        if (un > 0) KvRow(w("PsUnseated"), Words.fill("U3EntriesCount", "$un"), icon = Sym.chevronRight, onClick = { host.ui.face.tab = if (home) "1" else "2"; host.look() })
        line("root")?.let { Long(it.optString("title"), it.optString("copy")) }
        line("marker")?.let { Long(it.optString("title"), it.optString("copy")) }
    }
    for (b in blocks) if (b.optString("name") != "overview") section(host, b, more)
    item {
        Gap(16)
        FoldRow(w("SetEvidence")) {
            line("office")?.let { Long(it.optString("title"), more?.text("office") ?: it.optString("said"), sub = it.arr("pills").objects().joinToString(" · ") { p -> p.optString("word") }) }
            line("readTo")?.let { l ->
                KvRow(l.optString("title"), l.optString("said"), stack = false)
                for (p in l.arr("pills").objects()) KvRow(p.optString("word"), "")
            }
            for (l in lines) if (l.optString("name").startsWith("left:")) KvRow(l.optString("title"), w("PsLeftPill"), sub = l.optString("sub"), stack = true)
        }
    }
}

private fun LazyListScope.section(host: Host, b: JSONObject, more: JSONObject?) = item(key = b.optString("name")) {
    val name = b.optString("name")
    val lines = b.arr("lines").objects()
    val head = b.obj("head")
    when (name) {
        "rotating" -> Bann(w("PsWhyRotating"), icon = Sym.warning)
        "homeFirst" -> lines.firstOrNull()?.let { l ->
            val k = l.obj("key")
            EmptyBox(l.optString("title"), Sym2.moveUp, l.arr("pills").objects().firstOrNull()?.optString("word").orEmpty(), key = k?.takeIf { it.optBoolean("on") }?.optString("word"), tonal = true) { k?.let { host.pressed(it) } }
        }
        "released" -> lines.firstOrNull()?.let { l -> Gap(16); Tog(l.optString("title"), l.optBoolean("on"), enabled = l.obj("key")?.optBoolean("on") == true) { l.obj("key")?.let { host.pressed(it) } } }
        "reroot" -> {
            Sh(b.optString("title"))
            for (l in lines) {
                val k = l.obj("key")
                val on = k?.optBoolean("on") == true
                val word = l.arr("pills").objects().joinToString(" · ") { it.optString("word") }
                val said = listOf(l.optString("said"), word).filter { it.isNotEmpty() }.joinToString(" · ")
                Li(l.optString("title"), if (on) said else k?.optString("why").orEmpty().ifEmpty { said }, icon = Sym2.moveUp, enabled = on, onClick = k?.let { { host.pressed(it) } }, tr = if (on) ({ SmallKey(k.optString("word")) { host.pressed(k) } }) else null)
            }
        }
        "cameFrom", "moved" -> {
            if (b.optString("title").isNotEmpty()) Sh(b.optString("title"))
            for (l in lines) {
                Long(l.optString("title"), l.text("copy") ?: l.optString("said"))
                l.arr("pills").objects().joinToString(" · ") { it.optString("word") }.takeIf { it.isNotEmpty() }?.let { KvRow(w("U3State"), it, stack = false) }
                val when2 = l.optString("sub").split(" · ")
                if (when2.size == 2) {
                    KvRow(w("FaceWhen"), when2[0], stack = false)
                    KvRow(w("PsTabHome"), when2[1], stack = false)
                }
            }
        }
        "carry" -> {
            Sh(b.optString("title"))
            for (l in lines) {
                val k = l.obj("key")
                val word = l.arr("pills").objects().joinToString(" · ") { it.optString("word") }
                Li(l.optString("said"), l.optString("title"), icon = if (l.optString("name").startsWith("key")) Sym.accountBalanceWallet else Sym2.public, tr = { if (k != null) SmallKey(k.optString("word"), enabled = k.optBoolean("on")) { host.pressed(k) } else TailText(word) })
            }
            lines.firstNotNullOfOrNull { it.obj("key2") }?.let { k -> Li(k.optString("word"), icon = Sym.contentCopy, onClick = { host.pressed(k) }) }
        }
        else -> {
            if (b.optString("title").isNotEmpty()) Sh(b.optString("title"))
            for (l in lines) {
                val n = l.optString("name")
                val open: (() -> Unit)? = when (n.substringBefore(':')) {
                    "name", "account", "key" -> ({ host.ui.lift("faceone", n); host.look() })
                    "pending" -> l.obj("key")?.let { k -> { host.pressed(k) } } ?: { host.go(Place("entry", n.substringAfter(':'))) }
                    "book" -> if (l.obj("key")?.optString("name")?.startsWith("enter") == true) null else ({ host.ui.lift("facebook", n.substringAfter(':')) })
                    "opening" -> ({ host.ui.lift("facehist", n.substringAfter(':')) })
                    else -> null
                }
                if (n == "anchorChain") KvRow(l.optString("title"), l.optString("said"), sub = l.arr("pills").objects().joinToString(" · ") { it.optString("word") }, stack = false)
                else if (n == "home") {
                    val at = l.arr("pills").objects().joinToString(" · ") { it.optString("word") }
                    Li(l.optString("title"), at, icon = Sym2.accountTree)
                    l.obj("key")?.takeIf { more?.has("home") == true || !it.optBoolean("on") }?.let { k -> Li(k.optString("word"), k.optString("why"), icon = Sym.swapHoriz, enabled = k.optBoolean("on"), onClick = { host.pressed(k) }) }
                } else Row1(host, l, open)
            }
            if (head != null) Li(head.optString("word"), if (lines.isEmpty()) b.optString("empty") else "", icon = if (name == "names" && more?.optBoolean("named") == true) Sym.edit else Sym.add, enabled = head.optBoolean("on"), onClick = { host.pressed(head) })
        }
    }
}

@Composable
fun IdentityPage(host: Host) {
    val ui = host.ui
    val s = ui.snap("persona")
    val shown = s?.obj("shown")
    val more = s?.obj("more")
    val blocks = shown?.arr("blocks")?.objects().orEmpty()
    val read = shown?.optString("read")
    val sealed = shown?.optBoolean("sealed") == true
    val reading = more?.optBoolean("reading") == true
    LaunchedEffect(read == "unread") { if (read == "unread" && !reading) host.reread() }
    val told = blocks.firstOrNull { it.optString("name") in listOf("homeFirst", "home") }?.arr("lines")?.objects()?.firstOrNull()?.obj("key")?.takeIf { it.optString("name") == "openHome" && more?.has("home") != true && ui.face.tab != "1" }
    val none = ui.face.tab == "0" && more?.obj("counts")?.optInt("pending") == 0 && more?.has("home") != true && read != "unread" && !sealed && blocks.any { it.optString("name") == "overview" } && blocks.none { it.optString("name") in listOf("rotating", "moved") }
    val held = ui.shell?.obj("mayWrite")?.text("why")
    val turning = blocks.firstOrNull { it.optString("name") in listOf("cameFrom", "moved") }?.arr("lines")?.objects()?.firstNotNullOfOrNull { l -> listOfNotNull(l.obj("key"), l.obj("key2")).firstOrNull { it.optBoolean("on") && it.optString("does") == "reroot" } }
    val open = turning ?: told ?: if (none) json("name" to "openHome", "word" to w("PsOpen"), "on" to (held == null), "does" to "sheet:home", "sheet" to json("name" to "home")) else null
    val say = gate(host, blocks)
    Shell(
        w("PagePersona"), refresh = { host.reread() },
        under = if (sealed || blocks.isEmpty()) null else ({ TabsRow(listOf("0" to w("U3Overview"), "1" to w("PsTabNames"), "2" to w("PsTabHome")), ui.face.tab) { ui.face.tab = it; host.look() } }),
        foot = if (open == null) null else ({ FootBar(if (open.optBoolean("on")) "" else say) { Main(open.optString("word"), enabled = open.optBoolean("on")) { host.pressed(open) } } }),
    ) {
        if (shown == null || (reading && more?.has("root") != true)) return@Shell item { LoadingBox(w("ReadingFaces")) }
        item {
            Banner(host)
            Broken(host, ui.troubles[FACES])
        }
        val unread = blocks.firstOrNull { it.optString("name") == "unread" }
        if (unread != null) {
            val lines = unread.arr("lines").objects()
            val no = lines.firstOrNull { it.optString("name") == "notRead" }
            item {
                if (no == null) EmptyBox(w("WbNotRead"), Sym.refresh, key = w("U3ReadIt"), tonal = true) { host.reread() }
                else Bann(no.optString("title"), w("PsNotReadPill"), bad = true, key = w("PsReread")) { host.reread() }
                for (l in lines) if (l.optString("name").startsWith("left:")) Li(l.optString("title"), l.optString("sub"), icon = Sym.cloudOff, swrap = true, tr = { TailText(w("PsLeftPill")) })
            }
            for (b in blocks) if (b !== unread) section(host, b, more)
            return@Shell
        }
        if (blocks.any { it.optString("name") == "overview" }) overview(host, blocks, more) else for (b in blocks) section(host, b, more)
        if (held != null && open == null && !sealed) item { Column(Modifier.padding(horizontal = 12.dp, vertical = 8.dp)) { KeySay(held) } }
    }
}

private fun lineOf(ui: Ui, name: String): JSONObject? = ui.snap("persona")?.obj("shown")?.arr("blocks")?.objects()?.flatMap { it.arr("lines").objects() }?.firstOrNull { it.optString("name") == name }

@Composable
fun FaceOneSheet(host: Host) {
    val ui = host.ui
    val x = ui.snap("persona")?.obj("more")?.arr("faces")?.objects()?.firstOrNull { it.optString("name") == ui.arg }
    val l = lineOf(ui, ui.arg)
    val key = l?.obj("key")
    val title = when (ui.arg.substringBefore(':')) { "name" -> w("FaceSummaryPersona"); "account" -> w("PsAccounts"); else -> w("Address") }
    Sheet({ ui.drop() }, title, keys = if (key == null) null else ({
        Second(key.optString("word"), enabled = key.optBoolean("on")) {
            ui.drop()
            host.pressed(key)
        }
    })) {
        if (x == null) return@Sheet LoadingBox()
        when (x.optString("kind")) {
            "name" -> KvRow(w("FaceSummaryPersona"), x.optString("a"))
            "account" -> {
                KvRow(w("PsPlatform"), x.optString("a"))
                KvRow(w("PsHandle"), x.optString("b"))
            }
            else -> {
                KvRow(w("PsRole"), x.optString("b"))
                Long(w("Address"), x.optString("a"))
            }
        }
        x.text("note")?.let { KvRow(w("KitNoteLabel"), it) }
        KvRow(w("U3State"), l?.arr("pills")?.objects()?.joinToString(" · ") { it.optString("word") }?.ifEmpty { null } ?: if (x.optBoolean("bound")) w("BadgeLive") else w("PsReleased"))
        for (s in x.arr("spans").objects()) {
            s.obj("since")?.let { a -> KvRow(w("SpanFrom"), a.optString("when"), stack = false) }
            s.obj("until")?.let { a -> KvRow(w("Tail179"), a.optString("when"), stack = false) }
        }
        x.arr("spans").objects().firstOrNull()?.obj("since")?.let { a ->
            a.text("tx")?.let { Long(w("SendTx"), it) }
            a.text("url")?.let { u -> Li(w("OpenExplorer"), icon = Sym2.travelExplore, onClick = { host.openUrl(u) }, tr = { Icon(Sym.openInNew, contentDescription = null, tint = MaterialTheme.colorScheme.onSurfaceVariant) }) }
        }
    }
}

@Composable
fun FaceBookSheet(host: Host) {
    val ui = host.ui
    val x = ui.snap("persona")?.obj("more")?.arr("books")?.objects()?.firstOrNull { it.optString("chain") == ui.arg }
    val l = lineOf(ui, "book:${ui.arg}")
    val key = l?.obj("key")
    Sheet({ ui.drop() }, x?.optString("name").orEmpty(), keys = if (key == null) null else ({
        Leave(w("ToastClose")) { ui.drop() }
        Main(key.optString("word"), enabled = key.optBoolean("on")) {
            ui.drop()
            host.pressed(key)
        }
    })) {
        val pills = l?.arr("pills")?.objects().orEmpty()
        val bad = pills.any { it.optString("shade") == "bad" }
        l?.text("sub")?.takeIf { it.isNotEmpty() }?.let { Bann(it, bad = bad); Gap(8) }
        x?.text("why")?.let { KvRow(w("U3NoEstimateWhy"), it, stack = true) }
        KvRow(w("U3State"), pills.joinToString(" · ") { it.optString("word") }, red = bad, stack = false)
        x?.text("held")?.let { Long(w("KeyInBook"), it) }
    }
}

@Composable
fun FaceHistSheet(host: Host) {
    val ui = host.ui
    val l = lineOf(ui, "opening:${ui.arg}")
    Sheet({ ui.drop() }, w("PsTabHome")) {
        KvRow(w("PsTabHome"), l?.optString("title").orEmpty())
        KvRow(w("FaceWhen"), l?.optString("sub").orEmpty(), stack = false)
        l?.text("copy")?.let { Long(w("SendTx"), it) }
    }
}
