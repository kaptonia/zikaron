package com.kaptonia.zikaron.app

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import java.io.File
import org.json.JSONObject

const val SIGN = "sign"

fun digits(typed: String, max: Int): String = java.text.Normalizer.normalize(typed, java.text.Normalizer.Form.NFKC).filter { it in '0'..'9' }.take(max)

fun packed(typed: String): String = typed.filterNot { it.isWhitespace() }

fun Host.newGrant(work: String = "", named: String = "", upstream: String = "") {
    leaveGrant()
    ui.deal.work = work
    ui.deal.named = named
    ui.deal.upstream = upstream
    ui.deal.up = upstream
    ui.troubles.remove(SIGN)
    go(Place(if (upstream.isEmpty()) "newgrant" else "relicense", upstream))
}

fun Host.leaveGrant() {
    ui.deal.file?.let { f -> run { e -> e.done(f.file.path) } }
    ui.deal.blank()
}

fun Host.renew(id: String) = run { e ->
    val got = JSONObject(e.renew(id))
    main.post {
        leaveGrant()
        val d = ui.deal
        d.grantee = got.optString("grantee")
        d.work = got.optString("work")
        d.terms = got.optString("terms")
        d.scope = got.optString("scope")
        d.upstream = got.optString("upstream")
        d.alone = got.optBoolean("exclusive")
        d.span = "x"
        d.day = got.optString("day")
        d.at = got.arr("at").texts()
        d.lasts = got.arr("lasts").texts()
        d.after = got.optBoolean("after")
        got.obj("file")?.let { f ->
            d.file = Picked(f.optString("name"), File(f.optString("path")), 0)
            d.size = f.optString("size")
        }
        ui.troubles.remove(SIGN)
        go(Place("newgrant"))
    }
}

private fun Host.takeTerms(p: Picked?) {
    if (p == null) return
    val d = ui.deal
    d.hashing = true
    files.later {
        val got = uniffi.zikaron_mobile.fileHash(p.file.path)
        main.post {
            d.hashing = false
            if (got == null) return@post ui.say(w("FileUnread"), w("FileUnreadNext"), bad = true)
            d.file?.let { old -> run { e -> e.done(old.file.path) } }
            d.file = p
            d.size = got.size
            d.terms = got.hash
            ui.troubles.remove(SIGN)
            look()
        }
    }
}

@Composable
private fun RowScope.Block(name: String, day: String, hm: String, go: () -> Unit) {
    val c = MaterialTheme.colorScheme
    Column(Modifier.weight(1f).clip(RoundedCornerShape(12.dp)).background(c.surfaceContainer).clickable(onClickLabel = name, onClick = go).padding(horizontal = 12.dp, vertical = 12.dp)) {
        Text(name, fontSize = 12.sp, lineHeight = 16.sp, color = c.onSurfaceVariant)
        Text(day, fontSize = 16.sp, lineHeight = 24.sp, fontWeight = FontWeight.Medium)
        if (hm.isNotEmpty()) Text(hm, fontSize = 13.sp, lineHeight = 20.sp, color = c.onSurfaceVariant)
    }
}

@Composable
private fun RowScope.Num(name: String, value: String, max: Int, err: String, set: (String) -> Unit) = Field(name, value, { set(digits(it, max)) }, Modifier.weight(1f), digits = true, err = err.takeIf { it.isNotEmpty() })

private fun toCustom(host: Host, span: JSONObject?) {
    val d = host.ui.deal
    if (d.custom) return
    val at = span?.obj("start")
    d.day = at?.optString("day").orEmpty()
    d.at = at?.optString("hm").orEmpty().split(':').let { if (it.size == 2) it else listOf("", "") }
    d.lasts = listOf(d.span, "", "")
    d.none = false
    d.span = "x"
    host.look()
}

