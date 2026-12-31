package com.kaptonia.zikaron.app

import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.CubicBezierEasing
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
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
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.delay
import org.json.JSONArray
import org.json.JSONObject

const val WIZ = "wizard"

private const val GAS = "gas"

private const val LAST = 6

private val EASE = CubicBezierEasing(0.2f, 0f, 0f, 1f)

fun optional(label: String): String = Words.fill("OptionalOf", label)

class WizSeen(val shown: JSONObject) {
    val steps: List<JSONObject> = shown.arr("steps").objects()

    fun title(n: Int): String = if (n == 5) w("GasTopUp") else steps.getOrNull(n - 1)?.optString("title").orEmpty()

    fun done(n: Int): Boolean = steps.getOrNull(n - 1)?.optBoolean("done") == true

    fun cap(n: Int): Int = when {
        !done(1) -> 1
        !done(2) -> minOf(n, 2)
        else -> n.coerceIn(1, LAST)
    }
}

fun mayLeaveWizard(ui: Ui): Boolean = ui.open && (ui.vault?.arr("identities")?.length() ?: 0) > 0

@Composable
fun WizardScreen(host: Host, act: MainActivity) {
    val ui = host.ui
    val z = ui.wiz
    when (z.page) {
        "import" -> return ImportKey(host, act, leave = { z.page = "" }) { key ->
            z.page = ""
            z.to(2, way = 1)
            host.look()
            if (key) host.storeKey()
        }
        "restore" -> return ByBackup(host, act, WIZ) { z.file = null; z.password = ""; ui.troubles.remove(WIZ); z.page = "" }
        "backup" -> return BackupPage(host, act) { host.leaveBackup(); z.page = "" }
    }
    val seen = WizSeen(ui.shown("wizard"))
    val busy = ui.busy(WIZ) || ui.flying("vault") || ui.flying("chaincheck")
    val step = seen.cap(z.step)
    fun go(n: Int, sub: String = "", way: Int? = null) {
        ui.troubles.remove(WIZ)
        z.missed = false
        z.to(seen.cap(n), if (seen.cap(n) == n) sub else "", way)
        host.look()
    }
    fun dropWords() {
        z.bare = false
        z.seen = false
        z.answers = List(3) { "" }
        host.act("DropFresh", face = WIZ)
    }
    fun leave() = if (step == 2 && !seen.done(2) && z.sub.isNotEmpty()) ui.dialog = "wizexit" else host.endWizard(false)
    fun back() {
        when {
            busy -> {}
            step == 2 && z.sub == "check" -> {
                z.answers = List(3) { "" }
                go(2, "words", -1)
            }
            step == 2 && z.sub == "words" -> {
                dropWords()
                go(2, "", -1)
            }
            z.sub.isNotEmpty() -> go(step, "", -1)
            step > 1 -> go(step - 1)
            mayLeaveWizard(ui) -> leave()
            else -> act.moveTaskToBack(true)
        }
    }
    BackHandler { back() }
    LaunchedEffect(step, z.sub) { if (z.step != step) z.to(step) }
    Column(Modifier.fillMaxSize().statusBarsPadding()) {
        Head(host, step, ::leave)
        Box(Modifier.padding(horizontal = 16.dp)) { ProgressBar(step / LAST.toFloat()) }
        AnimatedContent(
            targetState = step to z.sub,
            transitionSpec = {
                val d = z.dir
                (slideInHorizontally(tween(300, easing = EASE)) { 48 * d * 3 } + fadeIn(tween(300))) togetherWith (slideOutHorizontally(tween(200)) { -24 * d } + fadeOut(tween(120)))
            },
            modifier = Modifier.weight(1f),
            label = "step",
        ) { (n, sub) ->
            Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState())) {
                Text(seen.title(n), fontSize = 30.sp, lineHeight = 38.sp, modifier = Modifier.padding(start = 16.dp, end = 16.dp, top = 28.dp, bottom = 12.dp))
                when (n) {
                    1 -> PinStep(host, seen, busy)
                    2 -> KeyStep(host, seen, sub, busy, ::go)
                    3 -> if (sub == "custom") CustomChain(host) else NetStep(host, busy)
                    4 -> LedgerStep(host, seen, busy)
                    5 -> GasStep(host, seen)
                    else -> BackupStep(host, seen)
                }
                Gap(24)
            }
        }
        Column(Modifier.navigationBarsPadding().imePadding()) { Foot(host, seen, step, z.sub, busy, ::back, ::go) }
    }
    if (ui.sheet == "wizsteps") StepsSheet(host, seen, step) { n ->
        ui.drop()
        if (step == 2 && !seen.done(2) && z.sub.isNotEmpty()) dropWords()
        go(n)
    }
    if (ui.sheet == "wizledger") LedgerSheet(host)
    if (ui.sheet == "wizadopt") AdoptSheet(host, act)
    if (ui.dialog == "wizexit") Tell(w("WizExitTitle"), { ui.dialog = "" }, leave = w("WizExitKeep"), go = w("WizExitGo"), red = true, onGo = {
        ui.dialog = ""
        dropWords()
        z.to(2)
        if (mayLeaveWizard(ui)) host.endWizard(false)
    })
}

