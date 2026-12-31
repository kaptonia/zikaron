package com.kaptonia.zikaron.app

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import org.json.JSONArray

fun Host.freshWords(face: String, then: () -> Unit = {}) = act("NewIdentity", face = face) { got ->
    if (!got.optBoolean("ok")) return@act
    val f = ui.fresh
    f.bare = false
    f.seen = false
    f.shown = emptyList()
    f.answers = List(3) { "" }
    f.page = 1
    then()
}

fun Host.dropFresh() {
    ui.fresh.clear()
    act("DropFresh")
}

fun freshAnswers(ui: Ui): JSONArray {
    val picks = ui.vault?.obj("fresh")?.arr("picks") ?: JSONArray()
    return JSONArray((0 until picks.length()).map { k -> JSONArray(listOf(picks.optInt(k), ui.fresh.answers.getOrElse(k) { "" }.trim())) })
}

@Composable
fun FreshWordsPage(host: Host, title: String, face: String, note: String = "", go: String, busy: Boolean, extra: @Composable () -> Unit = {}, leave: () -> Unit, make: (JSONArray) -> Unit) {
    val ui = host.ui
    val f = ui.fresh
    val check = f.page == 2
    fun back() {
        if (busy) return
        if (check) {
            f.answers = List(3) { "" }
            f.page = 1
        } else ui.ask("dropwords")
    }
    Secure()
    BackHandler { back() }
    Page(title, { back() }, "${f.page} / 2", held = busy, foot = {
        FootBar {
            if (check) {
                Leave(w("WizPrev"), enabled = !busy) { back() }
                Main(if (busy) quiet(w("VaultBusy")) else go, enabled = f.answers.all { it.isNotBlank() }, busy = busy) { make(freshAnswers(ui)) }
            } else Main(w("IdDoCopied"), enabled = f.seen) {
                f.bare = false
                f.page = 2
            }
        }
    }) {
        if (note.isNotEmpty()) {
            Bann(note)
            Gap(8)
        }
        if (!check) {
            Bann(w("WordsAreTheKey"), icon = Sym.warning)
            Gap(12)
            Box(Modifier.padding(horizontal = 16.dp)) { WordBoard(f.shown.ifEmpty { List(12) { "" } }, f.bare && f.shown.isNotEmpty(), { f.bare = true; f.seen = true; host.look() }, { f.bare = false; host.look() }) }
        } else {
            val picks = ui.vault?.obj("fresh")?.arr("picks")?.let { a -> (0 until a.length()).map { a.optInt(it) } }.orEmpty()
            Box(Modifier.padding(horizontal = 16.dp)) {
                CheckBoard(picks, f.answers, !busy) { k, v ->
                    f.answers = f.answers.toMutableList().also { it[k] = v }
                    ui.troubles.remove(face)
                }
            }
            Gap(12)
            ErrBox(ui.troubles[face])
            extra()
        }
    }
    if (ui.dialog == "dropwords") Tell(w("DropWordsTitle"), { ui.dialog = "" }, leave = w("Continue"), go = w("Discard"), red = true, onGo = {
        ui.dialog = ""
        host.dropFresh()
        leave()
    })
}