@Composable
private fun Spans(host: Host, more: JSONObject?, form: JSONObject?) {
    val d = host.ui.deal
    val x = more?.obj("span")
    LaunchedEffect(x, d.end) {
        val l = x?.arr("lasts")?.texts() ?: return@LaunchedEffect
        if (d.end.isNotEmpty() && l.size == 3 && l != d.lasts) {
            d.lasts = l
            d.end = ""
        }
    }
    var dates by remember { mutableStateOf(false) }
    Sh(w("U3Window"))
    Seg(listOf("7" to w("U3Days7"), "30" to w("U3Days30"), "90" to w("U3Days90"), "x" to w("U3Custom")), d.span) { k ->
        if (k == "x") toCustom(host, x) else {
            d.span = k
            d.after = false
            host.look()
        }
    }
    val no = form?.text("noSpan").takeIf { !d.custom }
    if (no != null) Bann(no, icon = Sym.warning, key = if (host.ui.flying("chainTime")) w("Reading") else w("NavRefresh")) { host.act("ReadChainTime") }
    else Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 4.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        val (a, z) = x?.obj("start") to x?.obj("end")
        val open = { toCustom(host, x); dates = true }
        Block(w("DateFrom"), a?.optString("day") ?: d.day.ifEmpty { "–" }, if (d.custom) a?.optString("hm").orEmpty() else "", open)
        Column(horizontalAlignment = Alignment.CenterHorizontally) {
            x?.text("for")?.let { Text(it, fontSize = 13.sp, lineHeight = 18.sp, color = MaterialTheme.colorScheme.onSurfaceVariant) }
            Icon(Sym.chevronRight, contentDescription = null, tint = MaterialTheme.colorScheme.onSurfaceVariant)
        }
        Block(w("DateTo"), z?.optString("day") ?: if (d.none && d.custom) w("CountdownNoWindow") else w("SetNone"), if (d.custom) z?.optString("hm").orEmpty() else "", open)
    }
    if (dates) RangePicker(d.day, x?.obj("end")?.optString("day").orEmpty(), close = { dates = false }) { a, b ->
        dates = false
        d.day = a
        d.none = false
        if (b.isNotEmpty() && b != a) d.end = b
        host.look()
    }
    if (d.custom) {
        val start = x?.arr("startWhy")?.texts().orEmpty()
        val lasts = x?.arr("lastsWhy")?.texts().orEmpty()
        FormCol {
            Text(w("GrantStartAt"), fontSize = 14.sp, lineHeight = 20.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                listOf("GrantHour", "GrantMinute").forEachIndexed { i, k -> Num(w(k), d.at[i], 2, start.getOrElse(i) { "" }) { v -> d.at = d.at.toMutableList().also { it[i] = v }; host.look() } }
            }
            if (!d.none) {
                Text(w("GrantLasts"), fontSize = 14.sp, lineHeight = 20.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    listOf("CliLastsDays", "CliLastsHours", "CliLastsMinutes").forEachIndexed { i, k -> Num(w(k), d.lasts[i], if (i == 0) 6 else 2, lasts.getOrElse(i) { "" }) { v -> d.lasts = d.lasts.toMutableList().also { it[i] = v }; host.look() } }
                }
            }
        }
        Tog(w("CountdownNoWindow"), d.none) { d.none = it; host.look() }
    }
    if (d.after) Column(Modifier.padding(horizontal = 12.dp)) { KeySay(w("RenewAfter")) }
    form?.text("stale")?.takeIf { !d.custom }?.let { Gap(12); Bann(it, icon = Sym.warning) }
}

private fun termsSaid(d: Deal): String = d.file?.let { listOf(middle(it.name, 26), d.size).filter { x -> x.isNotEmpty() }.joinToString(" · ") } ?: if (d.terms.isNotEmpty()) w("TermsTyped") else ""

@Composable
private fun Tail(icon: androidx.compose.ui.graphics.vector.ImageVector, say: String, enabled: Boolean = true, go: () -> Unit) = IconButton(onClick = go, enabled = enabled) { Icon(icon, contentDescription = say, tint = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = if (enabled) 1f else DIM)) }

