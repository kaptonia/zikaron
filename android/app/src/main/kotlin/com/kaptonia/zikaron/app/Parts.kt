package com.kaptonia.zikaron.app

import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.PointerEventType
import androidx.compose.ui.input.pointer.pointerInput

const val PIN_LEN = 8

object Touch {
    @Volatile
    var hit: () -> Unit = {}
}

fun Modifier.touches(): Modifier = pointerInput(Unit) {
    awaitPointerEventScope {
        while (true) {
            val e = awaitPointerEvent(PointerEventPass.Initial)
            if (e.type == PointerEventType.Press) Touch.hit()
        }
    }
}

fun wordsTyped(words: List<String>, at: Int, typed: String): Pair<List<String>, Int?> {
    val next = words.toMutableList()
    val parts = typed.split(Regex("\\s+")).filter { it.isNotEmpty() }.map { it.lowercase() }
    val ended = typed.isNotEmpty() && typed.last().isWhitespace()
    if (parts.size > 1) {
        val placed = parts.take(12 - at)
        placed.forEachIndexed { k, p -> next[at + k] = p }
        val last = at + placed.size - 1
        return next to minOf(if (ended) last + 1 else last, 11)
    }
    next[at] = parts.firstOrNull() ?: ""
    return next to (if (ended && next[at].isNotEmpty() && at < 11) at + 1 else null)
}

@Composable
fun EyeIcon(shown: Boolean, tint: androidx.compose.ui.graphics.Color = MaterialTheme.colorScheme.onSurfaceVariant) {
    Icon(if (shown) Sym.visibility else Sym.visibilityOff, contentDescription = null, tint = tint)
}

private var secureHeld = 0

@Composable
fun Secure() {
    val ctx = androidx.compose.ui.platform.LocalContext.current
    androidx.compose.runtime.DisposableEffect(Unit) {
        val win = (ctx as? android.app.Activity)?.window
        secureHeld++
        win?.addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE)
        onDispose {
            secureHeld--
            if (secureHeld <= 0) {
                secureHeld = 0
                win?.clearFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE)
            }
        }
    }
}
