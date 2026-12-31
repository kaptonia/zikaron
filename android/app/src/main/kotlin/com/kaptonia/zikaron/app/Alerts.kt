package com.kaptonia.zikaron.app

import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import org.json.JSONObject

private fun alertIcon(kind: String) = when (kind) {
    "broken", "gap", "odd" -> Sym.error
    "lag" -> Sym2.syncProblem
    "turning", "handed" -> Sym.key
    "rerooting" -> Sym2.moveUp
    "wait" -> Sym.schedule
    "off", "node" -> Sym.cloudOff
    "due" -> Sym2.event
    "revoked" -> Sym.block
    else -> Sym.info
}

private fun alertGo(host: Host, r: JSONObject): (() -> Unit)? = when (r.optString("go")) {
    "queue" -> if (r.optBoolean("sends")) ({ host.sendAll() }) else ({ host.ui.lists.tab = "queue"; host.ui.nav.open("works"); host.look() })
    "open" -> ({ host.ui.lists.kind = "open"; host.go(Place("ledger")) })
    "check" -> ({ host.go(Place("check")) })
    "restore" -> ({ host.go(Place("restore")) })
    "rotate" -> ({ host.rotatePage() })
    "reroot" -> ({ host.go(Place("reroot")) })
    "net" -> ({ host.go(Place("net")) })
    "grants" -> ({ host.tab("grants") })
    "held" -> r.text("grant").orEmpty().let { id -> if (id.isEmpty()) ({ host.tab("held") }) else ({ host.go(Place("heldone", id)) }) }
    else -> null
}

@Composable
fun NoticesPage(host: Host) {
    val p = host.ui.snap("alerts")?.obj("phone")
    Shell(w("NavAlertsView"), refresh = { host.refreshAll() }) {
        val rows = p?.arr("rows")?.objects()
        when {
            rows == null -> item { LoadingBox() }
            rows.isEmpty() -> item { EmptyBox(w("AlertsNone"), Sym.checkCircle) }
            else -> items(rows) { r ->
                val go = alertGo(host, r)
                val sends = r.optBoolean("sends")
                Li(r.optString("title"), r.optString("said"), icon = alertIcon(r.optString("kind")), red = r.optBoolean("bad"), swrap = true, onClick = go, chev = go != null && !sends, tr = if (!sends) null else ({
                    Text(w("U3SendAll"), fontSize = 14.sp, lineHeight = 20.sp, fontWeight = FontWeight.Medium, color = MaterialTheme.colorScheme.primary, modifier = Modifier.padding(start = 8.dp))
                }))
            }
        }
        p?.text("raw")?.let { raw -> item { Gap(8); FoldRow(w("SetEvidence")) { KvRow(w("U3NoEstimateWhy"), raw, stack = true, mono = true) } } }
    }
}