@Composable
fun AddressTail(host: Host, value: String, want: String, set: (String) -> Unit, people: (() -> Unit)? = null, some: Boolean = true) {
    Row {
        if (value.isNotEmpty()) Tail(Sym.close, w("PickClear")) { set("") } else {
            Tail(Sym.contentPaste, w("MenuPaste")) { host.activity?.pasted()?.let { set(packed(it)) } }
            Tail(Sym.qrCodeScanner, w("ScanWord")) { host.activity?.let { a -> startScan(host, a, want) { got -> set(got.optString(if (got.optString("kind") == "key") "key" else "address")) } } }
            if (people != null) Tail(Sym.contacts, w("U3RecentDots"), some, people)
        }
    }
}

@Composable
fun GrantFields(host: Host, act: MainActivity, sub: String?) {
    val ui = host.ui
    val d = ui.deal
    val s = ui.snap("grants")
    val more = s?.obj("more")
    val form = s?.obj("shown")?.obj("form")
    val people = more?.arr("people")?.objects().orEmpty()
    val label = people.firstOrNull { it.optString("address").equals(d.grantee, ignoreCase = true) }?.text("label").orEmpty()
    fun put(set: () -> Unit) {
        set()
        host.look()
    }
    FormCol {
        Field(w("U3ToWhom"), d.grantee, { v -> put { d.grantee = packed(v) } }, rows = if (d.grantee.length > 24) 2 else 1, mono = d.grantee.isNotEmpty(), err = form?.text("granteeWhy"), help = label, tail = { AddressTail(host, d.grantee, "address", { v -> put { d.grantee = v } }, { ui.deal.aq = ""; ui.lift("people") }, people.isNotEmpty()) })
        val works = (more?.optInt("worksAll") ?: 0) > 0
        val chosen = sub ?: more?.arr("works")?.objects()?.firstOrNull { it.optString("work").equals(d.work, ignoreCase = true) }?.optString("name") ?: d.named.ifEmpty { if (d.work.isEmpty()) "" else shortHex(d.work) }
        if (sub != null) Field(w("U3Work"), sub, {}, enabled = false)
        else PickField(w("U3Work"), middle(chosen, 34), Sym.chevronRight, enabled = works, hint = if (works || more?.optBoolean("worksRead") != true) w("U3PickWorkHint") else w("U3NoWorksYet")) { ui.lift("works") }
        PickField(w("U3TermsFile"), if (d.hashing) w("U3Hashing") else termsSaid(d), Sym2.fileOpen, enabled = !d.hashing, hint = w("PickFile")) { act.pick { p -> host.takeTerms(p) } }
    }
    Spans(host, more, form)
    val clash = form?.obj("clash")
    val kind = clash?.optString("shade")
    Gap(12)
    if (kind == "bad" || kind == "warn") Bann(clash.optString("word"), bad = kind == "bad", icon = if (kind == "bad") null else Sym.warning)
    else if (kind == "ok" && (d.work.isNotEmpty())) Column(Modifier.padding(horizontal = 12.dp)) { KeySay(clash.optString("word")) }
    Gap(8)
    Tog(w("GrantExclusive"), d.alone, s = w("GrantExclusiveNote")) { v -> put { d.alone = v } }
    FormCol { Field(w("ScopeOptional"), d.scope, { v -> put { d.scope = v } }, rows = 2) }
    Gap(8)
    val tail = listOf(if (d.upstream.isEmpty()) "" else w("UpstreamFilled"), if (d.file != null) w("U3TermsFilled") else if (d.terms.isNotEmpty()) w("TermsTyped") else "").filter { it.isNotEmpty() }.joinToString(" · ").ifEmpty { w("SetNone") }
    FoldRow(w("U3MoreOptions"), tail, start = sub != null) {
        FormCol(0) {
            Field(w("U3Upstream"), d.upstream, { v -> put { d.upstream = packed(v) } }, enabled = sub == null, rows = if (d.upstream.length > 30) 2 else 1, mono = d.upstream.isNotEmpty(), err = form?.text("upstreamWhy"))
            Field(w("U3TermsHash"), d.terms, { v ->
                put {
                    d.terms = packed(v)
                    d.file?.let { old -> host.run { e -> e.done(old.file.path) } }
                    d.file = null
                }
            }, rows = if (d.terms.length > 30) 2 else 1, mono = d.terms.isNotEmpty(), err = form?.text("termsWhy"))
        }
    }
}

