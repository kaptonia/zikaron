package com.kaptonia.zikaron.app

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.blur
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

private val CELL = RoundedCornerShape(12.dp)

@Composable
private fun Board(title: String, open: Boolean, toggle: (() -> Unit)?, paste: (() -> Unit)? = null, grid: @Composable () -> Unit) {
    Column(Modifier.fillMaxWidth().clip(RoundedCornerShape(22.dp)).background(MaterialTheme.colorScheme.surfaceContainer).padding(start = 10.dp, end = 10.dp, top = 6.dp, bottom = 12.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth().height(48.dp).padding(start = 8.dp)) {
            Text(title, fontSize = 14.sp, lineHeight = 20.sp, fontWeight = FontWeight.Medium, color = MaterialTheme.colorScheme.onSurface, modifier = Modifier.weight(1f))
            if (paste != null) IconButton(onClick = paste) { Icon(Sym.contentPaste, contentDescription = w("MenuPaste"), tint = MaterialTheme.colorScheme.onSurfaceVariant) }
            if (toggle != null) IconButton(onClick = toggle) { EyeIcon(open) }
        }
        grid()
    }
}

@Composable
private fun Grid(cell: @Composable RowScope.(Int) -> Unit) {
    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        for (row in 0 until 6) {
            Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                for (col in 0 until 2) cell(row * 2 + col)
            }
        }
    }
}

@Composable
private fun Num(i: Int, tint: Color = MaterialTheme.colorScheme.onSurfaceVariant) =
    Text("${i + 1}", fontSize = 12.sp, lineHeight = 16.sp, color = tint, textAlign = TextAlign.End, modifier = Modifier.width(18.dp))

private val WORD = TextStyle(fontFamily = FontFamily.Monospace, fontSize = 16.sp, lineHeight = 20.sp, fontWeight = FontWeight.Medium)

@Composable
private fun RowScope.Cell(modifier: Modifier = Modifier, content: @Composable RowScope.() -> Unit) {
    Row(Modifier.weight(1f).height(44.dp).clip(CELL).then(modifier).padding(horizontal = 14.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp), content = content)
}

@Composable
fun WordBoard(words: List<String>, open: Boolean, onShow: () -> Unit, onHide: () -> Unit) {
    val shown = open && words.size == 12
    Board(w("IdTabWords"), shown, onHide.takeIf { shown }) {
        Box {
            Box(if (shown) Modifier else Modifier.blur(7.dp)) {
                Grid { i ->
                    Cell(Modifier.background(MaterialTheme.colorScheme.background)) {
                        Num(i)
                        if (shown) Text(words[i], style = WORD, color = MaterialTheme.colorScheme.onSurface, maxLines = 1, overflow = TextOverflow.Clip)
                        else Text("••••••", fontSize = 15.sp, letterSpacing = 2.sp, color = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.7f))
                    }
                }
            }
            if (!shown) Box(Modifier.matchParentSize().clip(RoundedCornerShape(14.dp)).background(MaterialTheme.colorScheme.surfaceContainer.copy(alpha = 0.55f)), contentAlignment = Alignment.Center) {
                FilledTonalButton(onClick = onShow) {
                    Icon(Sym.visibility, contentDescription = null)
                    Spacer(Modifier.width(8.dp))
                    Text(w("IdShowNewWords"))
                }
            }
        }
    }
}

@Composable
private fun RowScope.InputCell(i: Int, value: String, plain: Boolean, enabled: Boolean, bad: Boolean, focus: FocusRequester, last: Boolean, onFocus: (Boolean) -> Unit, onNext: () -> Unit, onChange: (String) -> Unit) {
    val c = MaterialTheme.colorScheme
    var focused by remember { mutableStateOf(false) }
    val keyboard = LocalSoftwareKeyboardController.current
    val edge = when {
        bad -> Modifier.border(2.dp, c.error, CELL)
        focused -> Modifier.border(2.dp, c.primary, CELL)
        else -> Modifier.border(1.dp, c.outline, CELL)
    }
    Cell(Modifier.background(c.background).then(edge)) {
        Num(i, if (bad) c.error else if (focused) c.primary else c.onSurfaceVariant)
        BasicTextField(
            value = value,
            onValueChange = { Touch.hit(); onChange(it) },
            enabled = enabled,
            singleLine = true,
            textStyle = WORD.copy(color = c.onSurface),
            cursorBrush = SolidColor(c.primary),
            visualTransformation = if (plain) VisualTransformation.None else PasswordVisualTransformation(),
            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password, autoCorrectEnabled = false, imeAction = if (last) ImeAction.Done else ImeAction.Next),
            keyboardActions = KeyboardActions(onNext = { onNext() }, onDone = { keyboard?.hide() }),
            modifier = Modifier.weight(1f).focusRequester(focus).onFocusChanged { f -> focused = f.isFocused; onFocus(f.isFocused) },
        )
    }
}