@Composable
private fun Head(host: Host, step: Int, leave: () -> Unit) {
    val ui = host.ui
    val c = MaterialTheme.colorScheme
    var menu by remember { mutableStateOf(false) }
    Row(Modifier.fillMaxWidth().height(64.dp).padding(start = 8.dp, end = 4.dp), verticalAlignment = Alignment.CenterVertically) {
        Row(Modifier.clip(RoundedCornerShape(20.dp)).clickable { ui.lift("wizsteps") }.height(40.dp).padding(start = 8.dp, end = 4.dp), verticalAlignment = Alignment.CenterVertically) {
            Text(Words.fill("WizCount", "$step", "$LAST"), fontSize = 14.sp, lineHeight = 20.sp, fontWeight = FontWeight.Medium, color = c.primary)
            Icon(Sym2.arrowDropDown, contentDescription = null, tint = c.primary, modifier = Modifier.size(20.dp))
        }
        Spacer(Modifier.weight(1f))
        if (mayLeaveWizard(ui)) TextButton(onClick = leave) { Text(w("WizExit")) }
        Box {
            IconButton(onClick = { menu = true }) { Icon(Sym.translate, contentDescription = w("Language")) }
            DropdownMenu(expanded = menu, onDismissRequest = { menu = false }, modifier = Modifier.width(200.dp)) {
                for ((k, name) in listOf("zh" to "中文", "en" to "English")) DropdownMenuItem(
                    text = { Text(name) },
                    trailingIcon = if (ui.vault?.optString("lang") == k) ({ Icon(Sym.check, contentDescription = null) }) else null,
                    onClick = { menu = false; host.act("SetLang", "lang" to k) },
                )
            }
        }
    }
}

@Composable
private fun StepsSheet(host: Host, seen: WizSeen, step: Int, go: (Int) -> Unit) {
    val c = MaterialTheme.colorScheme
    Sheet({ host.ui.drop() }, w("PageFirstRun")) {
        seen.steps.forEachIndexed { i, s ->
            val n = i + 1
            val done = s.optBoolean("done")
            val on = n == step
            Li(seen.title(n), enabled = on || (seen.cap(n) == n && (done || n <= step)), onClick = { go(n) }, lead = {
                Box(Modifier.size(28.dp).clip(CircleShape).let { if (done) it.background(c.secondaryContainer) else it.border(if (on) 2.dp else 1.dp, if (on) c.primary else c.outline, CircleShape) }, contentAlignment = Alignment.Center) {
                    if (done) Icon(Sym.check, contentDescription = null, tint = c.onSecondaryContainer, modifier = Modifier.size(18.dp)) else Text("$n", fontSize = 14.sp, color = if (on) c.primary else c.onSurfaceVariant)
                }
            })
        }
    }
}

@Composable
private fun DoneHead() = ResHead(Sym.check, w("Done"))

@Composable
private fun PinStep(host: Host, seen: WizSeen, busy: Boolean) {
    val z = host.ui.wiz
    if (seen.done(1) && !busy) return DoneHead()
    FormCol(8) {
        NewPin(z.first, z.pin, z.pinErr, !busy, z.shake, w("IdPin"), true, { pin, first, err, shook ->
            z.pin = pin
            z.first = first
            z.pinErr = err
            if (shook) z.shake++
        }) { pin -> host.act("SetPin", "pin" to pin, "again" to pin, face = WIZ) }
    }
    if (busy) BusyLine(quiet(w("VaultBusy")))
    host.ui.troubles[WIZ]?.let { ErrBox(it) }
}

