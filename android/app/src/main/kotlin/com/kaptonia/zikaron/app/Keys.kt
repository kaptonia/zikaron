package com.kaptonia.zikaron.app

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.json.JSONObject

const val KEYS = "keys"

const val KEYOUT = "keyout"

private fun setKeys(ui: Ui): JSONObject? = ui.snap("settings")?.obj("shown")?.obj("keys")

private fun moreKeys(ui: Ui): JSONObject? = ui.snap("settings")?.obj("more")?.obj("keys")

@Composable
fun KeysPage(host: Host) {
    val ui = host.ui
    val k = setKeys(ui)
    val m = moreKeys(ui)
    val me = meNow(ui)
    val n = ui.vault?.arr("identities")?.length() ?: 0
    val rot = ui.snap("send")?.obj("rotation")
    Shell(w("SetKeys"), refresh = { host.refreshAll() }) {
        if (k == null || m == null || me == null) return@Shell item { LoadingBox() }
        val id = me.optString("id")
        val no = k.optBoolean("unseated")
        val lost = m.optBoolean("lost")
        val off = no || lost
        item {
            Banner(host)
            Column(Modifier.fillMaxWidth().padding(16.dp), horizontalAlignment = Alignment.CenterHorizontally) {
                Box(Modifier.clip(CircleShape).clickable(onClickLabel = w("AvatarChange")) { ui.lift("avatar", id) }) { Avatar(88, id) }
                Text(k.optString("name"), fontSize = 22.sp, lineHeight = 28.sp, textAlign = TextAlign.Center, modifier = Modifier.padding(top = 12.dp))
                Text(listOf(m.optString("seat"), if (k.optBoolean("isPrimary")) w("IdPrimaryTag") else me.optString("kind")).joinToString(" · "), fontSize = 14.sp, lineHeight = 20.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                Row(Modifier.padding(top = 12.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    me.text(if (ui.role == "grantee") "granteeRoot" else "authorRoot")?.takeIf { !no }?.let { a -> FilledTonalButton(onClick = { host.copy(a) }) { Text(w("IdDoCopy")) } }
                    OutlinedButton(onClick = { ui.own.label = me.optString("label"); ui.troubles.remove(KEYS); ui.ask("rename", id) }) { Text(w("IdDoRenameGo")) }
                }
            }
            if (no) Bann(w("SeatTaken")) else if (lost) Bann(w("FaultNextSeatUnseated"), w("IdKeyMissing"), bad = true)
            Broken(host, ui.troubles[KEYS])
            KvRow(w("ChainTagWrite"), m.text("writes") ?: w("SetNetworkNone"))
            KvRow(w("IdBackupState"), k.obj("backup")?.optString("word").orEmpty(), red = m.optBoolean("gone"), stack = false)
            if (!k.optBoolean("isPrimary")) KvRow(w("IdPrimaryTag"), k.optString("primary"))
            Sh(w("BackupConfirmFile"))
            Li(w("IdDoBackupGo"), icon = Sym.iosShare, enabled = !off, chev = true, onClick = { ui.own.blank(); ui.troubles.remove(KEYOUT); host.go(Place("keyout")) })
            val words = k.optBoolean("hasWords")
            Li(w("IdWordsTitle"), if (words) "" else w("IdNoWordsHint"), icon = Sym2.password, enabled = words && !lost, chev = true, swrap = true, onClick = { host.actPin(w("IdWordsTitle"), "", "RevealWords", face = KEYS) { got -> if (got.optBoolean("ok")) { ui.fresh.clear(); host.go(Place("words")) } } })
            Sh(w("IdGroup"))
            if (!no) Li(w("AddressQr"), icon = Sym.qrCode2, chev = true, onClick = { host.go(Place("addressqr")) })
            if (!k.optBoolean("isPrimary")) Li(w("PrimaryTitle"), icon = Sym.star, enabled = !lost, onClick = { ui.troubles.remove(KEYS); ui.lift("primary", id) })
            Li(w("RotTitle"), rot?.text("under")?.let { Words.fill("RotUnderWay", it) }.orEmpty(), icon = Sym.autorenew, enabled = !off, chev = true, onClick = { host.rotatePage() })
            Li(w("SetConsentRow"), icon = Sym2.signature, enabled = !off, chev = true, onClick = { ui.own.blank(); ui.troubles.remove(KEYS); host.go(Place("signin")) })
            Sh(w("IdKindExisting"))
            Li(w("IdSwitchTitle"), icon = Sym.swapHoriz, enabled = n > 1, onClick = { ui.lift("ids") }, tr = { TailText(if (n > 1) Words.fill("CountN", "$n") else w("IdOnlyOne")) })
            Li(w("IdNewTitle"), icon = Sym.personAdd, chev = true, onClick = { ui.troubles.remove(KEYS); host.freshWords(KEYS) { host.go(Place("keysnew")) } })
            Li(w("IdImportTitle"), icon = Sym.download, chev = true, onClick = { ui.wiz.import.clear(); ui.troubles.remove(FACE); host.go(Place("keysin")) })
            Gap(16)
            FoldRow(w("SetEvidence")) { DetailRows(m.arr("details").objects()) }
            Gap(8)
            Li(w("IdDoDeleteGo"), icon = Sym.delete, onClick = {
                if (k.optBoolean("isPrimary")) ui.ask("primarydelete") else host.run { e ->
                    val got = JSONObject(e.deleting(id))
                    host.main.post { ui.own.deleting = got; ui.troubles.remove(KEYS); ui.lift("deleteid", id) }
                }
            })
        }
    }
}

@Composable
fun RenameDialog(host: Host) {
    val ui = host.ui
    val o = ui.own
    fun leave() {
        ui.dialog = ""
        ui.troubles.remove(KEYS)
    }
    Tell(w("IdRenameTitle"), { leave() }, leave = w("CfBack"), go = w("IdDoRenameGo"), onGo = { host.act("NameIdentity", "id" to ui.dialogArg, "label" to o.label.trim(), face = KEYS) { got -> if (got.optBoolean("ok")) leave() } }) {
        Field(w("IdLabel"), o.label, { o.label = it.take(40); ui.troubles.remove(KEYS) }, err = ui.troubles[KEYS]?.let { it.human + it.next })
    }
}

@Composable
fun AvatarSheet(host: Host, act: MainActivity) {
    val ui = host.ui
    val f = host.avatarFile(ui.arg)
    Sheet({ ui.drop() }, w("AvatarWord")) {
        Li(w("FromAlbum"), icon = Sym.photoLibrary, onClick = {
            ui.drop()
            act.pickPhoto { uri ->
                if (uri != null) host.files.later {
                    val ok = runCatching { act.contentResolver.openInputStream(uri)?.use { input -> f.outputStream().use { input.copyTo(it) } } != null }.getOrDefault(false)
                    host.main.post { if (ok) ui.avatars++ else ui.say(w("FileUnread"), w("FileUnreadNext"), bad = true) }
                }
            }
        })
        if (f.isFile) Li(w("AvatarRemove"), icon = Sym.delete, onClick = { f.delete(); ui.avatars++; ui.drop() })
    }
}

@Composable
fun PrimarySheet(host: Host) {
    val ui = host.ui
    val id = ui.arg
    val me = ui.vault?.arr("identities")?.objects()?.firstOrNull { it.optString("id") == id }
    val need = moreKeys(ui)?.arr("needFile")?.texts().orEmpty().any { it == id }
    val busy = ui.busy(KEYS) || ui.vault?.optBoolean("rekeying") == true
    fun leave() {
        ui.troubles.remove(KEYS)
        ui.drop()
    }
    Sheet({ leave() }, w("PrimaryTitle"), lock = busy, keys = {
        Leave(w("CfBack"), enabled = !busy) { leave() }
        if (need) Main(w("IdDoBackupGo")) { leave(); ui.own.blank(); host.go(Place("keyout")) }
        else Main(if (busy) w("Resealing") else w("PrimaryTitle"), busy = busy) { host.actPin(w("PrimaryTitle"), "", "SetPrimary", "id" to id, face = KEYS) { got -> if (got.optBoolean("ok")) ui.drop() } }
    }) {
        ErrBox(ui.troubles[KEYS])
        KvRow(w("PrimaryNew"), me?.optString("name").orEmpty())
        setKeys(ui)?.text("primary")?.let { KvRow(w("PrimaryOld"), Words.fill("PrimaryOldDemoted", it), stack = false) }
        KvRow(w("PrimaryRecovers"), if (setKeys(ui)?.optBoolean("hasWords") == true) w("PrimaryByWords") else w("PrimaryByFile"))
        if (need) Bann(w("PrimaryExportFirst"), icon = Sym.warning)
    }
}

@Composable
fun DeleteIdSheet(host: Host) {
    val ui = host.ui
    val d = ui.own.deleting ?: return
    val id = d.optString("id")
    val f = ui.troubles[KEYS]
    val file = f?.code == "DELETE_UNBACKED"
    fun leave() {
        ui.troubles.remove(KEYS)
        ui.own.deleting = null
        ui.drop()
    }
    Sheet({ leave() }, w("IdDeleteTitle"), lock = ui.busy(KEYS), keys = {
        Leave(w("CfBack")) { leave() }
        if (file) Main(w("IdDoBackupGo")) { leave(); ui.own.blank(); host.go(Place("keyout")) }
        else Main(w("IdDoDeleteGo"), busy = ui.busy(KEYS), red = true) { host.actPin(w("IdDeleteTitle"), "", "DeleteIdentity", "id" to id, face = KEYS) { got ->
            if (!got.optBoolean("ok")) return@actPin
            host.avatarFile(id).delete()
            leave()
            ui.nav.reset()
            host.look()
        } }
    }) {
        ErrBox(f)
        if (f != null) Gap(8)
        KvRow(w("IdGroup"), d.optString("name"))
        d.text("address")?.let { KvRow(w("IdAddress"), shortHex(it), copy = it) }
        KvRow(w("IdDeleteEffect"), d.optString("effect"), stack = false)
        KvRow(w("IdDeleteLedgers"), d.text("ledgers") ?: w("IdDeleteLedgerNone"), stack = true)
        if (moreKeys(ui)?.optBoolean("gone") == true) Bann(w("BackupGoneNext"), setKeys(ui)?.obj("backup")?.optString("word").orEmpty(), bad = true)
    }
}

@Composable
fun PrimaryDeleteDialog(host: Host) {
    val ui = host.ui
    val other = ui.vault?.arr("identities")?.objects()?.firstOrNull { !it.optBoolean("primary") }
    Tell(w("PrimaryNoDeleteTitle"), { ui.dialog = "" }, msg = if (other != null) w("FaultNextPrimaryDelete") else w("PrimaryNoDeleteNew"), leave = w("CfBack"), go = if (other != null) w("PrimaryGoSet") else w("IdNewTitle"), onGo = {
        ui.dialog = ""
        if (other != null) host.act("SwitchIdentity", "id" to other.optString("id"), face = KEYS) else host.freshWords(KEYS) { host.go(Place("keysnew")) }
    })
}

private fun strength(p: String): String = when {
    p.length < 8 -> w("StrengthWeak")
    p.length >= 14 || (p.length >= 10 && listOf<(Char) -> Boolean>({ it in 'a'..'z' }, { it in 'A'..'Z' }, { it in '0'..'9' }, { !it.isLetterOrDigit() }).count { f -> p.any(f) } >= 3) -> w("StrengthStrong")
    listOf<(Char) -> Boolean>({ it in 'a'..'z' }, { it in 'A'..'Z' }, { it in '0'..'9' }, { !it.isLetterOrDigit() }).count { f -> p.any(f) } >= 2 -> w("StrengthFair")
    else -> w("StrengthWeak")
}

@Composable
fun KeyOutPage(host: Host) {
    val ui = host.ui
    val o = ui.own
    val busy = ui.busy(KEYOUT)
    Secure()
    Shell(w("IdDoBackupGo"), held = busy, foot = {
        FootBar { Main(if (busy) w("StageSeal") else w("IdDoBackupGo"), enabled = pwFit(o.password, o.again), busy = busy) {
            host.askPin(w("IdDoBackupGo")) { pin, over ->
                host.room("out") { dir ->
                    host.act("BackupKey", "pin" to pin, "password" to o.password, "again" to o.again, "dir" to dir, face = KEYOUT) { got ->
                        if (faultOf(got)?.code == "PIN_WRONG") ui.troubles.remove(KEYOUT)
                        over(got)
                        if (!got.optBoolean("ok")) return@act host.run { e -> e.done(dir) }
                        o.blank()
                        host.back()
                        host.storeKey()
                    }
                }
            }
        } }
    }) {
        item {
            KvRow(w("IdGroup"), meNow(ui)?.optString("name").orEmpty())
            ErrBox(ui.troubles[KEYOUT])
            FormCol {
                Field(w("KeyFilePassword"), o.password, { o.password = it }, enabled = !busy, secret = true, err = pwShort(o.password, o.again), help = if (o.password.isEmpty()) w("IdPasswordHint") else strength(o.password))
                Field(w("IdPasswordAgain"), o.again, { o.again = it }, enabled = !busy, secret = true, err = pwOther(o.password, o.again), tail = pwTail(o.password, o.again))
            }
        }
    }
}

@Composable
fun WordsPage(host: Host) {
    val ui = host.ui
    val f = ui.fresh
    Secure()
    DisposableEffect(Unit) { onDispose { host.hideWords() } }
    LaunchedEffect(Unit) { f.bare = false }
    Shell(w("IdWordsTitle"), foot = { FootBar { Main(w("IdDoClose")) { host.back() } } }) {
        item {
            Bann(w("WordsAreTheKey"), icon = Sym.warning)
            Gap(12)
            Box(Modifier.padding(horizontal = 16.dp)) { WordBoard(f.shown.ifEmpty { List(12) { "" } }, f.bare && f.shown.isNotEmpty(), { f.bare = true; host.look() }, { f.bare = false; host.look() }) }
        }
    }
}

fun Host.hideWords() {
    ui.fresh.clear()
    act("HideWords")
}

@Composable
fun SignInPage(host: Host, act: MainActivity) {
    val ui = host.ui
    val o = ui.own
    val busy = ui.busy(KEYS)
    val need = listOfNotNull(w("ConsentIdentity").takeIf { o.identity.isBlank() }, w("PsRole").takeIf { o.role.isBlank() })
    val done = o.consent
    fun put(v: String) {
        o.identity = packed(v)
        ui.troubles.remove(KEYS)
    }
    if (done.isNotEmpty()) return Shell(w("ConsentDone"), foot = {
        FootBar {
            Second(w("PhoneShare"), icon = Sym.share) { host.files.later { val f = java.io.File(host.files.fresh(), "consent.txt"); f.writeText(done); host.main.post { host.files.share(f) } } }
            Main(w("WizFinish")) { o.blank(); host.back() }
        }
    }) {
        item {
            Column(Modifier.fillMaxWidth().padding(vertical = 12.dp), horizontalAlignment = Alignment.CenterHorizontally) { QrCode(done, 300, name = w("ConsentText")) }
            KvRow(w("ConsentIdentity"), shortHex(o.identity), copy = o.identity)
            KvRow(w("PsRole"), o.role)
            Long(w("ConsentText"), done)
        }
    }
    Shell(w("SetConsentRow"), held = busy, foot = {
        FootBar(w("ConsentSaid")) { Main(w("ConsentGo"), enabled = need.isEmpty(), busy = busy) { host.actPin(w("ConsentGo"), "", "FaceConsent", "identity" to o.identity, "role" to o.role.trim(), face = KEYS) { got -> got.obj("answer")?.text("consent")?.takeIf { got.optBoolean("ok") }?.let { o.consent = it } } } }
    }) {
        item {
            FormCol {
                Field(w("ConsentIdentity"), o.identity, { put(it) }, enabled = !busy, rows = 2, mono = o.identity.isNotEmpty(), tail = { AddressTail(host, o.identity, "address", ::put) })
                Field(w("PsRole"), o.role, { o.role = it.take(32); ui.troubles.remove(KEYS) }, enabled = !busy)
            }
            Gap(12)
            ErrBox(ui.troubles[KEYS])
            ui.vault?.text("anchor")?.let { Long(w("Address"), it) }
        }
    }
}