@Composable
fun GrantFoot(host: Host) {
    val ui = host.ui
    val form = ui.snap("grants")?.obj("shown")?.obj("form")
    val no = ui.shell?.obj("mayWrite")?.optString("why")
    FootBar(no ?: form?.optString("why").orEmpty()) {
        Main(w("GrantConfirm"), enabled = no == null && form?.optBoolean("ready") == true) {
            ui.troubles.remove(SIGN)
            ui.lift("grantsign")
        }
    }
}

@Composable
fun NewGrantPage(host: Host, act: MainActivity) = Shell(w("V2NewGrant"), foot = { GrantFoot(host) }) {
    item {
        Banner(host)
        GrantFields(host, act, null)
    }
}

@Composable
fun PeopleSheet(host: Host) {
    val ui = host.ui
    val d = ui.deal
    val q = d.aq.trim().lowercase()
    val rows = ui.snap("grants")?.obj("more")?.arr("people")?.objects().orEmpty().filter { q.isEmpty() || (it.optString("address") + it.text("label").orEmpty()).lowercase().contains(q) }
    Sheet({ ui.drop() }, w("U3RecentDots"), keys = { Leave(w("CfBack")) { ui.drop() } }) {
        SearchBar(d.aq, w("SearchAddress"), { d.aq = it })
        if (rows.isEmpty()) NoRow()
        for (r in rows) {
            val (a, l) = r.optString("address") to r.text("label")
            Li(l ?: shortHex(a), if (l == null) "" else shortHex(a), icon = Sym.contacts, onClick = {
                d.grantee = a
                ui.drop()
                host.look()
            })
        }
    }
}

@Composable
fun WorksSheet(host: Host) {
    val ui = host.ui
    val d = ui.deal
    val more = ui.snap("grants")?.obj("more")
    val rows = more?.arr("works")?.objects().orEmpty()
    Sheet({ ui.drop() }, w("V2PickWorkBtn"), keys = { Leave(w("CfBack")) { ui.drop() } }) {
        if ((more?.optInt("worksAll") ?: 0) == 0) return@Sheet EmptyBox(w("WorksNone"), Sym2.libraryBooks, w("RecordFirst"))
        SearchBar(d.wq, w("SearchWorks"), { d.wq = it; host.look() }, tail = { RangeKey(d.wfrom, d.wto) { a, b -> d.wfrom = a; d.wto = b; host.look() } })
        DateChip(d.wfrom, d.wto) { d.wfrom = ""; d.wto = ""; host.look() }
        if (rows.isEmpty()) NoRow()
        for (r in rows) {
            val open = r.optBoolean("open")
            val why = r.text("why").orEmpty()
            val first = r.text("first").orEmpty()
            val mine = r.optString("work").equals(d.work, ignoreCase = true)
            Li(r.optString("name"), first.ifEmpty { why }, enabled = open, struck = r.optBoolean("gone"), mid = true, tall = true, lead = { rowLead(json("type" to "history", "original" to r.obj("original"))) }, tr = if (mine) ({ Icon(Sym.check, contentDescription = null) }) else if (first.isNotEmpty() && why.isNotEmpty()) ({ TailText(why) }) else null, onClick = {
                d.work = r.optString("work")
                d.named = r.optString("name")
                ui.drop()
                host.look()
            })
        }
    }
}

