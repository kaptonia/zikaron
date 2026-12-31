package com.kaptonia.zikaron.app

import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable

@Composable
fun NewKeysPage(host: Host) {
    val ui = host.ui
    val f = ui.fresh
    val busy = ui.busy(KEYS)
    FreshWordsPage(host, w("IdNewTitle"), KEYS, go = w("IdDoConfirm"), busy = busy, extra = {
        Column {
            FormCol(16) { Field(optional(w("IdLabel")), f.label, { f.label = it.take(40); ui.troubles.remove(KEYS) }, enabled = !busy) }
            Sh(w("SetChain"))
            for (n in ui.shown("wizard").arr("networks").objects()) if (n.optString("name") != "sepolia") Rad(n.optString("said"), f.network == n.optString("name"), enabled = !busy && f.network != "sepolia") { f.network = n.optString("name") }
            Tog(w("ChainTagTest"), f.network == "sepolia", enabled = !busy) { f.network = if (it) "sepolia" else "mainnet" }
        }
    }, leave = { host.back() }) { answers ->
        val net = f.network
        host.act("ConfirmIdentity", "answers" to answers, "label" to f.label.trim(), "network" to net, face = KEYS) { got ->
            if (!got.optBoolean("ok")) return@act
            f.clear()
            host.settled(net)
        }
    }
}

fun Host.settled(network: String) {
    ui.nav.reset()
    ui.nav.open("settings", Place("keys"))
    if (network == "custom") addChain() else look()
}

@Composable
fun ImportKeysPage(host: Host, act: MainActivity) = ImportKey(host, act, leave = { host.back() }) { key ->
    host.settled("")
    if (key) host.storeKey()
}
