package com.kaptonia.zikaron.app

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Switch
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp

private val IDLE = listOf(1, 5, 15, 30, 60)

private const val CHANGE = "pinchange"

@Composable
fun SecurityPage(host: Host, act: MainActivity) {
    val ui = host.ui
    val v = ui.vault
    val can = remember(ui.bioOn, ui.dialog) { host.bio.can() }
    val on = v?.optBoolean("autoLock") == true
    val secs = v?.optInt("autoLockSecs") ?: 0
    val busy = ui.busy("lock")
    Shell(w("Security")) {
        item {
            Li(w("ChangePinTitle"), icon = Sym2.lockReset, chev = true, onClick = { ui.pc.clear(); ui.troubles.remove(CHANGE); host.go(Place(CHANGE)) })
            if (can == Bio.Can.Yes || ui.bioOn) Tog(w("BioTitle"), ui.bioOn, icon = Sym.fingerprint) { want ->
                if (want) {
                    ui.pc.clear()
                    ui.ask("bio")
                } else {
                    host.bio.void()
                    ui.bioOn = false
                    ui.say(w("BioOffSaid"))
                }
            } else Li(w("BioTitle"), if (can == Bio.Can.NoneEnrolled) w("BioNoneEnrolled") else w("BioNoStrong"), icon = Sym.fingerprint, enabled = false, tr = { Switch(checked = false, enabled = false, onCheckedChange = null) })
            Tog(w("IdAutoLock"), on, icon = Sym2.lockClock, enabled = !busy) { want -> host.act("SetAutoLock", "on" to want, "secs" to secs, face = "lock") }
            if (on) Li(w("IdIdleFor"), icon = Sym.timer, enabled = !busy, onClick = { ui.ask("idle") }, tr = { TailText(Words.fill("MinutesN", "${secs / 60}")) })
            ErrBox(ui.troubles["lock"])
        }
    }
}

@Composable
fun IdleDialog(host: Host) {
    val ui = host.ui
    val now = (ui.vault?.optInt("autoLockSecs") ?: 0) / 60
    Tell(w("IdIdleFor"), { ui.dialog = "" }, leave = w("CfBack"), extra = {
        Column {
            for (n in IDLE) Rad(Words.fill("MinutesN", "$n"), n == now) {
                ui.dialog = ""
                host.act("SetAutoLock", "on" to true, "secs" to n * 60, face = "lock")
            }
        }
    })
}

@Composable
fun BioDialog(host: Host, act: MainActivity) {
    val ui = host.ui
    val p = ui.pc
    val busy = p.checking
    fun leave() {
        ui.dialog = ""
        p.clear()
    }
    Tell(w("BioTitle"), { if (!busy) leave() }, leave = w("CfBack"), extra = {
        PinField(w("IdPinGate"), p.bio, { typed ->
            p.wrong = ""
            if (typed.length < PIN_LEN) {
                p.bio = typed
                return@PinField
            }
            p.bio = ""
            p.checking = true
            host.checkPin(typed) { got ->
                p.checking = false
                val f = faultOf(got)
                if (f != null) {
                    p.wrong = if (f.code == "PIN_WRONG") Words.fill("PinWrongLeft", f.tail) else f.human
                    p.shake++
                    return@checkPin
                }
                leave()
                host.bio.seal(act, typed) { ok, why ->
                    if (ok) {
                        ui.bioOn = true
                        ui.say(w("BioOnSaid"))
                    } else if (why != null) ui.say(why, bad = true)
                }
            }
        }, enabled = !busy, err = p.wrong, help = if (busy) quiet(w("VaultBusy")) else "", shake = p.shake, autoFocus = true)
    })
}

@Composable
fun PinChangePage(host: Host) {
    val ui = host.ui
    val p = ui.pc
    val busy = p.checking || ui.busy(CHANGE)
    val titles = listOf(w("PinOld"), w("WizPinTitle"), w("PinAgain"))
    fun wrong(at: Int, why: String) {
        p.at = at
        p.wrong = why
        p.typed = ""
        p.shake++
    }
    fun go(v: String) {
        when (p.at) {
            0 -> {
                p.checking = true
                p.typed = ""
                host.checkPin(v) { got ->
                    p.checking = false
                    val f = faultOf(got)
                    if (f != null) wrong(0, if (f.code == "PIN_WRONG") Words.fill("PinWrongLeft", f.tail) else f.human)
                    else {
                        p.old = v
                        p.at = 1
                    }
                }
            }
            1 -> {
                val why = uniffi.zikaron_mobile.pinTrouble(v)
                if (why != null) return wrong(1, w(why))
                p.first = v
                p.typed = ""
                p.at = 2
            }
            else -> {
                if (v != p.first) {
                    p.first = ""
                    return wrong(1, w("FaultWhatPinsDiffer"))
                }
                val (old, new) = p.old to v
                p.typed = ""
                host.act("ChangePin", "old" to old, "pin" to new, "again" to new, face = CHANGE) { got ->
                    if (got.optBoolean("ok")) host.back()
                    else {
                        p.old = ""
                        p.first = ""
                        wrong(0, ui.troubles.take(CHANGE)?.human.orEmpty())
                    }
                }
            }
        }
    }
    Shell(w("ChangePinTitle"), held = busy, foot = {
        FootBar { Main(if (busy) quiet(w("VaultBusy")) else if (p.at == 2) w("ChangePinTitle") else w("WizardNext"), enabled = p.typed.length == PIN_LEN, busy = busy) { go(p.typed) } }
    }) {
        item {
            Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 20.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                for (i in 0 until 3) Box(Modifier.weight(1f).height(4.dp).background(if (i <= p.at) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.secondaryContainer, androidx.compose.foundation.shape.RoundedCornerShape(2.dp)))
            }
            FormCol(0) {
                PinField(titles[p.at], p.typed, { v ->
                    p.wrong = ""
                    p.typed = v
                    if (v.length == PIN_LEN && p.at < 2) go(v)
                }, enabled = !busy, err = p.wrong, help = if (p.at == 1) w("PinRules") else "", shake = p.shake, autoFocus = true)
            }
        }
    }
}