@Composable
fun GrantSignSheet(host: Host, act: MainActivity) {
    val ui = host.ui
    val d = ui.deal
    val s = ui.snap("grants")
    val more = s?.obj("more")
    val form = s?.obj("shown")?.obj("form")
    val sub = d.up.isNotEmpty()
    val busy = ui.busy(SIGN)
    val f = ui.troubles[SIGN]
    val auto = ui.shell?.optBoolean("auto") == true
    val x = more?.obj("span")
    val name = if (sub) ui.snap("held")?.obj("shown")?.obj("relicense")?.optString("name").orEmpty() else more?.arr("works")?.objects()?.firstOrNull { it.optString("work").equals(d.work, ignoreCase = true) }?.optString("name") ?: d.named
    val who = more?.arr("people")?.objects()?.firstOrNull { it.optString("address").equals(d.grantee, ignoreCase = true) }?.text("label") ?: shortHex(d.grantee)
    val fix = when (f?.go) {
        "terms" -> w("Repick") to { act.pick { p -> host.takeTerms(p) } }
        "work" -> w("SwapRecord") to { ui.lift("works") }
        else -> f?.let { host.fixOf(it) }
    }
    fun leave() {
        ui.troubles.remove(SIGN)
        ui.drop()
    }
    Sheet({ leave() }, if (f != null) w("NotIssued") else if (sub) w("U4RelicenseGo") else w("U3GrantKey"), lock = busy, keys = {
        Leave(w("CfBack"), enabled = !busy) { leave() }
        Main(if (busy) w("IssuingNow") else fix?.first ?: if (f != null) w("U3Retry") else if (auto) w("AnchorNowKey") else w("AddToLedgerKey"), busy = busy) {
            if (fix != null) {
                leave()
                return@Main fix.second()
            }
            val draft = json("grantee" to d.grantee, "work" to d.work, "terms" to d.terms, "history" to "", "from" to x?.optString("from").orEmpty(), "to" to x?.optString("to").orEmpty(), "scope" to d.scope, "upstream" to d.upstream, "supersedes" to "")
            host.act("DraftGrant", "draft" to draft, "exclusive" to d.alone, "termsFile" to d.file?.file?.path.orEmpty(), face = SIGN) { got ->
                if (ui.troubles.peek(SIGN)?.code == "CONFLICT") {
                    leave()
                    ui.ask("grantclash")
                }
                if (!got.optBoolean("ok")) return@act
                val id = got.obj("answer")?.text("entryId")
                ui.drop()
                host.leaveGrant()
                if (id != null) ui.nav.swap(Place("grant", id))
                host.look()
                if (auto) host.sendOnce()
            }
        }
    }) {
        ErrBox(f)
        if (f != null) Gap(8)
        KvRow(w("U3ToWhom"), who, stack = false)
        KvRow(w("U3Work"), middle(name, 30), stack = false)
        KvRow(w("U3Window"), x?.text("for") ?: w("CountdownNoWindow"), sub = if (x?.has("end") == true) windowSaid(x, d.custom) else "", stack = false)
        KvRow(w("U3TermsDoc"), termsSaid(d), stack = false)
        KvRow(w("ExclusiveMark"), if (d.alone) w("ExclusiveSigned") else w("ExclusiveNo"))
        if (d.scope.isNotBlank()) KvRow(w("U3ScopeNote"), d.scope.trim())
        KvRow(w("CfCost"), if (auto) w("U3CostSendNext") else w("U3CostQueue"))
        FoldRow(w("SetEvidence")) {
            if (d.upstream.isNotEmpty()) Long(w("U4Upstream"), d.upstream)
            Long(w("U3ToWhom"), d.grantee)
            Long(w("ContentHash"), d.work)
            Long(w("U3TermsHash"), d.terms)
        }
    }
}

private fun windowSaid(x: JSONObject, exact: Boolean): String = listOf("start", "end").mapNotNull { x.obj(it) }.joinToString(" – ") { it.optString("day") + if (exact) " " + it.optString("hm") else "" }

@Composable
fun GrantClashDialog(host: Host) {
    val ui = host.ui
    val rows = ui.snap("grants")?.obj("more")?.arr("clash")?.objects().orEmpty()
    Tell(w("ClashTitle"), { ui.dialog = "" }, msg = w("ClashBody") + "\n" + w("ExclusiveNote"), leave = w("CfBack"), go = w("ChangeSpan"), onGo = {
        ui.dialog = ""
        toCustom(host, ui.snap("grants")?.obj("more")?.obj("span"))
    }) {
        Column {
            Gap(8)
            for (r in rows) Li(r.text("label") ?: shortHex(r.optString("grantee")), r.optString("span"), swrap = true, chev = true, onClick = {
                ui.dialog = ""
                host.go(Place("grant", r.optString("id")))
            })
            if (rows.isNotEmpty()) FoldRow(w("SetEvidence")) { for (r in rows) Long(w("DetailPick"), r.optString("id")) }
        }
    }
}
