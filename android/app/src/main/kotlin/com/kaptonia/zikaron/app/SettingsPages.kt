package com.kaptonia.zikaron.app

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.json.JSONObject

const val LANG = "lang"

const val EVERY = "every"

const val WATCH = "watch"

private fun set(ui: Ui): JSONObject? = ui.snap("settings")?.obj("shown")

private fun more(ui: Ui): JSONObject? = ui.snap("settings")?.obj("more")

@Composable
private fun Refused(host: Host, face: String) {
    val f = host.ui.troubles[face]
    val taken = f?.code == "READ_ONLY"
    ErrBox(f, key = if (taken) w("SetTakeWriter") else null) { host.act("TakeWriter") { host.ui.troubles.remove(face) } }
}

@Composable
fun LangPage(host: Host) {
    val ui = host.ui
    val s = set(ui)?.obj("language")
    val zones = more(ui)?.arr("zones")?.objects().orEmpty()
    Shell(w("SetLangTime")) {
        item {
            Refused(host, LANG)
            Sh(w("Language"))
            for (l in s?.arr("choices")?.objects().orEmpty()) RadEnd(l.optString("said"), l.optBoolean("on")) { host.act("SetLang", "lang" to l.optString("name"), face = LANG) }
            Sh(w("SetZoneTitle"))
            for (z in zones.sortedBy { it.optString("name") != "system" }) RadEnd(z.optString("said"), z.optBoolean("on")) { host.act("SetZone", "zone" to z.optString("name"), face = LANG) }
            s?.text("zoneSaid")?.takeIf { it.isNotEmpty() }?.let { Text(it, fontSize = 14.sp, lineHeight = 20.sp, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(horizontal = 16.dp, vertical = 4.dp)) }
        }
    }
}

@Composable
fun LookPage(host: Host) = Shell(w("SetAppearance")) {
    item {
        Refused(host, LANG)
        for (a in more(host.ui)?.arr("appearance")?.objects().orEmpty()) RadEnd(a.optString("said"), a.optBoolean("on")) { host.act("SetAppearance", "appearance" to a.optString("name"), face = LANG) }
    }
}

private fun every(secs: Long): String = if (secs == 0L) w("SetEveryOff") else "$secs " + w("UnitSeconds")

@Composable
fun NotifyPage(host: Host, act: MainActivity) {
    val ui = host.ui
    val s = set(ui)
    val watch = ui.snap("settings")?.obj("watch")
    val on = watch?.optBoolean("on") == true
    val busy = ui.busy(WATCH)
    val all = if (on) watch!!.optBoolean("all") else ui.watchAll
    Shell(w("SetCadence")) {
        item {
            ErrBox(ui.troubles[WATCH])
            for ((review, name) in listOf(false to w("PageAudit"), true to w("SetReview"))) {
                val secs = s?.optLong(if (review) "reviewEvery" else "auditEvery") ?: 0
                Li(name, chev = true, tr = { TailText(every(secs)) }, onClick = {
                    ui.own.label = if (secs == 0L) "" else "$secs"
                    ui.troubles.remove(EVERY)
                    ui.ask("every", if (review) "review" else "audit")
                })
            }
            Gap(8)
            Li(w("NotifySystem"), if (Watch.allowed(act)) w("On") else w("Off"), onClick = { act.notifySettings() }, tr = { Icon(Sym.openInNew, contentDescription = null, tint = MaterialTheme.colorScheme.onSurfaceVariant) })
            if (busy) Li(w("WatchTitle"), w("WatchSay"), swrap = true, tr = { Spin(24) })
            else Tog(w("WatchTitle"), on, s = w("WatchSay")) { want -> if (want) host.watchOn(act) else host.watchOff() }
            Sh(w("WatchKinds"))
            RadEnd(w("WatchAct"), !all) { host.watchKind(false) }
            RadEnd(w("WatchAll"), all) { host.watchKind(true) }
        }
    }
}

@Composable
fun EveryDialog(host: Host) {
    val ui = host.ui
    val o = ui.own
    val review = ui.dialogArg == "review"
    val whole = o.label.isEmpty() || o.label.toLongOrNull() != null
    fun leave() {
        ui.dialog = ""
        ui.troubles.remove(EVERY)
    }
    Tell(if (review) w("SetReview") else w("PageAudit"), { leave() }, leave = w("CfBack"), go = if (review) w("DoSetReviewEvery") else w("DoSetAuditEvery"), can = whole, onGo = {
        if (!whole) return@Tell
        val secs = o.label.toLongOrNull() ?: 0L
        val done: (JSONObject) -> Unit = { got -> if (got.optBoolean("ok")) leave() }
        if (review) host.act("SetReviewEvery", "secs" to "$secs", face = EVERY, done = done) else host.act("SetAuditEvery", "secs" to secs, face = EVERY, done = done)
    }) { Field(w("EverySecs"), o.label, { o.label = it.trim(); ui.troubles.remove(EVERY) }, digits = true, err = if (!whole) w("U3EveryMustBeNumber") else ui.troubles[EVERY]?.human) }
}

fun Host.watchKind(all: Boolean) {
    keepWatchAll(all)
    run { e -> if (Watch.on(app)) e.watchKind(all) }
}

fun Host.watchOn(act: MainActivity) {
    ui.troubles.remove(WATCH)
    act.askNotify { ok ->
        if (!ok) return@askNotify ui.say(w("NotifyDenied"), key = w("CheckGoSettings"), bad = true) { act.notifySettings() }
        ui.working[WATCH] = true
        run { e ->
            val why = Watch.turnOn(act.applicationContext, e)
            if (why == null && ui.watchAll) e.watchKind(true)
            main.post {
                ui.working.remove(WATCH)
                if (why != null) fail(WATCH, Trouble("", w("WatchBad"), w("WatchBadNext"), why, ""))
            }
        }
    }
}

fun Host.watchOff() = run { e -> Watch.turnOff(activity?.applicationContext ?: return@run, e) }
