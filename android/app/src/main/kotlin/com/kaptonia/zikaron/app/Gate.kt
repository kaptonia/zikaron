package com.kaptonia.zikaron.app

import android.graphics.drawable.Drawable
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.graphics.drawable.toBitmap

const val DOOR = "door"

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun Page(title: String, back: (() -> Unit)?, sub: String = "", held: Boolean = false, actions: @Composable RowScope.() -> Unit = {}, foot: (@Composable () -> Unit)? = null, body: @Composable ColumnScope.() -> Unit) {
    val bar = TopAppBarDefaults.pinnedScrollBehavior()
    BackHandler(enabled = held) {}
    if (back != null && !held) BackHandler { back() }
    Scaffold(
        modifier = Modifier.nestedScroll(bar.nestedScrollConnection),
        containerColor = MaterialTheme.colorScheme.background,
        topBar = {
            TopAppBar(
                title = {
                    Column {
                        Text(title, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        if (sub.isNotEmpty()) Text(sub, fontSize = 12.sp, lineHeight = 16.sp, color = MaterialTheme.colorScheme.onSurfaceVariant, maxLines = 1)
                    }
                },
                navigationIcon = { if (back != null) IconButton(onClick = back, enabled = !held) { Icon(Sym.arrowBack, contentDescription = w("OldDataBack")) } },
                actions = actions,
                scrollBehavior = bar,
                colors = TopAppBarDefaults.topAppBarColors(containerColor = MaterialTheme.colorScheme.background, scrolledContainerColor = MaterialTheme.colorScheme.surfaceContainer),
            )
        },
        bottomBar = { if (foot != null) Column(Modifier.navigationBarsPadding().imePadding()) { foot() } },
    ) { pad ->
        Column(Modifier.padding(pad).fillMaxSize().let { if (foot == null) it.imePadding() else it }.verticalScroll(rememberScrollState())) {
            body()
            Gap(16)
        }
    }
}

@Composable
fun AppMark(size: Int = 64) {
    val ctx = LocalContext.current
    val icon = remember { (ctx.packageManager.getApplicationIcon(ctx.applicationInfo) as Drawable).toBitmap(size * 3, size * 3).asImageBitmap() }
    Image(icon, contentDescription = null, modifier = Modifier.size(size.dp).clip(CircleShape))
}

@Composable
private fun Mark() {
    AppMark()
    Icon(appName, contentDescription = "Zikaron", tint = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(top = 14.dp, bottom = 36.dp).size(80.dp, 19.dp))
}

@Composable
fun GateScreen(host: Host, act: MainActivity) {
    val ui = host.ui
    CompositionLocalProviderDoor {
        when (ui.card) {
            "passcode", "reseal" -> Passcode(host, act)
            "reset" -> Reset(host)
            "damaged" -> Damaged(host)
            else -> when (ui.gate.page) {
                "file" -> ByFile(host, act)
                "backup" -> ByBackup(host, act, DOOR) { ui.gate.leaf("file".takeIf { ui.card == "keyfile" }.orEmpty()) }
                "newpin" -> BackupPin(host)
                else -> Recover(host, act)
            }
        }
    }
    if (ui.sheet == "replace") Replace(host)
    if (ui.sheet == "aside") Aside(host)
}

@Composable
private fun CompositionLocalProviderDoor(content: @Composable () -> Unit) = androidx.compose.runtime.CompositionLocalProvider(LocalInset provides 16, content = content)

private fun pinSaid(f: Trouble?): String = when {
    f == null -> ""
    f.code == "PIN_WRONG" -> Words.fill("PinWrongLeft", f.tail)
    else -> f.human
}

@Composable
private fun Passcode(host: Host, act: MainActivity) {
    val ui = host.ui
    val g = ui.gate
    val busy = ui.busy(DOOR)
    val reseal = ui.card == "reseal"
    val bio = ui.bioOn && !reseal
    val f = ui.troubles[DOOR]
    fun send(pin: String) {
        g.pin = ""
        g.info = ""
        host.act(if (reseal) "Reseal" else "Unlock", "pin" to pin, face = DOOR) { got ->
            val code = got.obj("fault")?.optString("code")
            if (code != null && code != "KDF_BELOW_FLOOR") g.shake++
        }
    }
    fun byFinger() = host.bio.open(act) { got ->
        when (got) {
            is Bio.Opened.Pin -> {
                g.bioSent = true
                send(got.pin)
            }
            is Bio.Opened.Voided -> {
                ui.bioOn = false
                g.info = w("BioChanged")
            }
            is Bio.Opened.Failed -> g.info = got.why
            is Bio.Opened.Cancelled -> g.shake++
        }
    }
    LaunchedEffect(bio) {
        if (bio && !g.bio) {
            g.bio = true
            byFinger()
        }
    }
    Column(Modifier.fillMaxSize().safeDrawingPadding().imePadding().verticalScroll(rememberScrollState()).padding(start = 24.dp, end = 24.dp, top = 72.dp, bottom = 24.dp), horizontalAlignment = Alignment.CenterHorizontally) {
        Mark()
        Text(w("PinGateTitle"), fontSize = 24.sp, lineHeight = 32.sp, textAlign = TextAlign.Center, modifier = Modifier.padding(bottom = 28.dp))
        if (reseal) {
            Bann(w("FaultNextKdfBelowFloor"), w("FaultWhatKdfBelowFloor"), side = 0)
            Gap(24)
        }
        PinField(
            label = w("IdPin"),
            value = g.pin,
            onChange = { v ->
                if (v.isNotEmpty()) {
                    ui.troubles.remove(DOOR)
                    g.info = ""
                }
                if (v.length == PIN_LEN) send(v) else g.pin = v
            },
            enabled = !busy,
            err = if (busy || (reseal && f?.code == "KDF_BELOW_FLOOR")) "" else pinSaid(f),
            help = g.info,
            shake = g.shake,
            autoFocus = !bio,
        )
        Row(Modifier.fillMaxWidth().padding(top = 8.dp), verticalAlignment = Alignment.CenterVertically) {
            if (bio) TextButton(onClick = { byFinger() }, enabled = !busy) {
                Icon(Sym.fingerprint, contentDescription = null, modifier = Modifier.size(20.dp))
                Spacer(Modifier.width(8.dp))
                Text(w("BioUse"))
            }
            Spacer(Modifier.weight(1f))
            TextButton(onClick = {
                g.leaf("")
                g.info = ""
                ui.troubles.remove(DOOR)
                g.recover = true
                host.look()
            }, enabled = !busy) { Text(w("PinForgot")) }
        }
        if (busy) BusyLine(quiet(w("VaultBusy")))
    }
}

@Composable
private fun doorTrouble(ui: Ui): Trouble? = ui.troubles[DOOR]?.takeIf { it.code != "PIN_WRONG" }

private fun leaveRecover(host: Host) {
    val g = host.ui.gate
    g.recover = false
    g.leaf("")
    g.words = emptyWords()
    host.ui.troubles.remove(DOOR)
    host.look()
}

@Composable
private fun Said(text: String) = Text(text, fontSize = 14.sp, lineHeight = 20.sp, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(start = 16.dp, end = 16.dp, top = 8.dp, bottom = 16.dp))

@Composable
private fun RowOfPin(host: Host, label: String, both: (String) -> Unit) {
    val g = host.ui.gate
    val busy = host.ui.busy(DOOR)
    FormCol(20) {
        NewPin(g.first, g.pin, g.pinErr, !busy, g.shake, label, false, { pin, first, err, shook ->
            g.pin = pin
            g.first = first
            g.pinErr = err
            if (shook) g.shake++
        }, both)
    }
}

@Composable
private fun Recover(host: Host, act: MainActivity) {
    val ui = host.ui
    val g = ui.gate
    val dead = ui.card == "dead"
    val busy = ui.busy(DOOR)
    val kind = ui.vault?.text("primaryKind")
    val words = kind == "words"
    val face = ui.vault?.obj("gate")
    if (kind != null && !words) {
        ByFile(host, act, root = true, dead = dead)
        return
    }
    if (words) Secure()
    Page(
        if (dead) w("PinLockedTitle") else w("PinRecoverTitle"),
        if (dead) null else ({ leaveRecover(host) }),
        held = busy,
        foot = {
            FootBar { Second(w("BackupRestoreTitle"), enabled = !busy) { ui.troubles.remove(DOOR); g.leaf("backup") } }
        },
    ) {
        val say = face?.obj("gate")?.text("say") ?: if (dead) w("GateLockedFive") else ""
        if (say.isNotEmpty()) Said(say)
        if (words) {
            Box(Modifier.padding(horizontal = 16.dp)) {
                ImportBoard(g.words, !busy, { act.pasted()?.let { g.words = wordsTyped(emptyWords(), 0, it).first } }) {
                    g.words = it
                    ui.troubles.remove(DOOR)
                }
            }
            if (wordsReady(g.words)) RowOfPin(host, w("WizPinTitle")) { pin ->
                host.act("RecoverWords", "words" to g.words.joinToString(" ") { it.trim() }, "pin" to pin, "again" to pin, face = DOOR)
            }
            if (busy) BusyLine(quiet(w("VaultBusy")))
        }
        Gap(16)
        ErrBox(doorTrouble(ui))
        if (words && !busy) Li(w("PinByFile"), icon = Sym.key, chev = true, onClick = { ui.troubles.remove(DOOR); g.leaf("file") })
    }
}

@Composable
private fun ByFile(host: Host, act: MainActivity, root: Boolean = false, dead: Boolean = false) {
    val ui = host.ui
    val g = ui.gate
    val busy = ui.busy(DOOR)
    Page(
        if (!root) w("PinByFile") else if (dead) w("PinLockedTitle") else w("PinRecoverTitle"),
        if (root && dead) null else ({ if (root) leaveRecover(host) else { ui.troubles.remove(DOOR); g.leaf("") } }),
        held = busy,
        foot = if (!root) null else ({ FootBar { Second(w("BackupRestoreTitle"), enabled = !busy) { ui.troubles.remove(DOOR); g.leaf("backup") } } }),
    ) {
        if (root) ui.vault?.obj("gate")?.obj("gate")?.text("say")?.let { Said(it) }
        FormCol {
            PickField(w("GateDropKeyFile"), g.file?.let { middle(it.name, 28) }.orEmpty(), Sym2.fileOpen, enabled = !busy) { act.pick { p -> if (p != null) { g.file = p; ui.troubles.remove(DOOR) } } }
            Field(w("GateFilePassword"), g.password, { g.password = it; ui.troubles.remove(DOOR) }, enabled = !busy, secret = true)
        }
        val file = g.file
        if (file != null && g.password.isNotEmpty()) RowOfPin(host, w("WizPinTitle")) { pin ->
            host.act("RecoverKeystore", "path" to file.file.path, "password" to g.password, "pin" to pin, "again" to pin, face = DOOR)
        }
        if (busy) BusyLine(quiet(w("VaultBusy")))
        Gap(16)
        ErrBox(doorTrouble(ui))
    }
}

@Composable
fun ByBackup(host: Host, act: MainActivity, face: String, leave: () -> Unit) {
    val ui = host.ui
    val door = face == DOOR
    val g = ui.gate
    val z = ui.wiz
    val file = if (door) g.file else z.file
    val password = if (door) g.password else z.password
    val busy = ui.busy(face)
    Page(w("BackupRestoreTitle"), leave, held = busy, foot = {
        FootBar {
            Main(if (!busy) w("PinRecoverTitle") else if (door) quiet(w("VaultBusy")) else w("Resealing"), enabled = file != null && password.isNotEmpty(), busy = busy, red = !door) {
                val f = file ?: return@Main
                if (door) host.act("PeekBackup", "path" to f.file.path, "password" to password, face = face) { got -> if (got.optBoolean("ok")) ui.lift("replace") }
                else host.act("RestoreBackup", "path" to f.file.path, "password" to password, "how" to "first", face = face) { got ->
                    if (got.optBoolean("ok")) host.endWizard(false)
                }
            }
        }
    }) {
        FormCol {
            PickField(w("DataBackupFile"), file?.let { middle(it.name, 34, 12) }.orEmpty(), Sym2.fileOpen, enabled = !busy) {
                act.pick { p ->
                    if (p == null) return@pick
                    ui.troubles.remove(face)
                    if (door) g.file = p else z.file = p
                }
            }
            Field(w("BackupPasswordPlain"), password, { v ->
                ui.troubles.remove(face)
                if (door) g.password = v else z.password = v
            }, enabled = !busy, secret = true)
        }
        Gap(16)
        if (!door && host.ui.kept) {
            Bann(w("OriginalsShutAfter"))
            Gap(16)
        }
        ErrBox(ui.troubles[face])
    }
}

@Composable
private fun Replace(host: Host) {
    val ui = host.ui
    Sheet({ ui.drop() }, w("BackupConfirmTitle"), keys = {
        Leave(w("CfBack")) { ui.drop() }
        Main(w("DoReplace"), red = true) {
            ui.drop()
            ui.gate.page = "newpin"
        }
    }) {
        KvRow(w("BackupConfirmFile"), ui.gate.file?.name.orEmpty(), stack = true)
        KvRow(w("DataContent"), ui.vault?.obj("backupPeek")?.optString("said").orEmpty(), stack = true)
        if (ui.kept) Text(w("OriginalsShutAfter"), fontSize = 14.sp, lineHeight = 20.sp, color = MaterialTheme.colorScheme.error, modifier = Modifier.padding(horizontal = 24.dp, vertical = 8.dp))
    }
}

@Composable
private fun BackupPin(host: Host) {
    val ui = host.ui
    val g = ui.gate
    val busy = ui.busy(DOOR)
    Page(w("BackupNewPin"), { g.pin = ""; g.first = ""; g.pinErr = ""; g.page = "backup" }, held = busy) {
        FormCol {
            NewPin(g.first, g.pin, g.pinErr, !busy, g.shake, w("IdPin"), true, { pin, first, err, shook ->
                g.pin = pin
                g.first = first
                g.pinErr = err
                if (shook) g.shake++
            }) { pin ->
                val f = g.file ?: return@NewPin
                host.act("RestoreBackup", "path" to f.file.path, "password" to g.password, "how" to "locked", "pin" to pin, "again" to pin, face = DOOR) { got ->
                    if (!got.optBoolean("ok")) g.page = "backup"
                }
            }
        }
        if (busy) BusyLine(w("Resealing"))
    }
}

@Composable
private fun Reset(host: Host) {
    val ui = host.ui
    val busy = ui.busy(DOOR)
    Column(Modifier.fillMaxSize().safeDrawingPadding().verticalScroll(rememberScrollState()).padding(start = 24.dp, end = 24.dp, top = 72.dp, bottom = 24.dp), horizontalAlignment = Alignment.CenterHorizontally) {
        Mark()
        Text(w("PinLockedTitle"), fontSize = 24.sp, lineHeight = 32.sp, modifier = Modifier.padding(bottom = 12.dp))
        Text(w("PinEmptySay"), fontSize = 14.sp, lineHeight = 20.sp, textAlign = TextAlign.Center, color = MaterialTheme.colorScheme.onSurfaceVariant)
        doorTrouble(ui)?.let {
            Gap(24)
            ErrBox(it, side = 0)
        }
        Gap(32)
        Button(onClick = { host.act("ResetEmptyKeybox", face = DOOR) }, enabled = !busy, modifier = Modifier.fillMaxWidth().height(56.dp)) { Text(w("PinDoReset"), fontSize = 16.sp) }
    }
}

@Composable
private fun Damaged(host: Host) {
    val ui = host.ui
    Page(w("VaultDamagedTitle"), null, foot = { FootBar { Main(w("GateAside"), enabled = !ui.busy(DOOR)) { host.asidePlan() } } }) {
        Gap(8)
        val f = ui.vault?.obj("damaged")?.let(::troubleOf)
        ErrBox(f?.copy(next = w("VaultDamagedNext")))
        val plan = ui.gate.aside
        if (plan != null && !plan.optBoolean("ok")) {
            Gap(8)
            ErrBox(plan.obj("fault")?.let(::troubleOf))
        }
    }
}

@Composable
private fun Aside(host: Host) {
    val ui = host.ui
    val busy = ui.busy(DOOR)
    fun leave() {
        ui.troubles.remove(DOOR)
        ui.drop()
    }
    Sheet({ leave() }, w("GateAside"), lock = busy, keys = {
        Leave(w("CfBack"), enabled = !busy) { leave() }
        Main(w("GateAsideGo"), busy = busy, red = true) { host.act("SetMachineAside", face = DOOR) { got -> if (got.optBoolean("ok")) ui.drop() } }
    }) {
        KvRow(w("GateAsideMoves"), w("PrivateStorage"), stack = true)
        KvRow(w("GateAsideBack"), w("GateAsideBackSay"), stack = true)
        ui.troubles[DOOR]?.let {
            Gap(8)
            ErrBox(it)
        }
    }
}