@Composable
private fun KeyStep(host: Host, seen: WizSeen, sub: String, busy: Boolean, go: (Int, String, Int?) -> Unit) {
    val ui = host.ui
    val z = ui.wiz
    when {
        sub == "words" -> {
            Secure()
            Box(Modifier.padding(horizontal = 16.dp, vertical = 4.dp)) {
                WordBoard(z.shown.ifEmpty { List(12) { "" } }, z.bare && z.shown.isNotEmpty(), { z.bare = true; z.seen = true; host.look() }, { z.bare = false; host.look() })
            }
        }
        sub == "check" -> {
            Secure()
            val picks = ui.vault?.obj("fresh")?.arr("picks")?.let { a -> (0 until a.length()).map { a.optInt(it) } }.orEmpty()
            Box(Modifier.padding(horizontal = 16.dp, vertical = 4.dp)) {
                CheckBoard(picks, z.answers, !busy) { k, v ->
                    z.answers = z.answers.toMutableList().also { it[k] = v }
                    ui.troubles.remove(WIZ)
                }
            }
            Gap(16)
            ErrBox(ui.troubles[WIZ])
        }
        seen.done(2) -> {
            DoneHead()
            ui.vault?.text("anchor")?.let { KvRow(w("IdAddress"), it, copy = it, stack = true, mono = true) }
        }
        else -> {
            FormCol { Field(optional(w("IdLabel")), z.label, { z.label = it.take(40) }, enabled = !busy) }
            Gap(12)
            ErrBox(ui.troubles[WIZ])
            Li(w("WizDoGenerate"), icon = Sym.add, chev = true, enabled = !busy, onClick = {
                host.act("NewIdentity", face = WIZ) { got ->
                    if (!got.optBoolean("ok")) return@act
                    z.bare = false
                    z.seen = false
                    z.answers = List(3) { "" }
                    go(2, "words", 1)
                }
            })
            Li(w("IdDoImportExisting"), icon = Sym.key, chev = true, enabled = !busy, onClick = { z.page = "import"; ui.troubles.remove(WIZ) })
            Li(w("BackupRestoreTitle"), icon = Sym2.settingsBackupRestore, chev = true, enabled = !busy, onClick = { z.page = "restore"; ui.troubles.remove(WIZ) })
        }
    }
}

@Composable
private fun NetStep(host: Host, busy: Boolean) {
    val ui = host.ui
    val z = ui.wiz
    val shown = ui.shown("wizard")
    val now = shown.optString("network")
    val names = shown.arr("networks").objects().associate { it.optString("name") to it.optString("said") }
    val test = now == "sepolia"
    ui.troubles[WIZ]?.let {
        ErrBox(it)
        Gap(8)
    }
    Rad(names["mainnet"].orEmpty(), !test && z.pickOr(now) == "mainnet", enabled = !test && !busy) { z.pick = "mainnet"; ui.troubles.remove(WIZ) }
    Rad(names["custom"].orEmpty(), !test && z.pickOr(now) == "custom", enabled = !test && !busy) { z.pick = "custom"; ui.troubles.remove(WIZ) }
    Gap(16)
    Tog(w("ChainTagTest"), test, enabled = !busy) { on ->
        z.pick = ""
        host.act("ChooseNetwork", "name" to if (on) "sepolia" else "mainnet", face = WIZ)
    }
}

@Composable
private fun LedgerStep(host: Host, seen: WizSeen, busy: Boolean) {
    val ui = host.ui
    val z = ui.wiz
    if (seen.done(4)) {
        DoneHead()
        KvRow(w("CfWhere"), w("PrivateStorage"))
        return
    }
    val held = seen.shown.text("ledger")
    if (held != null) Bann("", held, bad = true) else FormCol { Field(optional(w("CfWhat")), z.statement, { z.statement = it.take(240) }, rows = 2, enabled = !busy) }
    Gap(12)
    if (held == null) {
        val f = ui.troubles[WIZ]
        if (f != null && ui.sheet.isEmpty()) {
            ErrBox(f)
            Gap(8)
        }
    }
    Li(w("AdoptGroup"), icon = Sym.folderOpen, chev = true, enabled = !busy, onClick = { z.adopt = null; ui.troubles.remove(ADOPT); ui.lift("wizadopt") })
}

