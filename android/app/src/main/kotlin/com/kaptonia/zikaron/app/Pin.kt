package com.kaptonia.zikaron.app

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.keyframes
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp

fun pinTyped(typed: String): String = java.text.Normalizer.normalize(typed, java.text.Normalizer.Form.NFKC).filter { it in '0'..'9' || it in 'a'..'z' || it in 'A'..'Z' }.take(PIN_LEN)

@Composable
fun PinField(label: String, value: String, onChange: (String) -> Unit, modifier: Modifier = Modifier, enabled: Boolean = true, err: String = "", help: String = "", shake: Int = 0, focus: FocusRequester = remember { FocusRequester() }, autoFocus: Boolean = false) {
    val x = remember { Animatable(0f) }
    var seen by remember { mutableStateOf(shake) }
    LaunchedEffect(shake) {
        if (shake == seen) return@LaunchedEffect
        seen = shake
        runCatching { focus.requestFocus() }
        x.animateTo(0f, keyframes {
            durationMillis = 400
            listOf(0f, -10f, 9f, -7f, 5f, -2f, 0f).forEachIndexed { i, v -> v at (400 * i / 6) }
        })
    }
    if (autoFocus) LaunchedEffect(enabled) { if (enabled) runCatching { focus.requestFocus() } }
    OutlinedTextField(
        value = value,
        onValueChange = { Touch.hit(); onChange(pinTyped(it)) },
        label = { Text(label) },
        enabled = enabled,
        isError = err.isNotEmpty(),
        singleLine = true,
        visualTransformation = PasswordVisualTransformation(),
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password, autoCorrectEnabled = false),
        supportingText = { Text(err.ifEmpty { help.ifEmpty { " " } }) },
        modifier = modifier.offset(x = x.value.dp).fillMaxWidth().focusRequester(focus),
    )
}

@Composable
fun NewPin(first: String, pin: String, err: String, enabled: Boolean, shake: Int, label: String, auto: Boolean, set: (pin: String, first: String, err: String, shook: Boolean) -> Unit, both: (String) -> Unit) {
    PinField(
        label = if (first.isEmpty()) label else w("PinAgain"),
        value = pin,
        onChange = { v ->
            if (v.length < PIN_LEN) {
                set(v, first, if (v.isEmpty()) err else "", false)
            } else if (first.isEmpty()) {
                val why = uniffi.zikaron_mobile.pinTrouble(v)
                if (why != null) set("", "", w(why), true) else set("", v, "", false)
            } else if (v != first) {
                set("", "", w("FaultWhatPinsDiffer"), true)
            } else {
                set("", "", "", false)
                both(v)
            }
        },
        enabled = enabled,
        err = err,
        help = if (first.isEmpty()) w("PinRules") else "",
        shake = shake,
        autoFocus = auto,
    )
}
