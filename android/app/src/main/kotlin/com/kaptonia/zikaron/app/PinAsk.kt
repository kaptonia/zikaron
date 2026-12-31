package com.kaptonia.zikaron.app

import androidx.compose.foundation.layout.Column
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.unit.sp
import org.json.JSONObject

fun Host.askPin(title: String, sub: String = "", go: (String, (JSONObject) -> Unit) -> Unit) {
    ui.pinAsk = PinAsk(title, sub, go)
}

fun Host.actPin(title: String, sub: String, name: String, vararg cells: Pair<String, Any?>, face: String, done: (JSONObject) -> Unit = {}) = askPin(title, sub) { pin, over ->
    act(name, *cells, "pin" to pin, face = face) { got ->
        if (faultOf(got)?.code == "PIN_WRONG") ui.troubles.remove(face)
        over(got)
        done(got)
    }
}

@Composable
fun PinAskDialog(host: Host) {
    val ui = host.ui
    val ask = ui.pinAsk ?: return
    var pin by remember(ask) { mutableStateOf("") }
    var wrong by remember(ask) { mutableStateOf("") }
    var shake by remember(ask) { mutableIntStateOf(0) }
    var busy by remember(ask) { mutableStateOf(false) }
    Tell(ask.title, { if (!busy) ui.pinAsk = null }, leave = w("CfBack")) {
        Column {
            if (ask.sub.isNotEmpty()) {
                Text(ask.sub, fontSize = 14.sp, lineHeight = 20.sp)
                Gap(12)
            }
            PinField(w("IdPinGate"), pin, { typed ->
                wrong = ""
                if (typed.length < PIN_LEN) {
                    pin = typed
                    return@PinField
                }
                pin = ""
                busy = true
                ask.go(typed) { got ->
                    busy = false
                    val f = faultOf(got)
                    if (f?.code == "PIN_WRONG") {
                        wrong = Words.fill("PinWrongLeft", f.tail)
                        shake++
                    } else if (ui.pinAsk === ask) ui.pinAsk = null
                }
            }, enabled = !busy, err = wrong, help = if (busy) quiet(w("VaultBusy")) else "", shake = shake, autoFocus = true)
        }
    }
}