@Composable
private fun LedgerSheet(host: Host) {
    val ui = host.ui
    val z = ui.wiz
    val busy = ui.busy(WIZ)
    Sheet({ ui.drop() }, w("WizGenesisTitle"), lock = busy, keys = {
        Leave(w("CfBack"), enabled = !busy) { ui.drop() }
        Main(if (busy) w("Creating") else w("WizGenesisTitle"), busy = busy, red = true) {
            host.act("Genesis", "statement" to z.statement.trim(), face = WIZ) { ui.drop() }
        }
    }) {
        KvRow(w("CfWhat"), z.statement.trim().ifEmpty { w("CfBlank") }, stack = true)
        KvRow(w("CfCost"), w("CfCostLocal"))
        KvRow(w("CfWhere"), w("PrivateStorage"))
    }
}

private const val ADOPT = "adopt"

@Composable
fun AdoptSheet(host: Host, act: MainActivity) {
    val ui = host.ui
    val z = ui.wiz
    val busy = ui.busy(ADOPT) || z.taking
    fun leave() {
        z.adopt?.let { p -> host.run { e -> e.done(p.file.path) } }
        z.adopt = null
        ui.troubles.remove(ADOPT)
        ui.drop()
    }
    Sheet({ leave() }, w("AdoptGroup"), lock = busy, keys = {
        Leave(w("CfBack"), enabled = !busy) { leave() }
        Main(if (busy) w("Adopting") else w("DoAdopt"), enabled = z.adopt != null, busy = busy, red = true) {
            val p = z.adopt ?: return@Main
            host.act("Adopt", "dir" to p.file.path, face = ADOPT) { got -> if (got.optBoolean("ok")) leave() }
        }
    }) {
        FormCol(0) {
            PickField(w("WizAdoptFolder"), z.adopt?.name.orEmpty(), Sym.folderOpen, enabled = !busy) {
                act.pickTree { tree ->
                    if (tree == null) return@pickTree
                    z.taking = true
                    host.files.folder(tree) { p ->
                        z.taking = false
                        if (p != null) {
                            z.adopt?.let { old -> host.run { e -> e.done(old.file.path) } }
                            z.adopt = p
                            ui.troubles.remove(ADOPT)
                        }
                    }
                }
            }
        }
        Gap(12)
        ErrBox(ui.troubles[ADOPT])
    }
}

@Composable
private fun GasStep(host: Host, seen: WizSeen) {
    val ui = host.ui
    val z = ui.wiz
    val c = MaterialTheme.colorScheme
    val g = seen.shown.obj("gas") ?: JSONObject()
    val addr = g.text("address")
    val code = g.text("code")
    val word = g.obj("state")?.optString("word").orEmpty()
    if (addr != null && code != null) Column(Modifier.fillMaxWidth().padding(top = 8.dp, bottom = 16.dp), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(12.dp)) {
        QrCode(code, 208, w("WizGasScan"))
        Text(w("WizGasScan"), fontSize = 14.sp, lineHeight = 20.sp, color = c.onSurfaceVariant, textAlign = TextAlign.Center)
    } else if (addr != null) {
        Text(w("GasNoChain"), fontSize = 14.sp, lineHeight = 20.sp, color = c.onSurfaceVariant, modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp))
    }
    KvRow(w("IdAddress"), addr ?: bare(w("U4NeedKeyWhat")), copy = addr, stack = addr != null, mono = addr != null)
    KvRow(w("GasHeld"), word, red = g.obj("state")?.optString("kind") == "bad" && !word.startsWith("0"))
    ui.troubles[GAS]?.takeIf { it.human !in word }?.let {
        Gap(8)
        ErrBox(it)
    }
    if (z.missed) {
        Gap(8)
        Bann(w("WizGasNotSeen"))
    }
    LaunchedEffect(seen.done(5), z.arrived) {
        if (!z.arrived || !seen.done(5)) return@LaunchedEffect
        delay(1000)
        z.arrived = false
        if (z.open && z.step == 5) {
            z.to(6)
            host.look()
        }
    }
}