@Composable
private fun RowScope.MutedCell(i: Int) {
    val line = MaterialTheme.colorScheme.outlineVariant.copy(alpha = 0.8f)
    Cell(Modifier.drawBehind {
        drawRoundRect(color = line, cornerRadius = CornerRadius(12.dp.toPx()), style = Stroke(width = 1.dp.toPx(), pathEffect = PathEffect.dashPathEffect(floatArrayOf(4.dp.toPx(), 3.dp.toPx()))))
    }) {
        Num(i, MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.55f))
    }
}

@Composable
fun CheckBoard(picks: List<Int>, answers: List<String>, enabled: Boolean, onChange: (Int, String) -> Unit) {
    var plain by remember { mutableStateOf(false) }
    val focus = remember { List(12) { FocusRequester() } }
    var moveTo by remember { mutableStateOf<Int?>(null) }
    LaunchedEffect(moveTo) {
        moveTo?.let { runCatching { focus[it].requestFocus() } }
        moveTo = null
    }
    Board(w("WordsCheckTitle"), plain, { plain = !plain }) {
        Grid { i ->
            val k = picks.indexOf(i)
            if (k < 0) MutedCell(i)
            else InputCell(i, answers.getOrElse(k) { "" }, plain, enabled, false, focus[i], k == picks.size - 1, {}, { picks.getOrNull(k + 1)?.let { moveTo = it } }) { typed ->
                onChange(k, typed.filter { ch -> !ch.isWhitespace() }.lowercase())
            }
        }
    }
}

fun strangeAt(words: List<String>): List<Int> = uniffi.zikaron_mobile.wrongCells(words).withIndex().filter { it.value }.map { it.index + 1 }

fun wordsReady(words: List<String>): Boolean = words.all { it.isNotBlank() } && strangeAt(words).isEmpty()

@Composable
fun ImportBoard(words: List<String>, enabled: Boolean, onPaste: () -> Unit, onChange: (List<String>) -> Unit) {
    var plain by remember { mutableStateOf(false) }
    val marked = remember(words) { uniffi.zikaron_mobile.wrongCells(words) }
    val focus = remember { List(12) { FocusRequester() } }
    var moveTo by remember { mutableStateOf<Int?>(null) }
    var left by remember { mutableStateOf<Int?>(null) }
    LaunchedEffect(moveTo) {
        moveTo?.let { runCatching { focus[it].requestFocus() } }
        moveTo = null
    }
    Board(w("IdTabWords"), plain, { plain = !plain }, onPaste.takeIf { enabled }) {
        Grid { i ->
            InputCell(i, words[i], plain, enabled, marked.getOrElse(i) { false }, focus[i], i == 11, { f -> if (f && moveTo == null && left == i) left = null }, { left = i; moveTo = i + 1 }) { typed ->
                val late = left == i && i < 11 && words[i].isNotEmpty() && typed.length > words[i].length && typed.startsWith(words[i]) && !typed.contains(' ')
                val (next, go) = if (late) wordsTyped(words, i + 1, words[i + 1] + typed.substring(words[i].length)).let { (n, g) -> n.toMutableList().also { it[i] = words[i] } to (g ?: (i + 1)) } else wordsTyped(words, i, typed)
                onChange(next)
                left = if (go != null && go != i) i else null
                if (go != null && go != i) moveTo = go
            }
        }
    }
    val strange = remember(words) { strangeAt(words) }
    if (strange.isNotEmpty()) Text(Words.fill("WordsNotListed", strange.joinToString(w("ListJoin"))), fontSize = 14.sp, lineHeight = 20.sp, color = MaterialTheme.colorScheme.error, modifier = Modifier.padding(horizontal = 16.dp, vertical = 8.dp))
}
