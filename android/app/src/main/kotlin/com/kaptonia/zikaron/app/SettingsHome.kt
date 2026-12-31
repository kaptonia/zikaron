package com.kaptonia.zikaron.app

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.json.JSONObject

fun meNow(ui: Ui): JSONObject? = ui.vault?.arr("identities")?.objects()?.firstOrNull { it.optBoolean("current") }

private fun kindLine(m: JSONObject, now: Boolean): String = listOfNotNull(m.optString("kind"), w("IdPrimaryTag").takeIf { m.optBoolean("primary") }, w("IdIsCurrent").takeIf { now }).joinToString(" · ")

@Composable
fun SettingsPage(host: Host) {
    val ui = host.ui
    Shell(w("NavSettings"), root = true) {
        item { Banner(host) }
        meNow(ui)?.let { m ->
            item {
                Row(Modifier.fillMaxWidth().clickable { ui.lift("ids") }.padding(start = 16.dp, end = 12.dp, top = 8.dp, bottom = 16.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(16.dp)) {
                    Avatar(56, m.optString("id"))
                    Column(Modifier.weight(1f)) {
                        Text(m.optString("name"), fontSize = 16.sp, lineHeight = 24.sp, fontWeight = FontWeight.Medium, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        Text(kindLine(m, false), fontSize = 14.sp, lineHeight = 20.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
                    }
                    Icon(Sym.chevronRight, contentDescription = null, tint = MaterialTheme.colorScheme.onSurfaceVariant)
                }
            }
        }
        item {
            Li(w("Security"), icon = Sym.fingerprint, chev = true, onClick = { host.go(Place("security")) })
            Li(w("SetLangTime"), icon = Sym.translate, chev = true, onClick = { host.go(Place("lang")) })
            Li(w("SetAppearance"), icon = Sym.palette, chev = true, onClick = { host.go(Place("look")) })
            Li(w("SetChain"), icon = Sym.dns, chev = true, onClick = { host.go(Place("net")) })
            Li(w("SetCadence"), icon = Sym.notifications, chev = true, onClick = { host.go(Place("notify")) })
            Li(w("SetData"), icon = Sym.database, chev = true, onClick = { host.go(Place("data")) })
            Li(w("PageAbout"), icon = Sym.info, chev = true, onClick = { host.go(Place("about")) })
            Li(w("NavLock"), icon = Sym.lock, onClick = { host.act("Lock") })
        }
    }
}

@Composable
private fun Seat(label: String, address: String?) {
    val host = LocalHost.current
    val c = MaterialTheme.colorScheme
    Row(Modifier.fillMaxWidth().let { if (address != null) it.clickable { host.copy(address) } else it }.padding(horizontal = 24.dp, vertical = 6.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
        Column(Modifier.weight(1f)) {
            Text(label, fontSize = 12.sp, lineHeight = 16.sp, color = c.onSurfaceVariant)
            Text(address ?: w("IdSeatEmpty"), fontSize = 12.sp, lineHeight = 18.sp, fontFamily = if (address != null) androidx.compose.ui.text.font.FontFamily.Monospace else null, color = c.onSurface)
        }
        if (address != null) Icon(Sym.contentCopy, contentDescription = w("CopyThis"), tint = c.onSurfaceVariant, modifier = Modifier.size(20.dp))
    }
}

@Composable
fun IdsSheet(host: Host) {
    val ui = host.ui
    val all = ui.vault?.arr("identities")?.objects().orEmpty()
    val now = meNow(ui)?.optString("id").orEmpty()
    var sel by remember { mutableStateOf(now) }
    val busy = ui.busy("ids")
    fun home() {
        ui.drop()
        ui.lists.clear()
        ui.nav.reset()
        host.look()
    }
    Sheet({ ui.drop() }, w("IdSwitchTitle"), lock = busy, keys = {
        Leave(w("CfBack"), enabled = !busy) { ui.drop() }
        Main(w("IdDoSwitchGo"), enabled = sel != now, busy = busy) { host.act("SwitchIdentity", "id" to sel, face = "ids") { got -> if (got.optBoolean("ok")) home() } }
    }) {
        Seg(listOf("author" to w("IdSeatAuthor"), "grantee" to w("IdSeatGrantee")), ui.role, enabled = !busy) { to -> host.act("SwitchRole", "to" to to, face = "ids") { got -> if (got.optBoolean("ok")) home() } }
        ui.troubles["ids"]?.let {
            ErrBox(it)
            Gap(8)
        }
        for (m in all) {
            val id = m.optString("id")
            val on = id == sel
            Li(m.optString("name"), kindLine(m, id == now), enabled = !busy, onClick = { sel = id }, lead = { Avatar(40, id) }, tr = { RadioButton(selected = on, onClick = null) })
            if (on) Column(Modifier.padding(start = 40.dp, bottom = 8.dp)) {
                Seat(w("IdSeatRowAuthor"), m.text("authorRoot"))
                Seat(w("IdSeatRowGrantee"), m.text("granteeRoot"))
            }
        }
        Gap(8)
        fun open(p: String) {
            ui.drop()
            host.go(Place(p))
        }
        if (ui.role != "grantee") Li(w("PagePersona"), icon = Sym2.badge, chev = true, enabled = !busy, onClick = { ui.face.tab = "0"; open("identity") })
        Li(w("SetKeys"), icon = Sym.key, chev = true, enabled = !busy, onClick = { open("keys") })
    }
}