@Composable
private fun BackupStep(host: Host, seen: WizSeen) {
    if (seen.done(6)) {
        DoneHead()
        seen.shown.obj("made")?.optString("said")?.takeIf { it.isNotEmpty() }?.let { KvRow(w("DataBackupFile"), it.substringAfterLast('/'), stack = true) }
        return
    }
    KvRow(w("DataContent"), seen.shown.optString("carries"), stack = true)
}

@Composable
private fun Foot(host: Host, seen: WizSeen, step: Int, sub: String, busy: Boolean, back: () -> Unit, go: (Int, String, Int?) -> Unit) {
    val ui = host.ui
    val z = ui.wiz
    val prev = @Composable { if (step > 1) Leave(w("WizPrev"), enabled = !busy, onClick = back) }
    val next = { if (step == LAST) host.endWizard(true) else go(step + 1, "", 1) }
    when {
        step == 1 -> if (seen.done(1) && !busy) FootBar { Main(w("WizardNext")) { next() } }
        step == 2 && sub == "words" -> FootBar {
            prev()
            Main(w("IdDoCopied"), enabled = z.seen) {
                z.bare = false
                go(2, "check", 1)
            }
        }
        step == 2 && sub == "check" -> FootBar {
            prev()
            Main(if (busy) quiet(w("VaultBusy")) else w("IdDoConfirm"), enabled = z.answers.all { it.isNotBlank() }, busy = busy) {
                val picks = ui.vault?.obj("fresh")?.arr("picks") ?: JSONArray()
                val answers = JSONArray((0 until picks.length()).map { k -> JSONArray(listOf(picks.optInt(k), z.answers.getOrElse(k) { "" }.trim())) })
                host.act("ConfirmIdentity", "answers" to answers, "label" to z.label.trim(), "network" to ui.shown("wizard").optString("network"), face = WIZ) { got ->
                    if (!got.optBoolean("ok")) return@act
                    z.shown = emptyList()
                    z.seen = false
                    go(2, "", 1)
                }
            }
        }
        step == 2 -> FootBar {
            prev()
            if (seen.done(2)) Main(w("WizardNext")) { next() } else Spacer(Modifier.weight(1f).heightIn(min = 48.dp))
        }
        step == 3 && sub == "custom" -> CustomFoot(host, prev) { go(4, "", 1) }
        step == 3 -> FootBar {
            prev()
            Main(w("WizardNext"), busy = busy) {
                val now = ui.shown("wizard").optString("network")
                when {
                    now == "sepolia" -> next()
                    z.pickOr(now) == "custom" -> {
                        z.chain.begin()
                        go(3, "custom", 1)
                    }
                    seen.done(3) && now == "mainnet" -> next()
                    else -> host.act("ChooseNetwork", "name" to "mainnet", face = WIZ) { got -> if (got.optBoolean("ok")) next() }
                }
            }
        }
        seen.done(step) && !(step == 5 && (z.arrived || busy)) -> FootBar {
            prev()
            Main(if (step == LAST) w("WizFinish") else w("WizardNext")) { next() }
        }
        step == 4 -> FootBar {
            prev()
            Leave(w("WizLater"), enabled = !busy) { next() }
            if (seen.shown.text("ledger") != null) Main(w("DoFetchLedger")) { host.endWizard(false); host.go(Place("restore")) }
            else Main(w("WizGenesisTitle"), enabled = !busy) { ui.troubles.remove(WIZ); ui.lift("wizledger") }
        }
        step == 5 -> {
            val reading = ui.busy(GAS) || z.arrived
            FootBar {
                prev()
                Leave(w("WizLater")) { next() }
                Main(if (reading) w("Reading") else w("WizSent"), enabled = seen.shown.obj("gas")?.has("code") == true, busy = reading) {
                    z.missed = false
                    host.act("ReadChain", face = GAS) { got ->
                        val ok = got.optBoolean("ok")
                        host.after { if (WizSeen(ui.shown("wizard")).done(5)) z.arrived = true else z.missed = ok }
                    }
                }
            }
        }
        else -> FootBar {
            prev()
            Leave(w("WizLaterDo")) { next() }
            Main(w("BackupExportTitle")) { ui.backup.clear(); z.page = "backup" }
        }
    }
}
