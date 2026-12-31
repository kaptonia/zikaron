package com.kaptonia.zikaron.app

import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.PrimaryTabRow
import androidx.compose.material3.RadioButton
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SheetValue
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Switch
import androidx.compose.material3.Tab
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusProperties
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

val LocalHost = staticCompositionLocalOf<Host> { error("no host") }

val LocalInset = staticCompositionLocalOf { 16 }

const val DIM = 0.45f

fun wide(text: String): Int = text.sumOf { c -> (if (c.code > 0x2e7f) 2 else 1).toInt() }

fun middle(name: String, max: Int, tail: Int = 8): String {
    if (wide(name) <= max) return name
    val end = name.takeLast(tail)
    val room = max - 1 - wide(end)
    var used = 0
    val head = name.takeWhile { c -> used += wide(c.toString()); used <= room }
    return head.trimEnd() + "…" + end
}

fun quiet(said: String): String = said.trimEnd('…', '.', ' ')

fun bare(said: String): String = said.trimEnd('。', '.')

@Composable
fun Sh(text: String, act: String? = null, onAct: () -> Unit = {}) {
    val c = MaterialTheme.colorScheme
    Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth().padding(start = LocalInset.current.dp, end = LocalInset.current.dp, top = 24.dp, bottom = 8.dp)) {
        Text(text, fontSize = 14.sp, lineHeight = 20.sp, fontWeight = FontWeight.Medium, color = c.primary, modifier = Modifier.weight(1f))
        if (act != null) Text(act, fontSize = 14.sp, lineHeight = 20.sp, fontWeight = FontWeight.Medium, color = c.primary, modifier = Modifier.clip(RoundedCornerShape(8.dp)).clickable(onClick = onAct).padding(horizontal = 8.dp, vertical = 6.dp))
    }
}

@Composable
fun Li(
    h: String,
    s: String = "",
    icon: ImageVector? = null,
    lead: (@Composable () -> Unit)? = null,
    tr: (@Composable () -> Unit)? = null,
    onClick: (() -> Unit)? = null,
    chev: Boolean = false,
    enabled: Boolean = true,
    red: Boolean = false,
    danger: Boolean = false,
    subRed: Boolean = false,
    wrap: Boolean = false,
    swrap: Boolean = false,
    struck: Boolean = false,
    tall: Boolean = false,
    mid: Boolean = false,
    end: ImageVector? = null,
) {
    val c = MaterialTheme.colorScheme
    val dim = if (enabled) 1f else DIM
    val pad = LocalInset.current.dp
    Row(
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(16.dp),
        modifier = Modifier.fillMaxWidth().let { if (onClick != null) it.clickable(enabled = enabled, onClick = onClick) else it }.heightIn(min = if (tall) 72.dp else 56.dp).padding(horizontal = pad, vertical = 8.dp),
    ) {
        when {
            lead != null -> lead()
            icon != null -> Icon(icon, contentDescription = null, tint = (if (red) c.error else c.onSurfaceVariant).copy(alpha = dim), modifier = Modifier.size(24.dp))
        }
        Column(Modifier.weight(1f)) {
            val ink = if (danger) c.error else if (struck) c.onSurfaceVariant else c.onSurface
            Text(h, fontSize = 16.sp, lineHeight = 24.sp, maxLines = if (wrap) Int.MAX_VALUE else 1, overflow = if (mid) TextOverflow.MiddleEllipsis else TextOverflow.Ellipsis, color = ink.copy(alpha = dim), textDecoration = if (struck) TextDecoration.LineThrough else null)
            if (s.isNotEmpty()) Text(s, fontSize = 14.sp, lineHeight = 20.sp, maxLines = if (wrap || swrap) Int.MAX_VALUE else 1, overflow = TextOverflow.Ellipsis, color = (if (subRed) c.error else c.onSurfaceVariant).copy(alpha = dim))
        }
        if (tr != null) Box(Modifier.widthIn(max = 176.dp)) { tr() }
        if (end != null) Icon(end, contentDescription = null, tint = c.onSurfaceVariant.copy(alpha = dim))
        if (chev) Icon(Sym.chevronRight, contentDescription = null, tint = c.onSurfaceVariant.copy(alpha = dim))
    }
}

@Composable
fun TailText(text: String) = Text(text, fontSize = 14.sp, lineHeight = 20.sp, color = MaterialTheme.colorScheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)

@Composable
fun Tile(kind: ImageVector, content: (@Composable () -> Unit)? = null) {
    Box(Modifier.size(56.dp).clip(RoundedCornerShape(8.dp)).background(MaterialTheme.colorScheme.surfaceContainerHigh), contentAlignment = Alignment.Center) {
        Icon(kind, contentDescription = null, tint = MaterialTheme.colorScheme.onSurfaceVariant)
        content?.invoke()
    }
}

@Composable
fun KvRow(k: String, v: String, copy: String? = null, onClick: (() -> Unit)? = null, icon: ImageVector? = null, sub: String = "", stack: Boolean? = null, red: Boolean = false, mono: Boolean = false, value: (@Composable () -> Unit)? = null) {
    val host = LocalHost.current
    val c = MaterialTheme.colorScheme
    val up = stack ?: (sub.isNotEmpty() || wide(v) > 24 || v.contains('\n'))
    val press = if (copy != null) ({ host.copy(copy) }) else onClick
    val tail = if (copy != null) Sym.contentCopy else icon
    val shown = @Composable { align: TextAlign ->
        if (value != null) value()
        else Text(v, fontSize = if (mono) 13.sp else 14.sp, lineHeight = 20.sp, fontFamily = if (mono) FontFamily.Monospace else null, color = if (red) c.error else c.onSurfaceVariant, textAlign = align)
        if (sub.isNotEmpty()) Text(sub, fontSize = 12.sp, lineHeight = 16.sp, color = c.onSurfaceVariant, textAlign = align, modifier = Modifier.padding(top = 2.dp))
    }
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(16.dp), modifier = Modifier.fillMaxWidth().let { if (press != null) it.clickable(onClick = press) else it }.heightIn(min = 52.dp).padding(horizontal = LocalInset.current.dp, vertical = 8.dp)) {
        if (up) {
            Column(Modifier.weight(1f)) {
                Text(k, fontSize = 16.sp, lineHeight = 24.sp, color = c.onSurface, modifier = Modifier.padding(bottom = 2.dp))
                shown(TextAlign.Start)
            }
        } else {
            Text(k, fontSize = 16.sp, lineHeight = 24.sp, color = c.onSurface)
            Column(Modifier.weight(1f), horizontalAlignment = Alignment.End) { shown(TextAlign.End) }
        }
        if (tail != null) Icon(tail, contentDescription = if (copy != null) w("CopyThis") else null, tint = c.onSurfaceVariant, modifier = Modifier.size(20.dp))
    }
}

@Composable
fun Tog(h: String, on: Boolean, icon: ImageVector? = null, s: String = "", enabled: Boolean = true, flip: (Boolean) -> Unit) {
    Li(h, s, icon = icon, enabled = enabled, swrap = true, onClick = { flip(!on) }, tr = {
        Switch(checked = on, enabled = enabled, onCheckedChange = null, thumbContent = if (on) ({ Icon(Sym.check, contentDescription = null, modifier = Modifier.size(16.dp)) }) else null)
    })
}

@Composable
fun Rad(h: String, on: Boolean, s: String = "", enabled: Boolean = true, struck: Boolean = false, pick: () -> Unit) {
    Li(h, s, enabled = enabled, onClick = pick, swrap = true, struck = struck, lead = { Box(Modifier.size(24.dp), contentAlignment = Alignment.Center) { RadioButton(selected = on, onClick = null, enabled = enabled) } })
}

@Composable
fun RadEnd(h: String, on: Boolean, pick: () -> Unit) = Li(h, onClick = pick, tr = { RadioButton(selected = on, onClick = null) })

@Composable
fun FoldRow(title: String, tail: String = "", start: Boolean = false, sub: String = "", content: @Composable () -> Unit) {
    var open by remember { mutableStateOf(start) }
    Li(title, sub, onClick = { open = !open }, tr = {
        Row(verticalAlignment = Alignment.CenterVertically) {
            if (tail.isNotEmpty()) Box(Modifier.weight(1f, fill = false)) { TailText(tail) }
            Icon(if (open) Sym.expandLess else Sym.expandMore, contentDescription = null, tint = MaterialTheme.colorScheme.onSurfaceVariant)
        }
    })
    if (open) content()
}

@Composable
fun Raw(raw: String) {
    if (raw.isEmpty()) return
    var open by remember(raw) { mutableStateOf(false) }
    Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.padding(top = 4.dp).heightIn(min = 32.dp).clip(RoundedCornerShape(8.dp)).clickable { open = !open }.padding(end = 8.dp)) {
        Text(w("U3RawError"), fontSize = 14.sp, lineHeight = 20.sp, fontWeight = FontWeight.Medium)
        Icon(if (open) Sym.expandLess else Sym.expandMore, contentDescription = null, modifier = Modifier.size(18.dp))
    }
    if (open) Selectable(Modifier.padding(top = 2.dp)) { Text(raw, fontSize = 12.sp, lineHeight = 16.sp, fontFamily = FontFamily.Monospace) }
}

@Composable
fun Bann(text: String, h: String = "", bad: Boolean = false, raw: String = "", icon: ImageVector? = null, key: String? = null, side: Int = LocalInset.current, onKey: () -> Unit = {}) {
    val c = MaterialTheme.colorScheme
    val ink = if (bad) c.onErrorContainer else c.onSurface
    CompositionLocalProvider(LocalContentColor provides ink) {
        Row(Modifier.fillMaxWidth().padding(horizontal = side.dp).background(if (bad) c.errorContainer else c.surfaceContainer, RoundedCornerShape(12.dp)).padding(16.dp), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            Icon(icon ?: if (bad) Sym.error else Sym.info, contentDescription = null, modifier = Modifier.size(20.dp))
            Column(Modifier.weight(1f)) {
                if (h.isNotEmpty()) Text(h, fontSize = 14.sp, lineHeight = 20.sp, fontWeight = FontWeight.Medium)
                if (text.isNotEmpty()) Text(text, fontSize = 14.sp, lineHeight = 20.sp)
                Raw(raw)
                if (key != null) TextButton(onClick = onKey, contentPadding = PaddingValues(horizontal = 12.dp), colors = ButtonDefaults.textButtonColors(contentColor = ink), modifier = Modifier.padding(top = 4.dp).height(32.dp)) { Text(key, fontSize = 13.sp, modifier = Modifier.padding(0.dp)) }
            }
        }
    }
}

@Composable
fun ErrBox(f: Trouble?, side: Int = LocalInset.current, key: String? = null, onKey: () -> Unit = {}) {
    if (f != null) Bann(f.next, f.human, bad = true, raw = f.detail, side = side, key = key, onKey = onKey)
}

@Composable
fun EmptyBox(t: String, icon: ImageVector? = null, s: String = "", key: String? = null, tonal: Boolean = false, onKey: () -> Unit = {}) {
    val c = MaterialTheme.colorScheme
    Column(Modifier.fillMaxWidth().padding(start = 40.dp, end = 40.dp, top = 56.dp, bottom = 32.dp), horizontalAlignment = Alignment.CenterHorizontally) {
        if (icon != null) Icon(icon, contentDescription = null, tint = c.onSurfaceVariant, modifier = Modifier.size(40.dp))
        Text(t, fontSize = 16.sp, lineHeight = 24.sp, textAlign = TextAlign.Center, modifier = Modifier.padding(top = 12.dp))
        if (s.isNotEmpty()) Text(s, fontSize = 14.sp, lineHeight = 20.sp, color = c.onSurfaceVariant, textAlign = TextAlign.Center, modifier = Modifier.padding(top = 4.dp))
        if (key != null) Box(Modifier.padding(top = 16.dp)) { if (tonal) OutlinedButton(onClick = onKey) { Text(key) } else Button(onClick = onKey) { Text(key) } }
    }
}

@Composable
fun LoadingBox(t: String = "") {
    Column(Modifier.fillMaxWidth().padding(32.dp), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Spin(40, 4)
        if (t.isNotEmpty()) Text(t, fontSize = 14.sp, lineHeight = 20.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
    }
}

@Composable
fun BusyLine(t: String) {
    Row(Modifier.fillMaxWidth().padding(top = 20.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp, Alignment.CenterHorizontally)) {
        Spin(18)
        Text(t, fontSize = 14.sp, lineHeight = 20.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
    }
}

@Composable
fun KeySay(text: String, bad: Boolean = false) = Text(text, fontSize = 12.sp, lineHeight = 16.sp, color = if (bad) MaterialTheme.colorScheme.error else MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(horizontal = 4.dp))

@Composable
fun FootBar(say: String = "", content: @Composable RowScope.() -> Unit) {
    Column(Modifier.fillMaxWidth().background(MaterialTheme.colorScheme.background).padding(horizontal = 16.dp, vertical = 12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
        if (say.isNotEmpty()) KeySay(say)
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically, content = content)
    }
}

private val KEY_PAD = PaddingValues(horizontal = 16.dp)

@Composable
private fun KeyWord(text: String) = Text(text, fontSize = 16.sp, lineHeight = 24.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)

@Composable
private fun KeyIcon(icon: ImageVector) {
    Icon(icon, contentDescription = null, modifier = Modifier.size(18.dp))
    Spacer(Modifier.width(8.dp))
}

val LocalKeyHeight = staticCompositionLocalOf { 48 }

@Composable
fun RowScope.Main(text: String, enabled: Boolean = true, busy: Boolean = false, red: Boolean = false, icon: ImageVector? = null, onClick: () -> Unit) {
    val c = MaterialTheme.colorScheme
    val colors = if (red) ButtonDefaults.buttonColors(containerColor = c.error, contentColor = c.onError) else ButtonDefaults.buttonColors()
    Button(onClick = onClick, enabled = enabled && !busy, contentPadding = KEY_PAD, colors = colors, modifier = Modifier.weight(1f).height(LocalKeyHeight.current.dp)) {
        if (busy) {
            CircularProgressIndicator(Modifier.size(18.dp), strokeWidth = 2.dp, color = LocalContentColor.current)
            Spacer(Modifier.width(8.dp))
        } else if (icon != null) KeyIcon(icon)
        KeyWord(text)
    }
}

@Composable
fun RowScope.Second(text: String, enabled: Boolean = true, icon: ImageVector? = null, onClick: () -> Unit) {
    OutlinedButton(onClick = onClick, enabled = enabled, contentPadding = KEY_PAD, modifier = Modifier.weight(1f).height(LocalKeyHeight.current.dp)) {
        if (icon != null) KeyIcon(icon)
        KeyWord(text)
    }
}

@Composable
fun Leave(text: String, enabled: Boolean = true, onClick: () -> Unit) {
    TextButton(onClick = onClick, enabled = enabled, contentPadding = KEY_PAD, modifier = Modifier.height(LocalKeyHeight.current.dp)) { KeyWord(text) }
}

@Composable
fun SmallKey(text: String, enabled: Boolean = true, onClick: () -> Unit) {
    OutlinedButton(onClick = onClick, enabled = enabled, contentPadding = PaddingValues(horizontal = 14.dp), modifier = Modifier.heightIn(min = 32.dp)) { Text(text, fontSize = 13.sp, maxLines = 1) }
}

@Composable
fun ResHead(icon: ImageVector?, t: String, s: String = "", bad: Boolean = false) {
    val c = MaterialTheme.colorScheme
    Column(Modifier.fillMaxWidth().padding(start = 32.dp, end = 32.dp, top = 40.dp, bottom = 24.dp), horizontalAlignment = Alignment.CenterHorizontally) {
        Box(Modifier.size(88.dp).background(if (bad) c.errorContainer else c.secondaryContainer, CircleShape), contentAlignment = Alignment.Center) {
            if (icon == null) Spin(40, 4) else Icon(icon, contentDescription = null, tint = if (bad) c.onErrorContainer else c.onSecondaryContainer, modifier = Modifier.size(44.dp))
        }
        Text(t, fontSize = 24.sp, lineHeight = 32.sp, textAlign = TextAlign.Center, modifier = Modifier.padding(top = 24.dp))
        if (s.isNotEmpty()) Text(s, fontSize = 14.sp, lineHeight = 20.sp, color = c.onSurfaceVariant, textAlign = TextAlign.Center, modifier = Modifier.padding(top = 8.dp))
    }
}

class StepRow(val title: String, val state: String, val sub: String = "")

@Composable
fun Steps(rows: List<StepRow>) {
    val c = MaterialTheme.colorScheme
    Column(Modifier.padding(vertical = 4.dp)) {
        for (r in rows) Row(Modifier.fillMaxWidth().padding(vertical = 10.dp), horizontalArrangement = Arrangement.spacedBy(16.dp)) {
            Box(Modifier.size(24.dp), contentAlignment = Alignment.Center) {
                when (r.state) {
                    "done" -> Icon(Sym.checkCircle, contentDescription = null, tint = c.onSurfaceVariant)
                    "now" -> Spin(20)
                    "at" -> Box(Modifier.size(18.dp).drawBehind { drawCircle(c.primary, style = Stroke(2.dp.toPx()), radius = size.minDimension / 2 - 1.dp.toPx()) })
                    "bad" -> Icon(Sym.error, contentDescription = null, tint = c.error)
                    else -> Box(Modifier.size(18.dp).drawBehind { drawCircle(c.outlineVariant, style = Stroke(2.dp.toPx()), radius = size.minDimension / 2 - 1.dp.toPx()) })
                }
            }
            Column(Modifier.weight(1f)) {
                Text(r.title, fontSize = 16.sp, lineHeight = 24.sp, color = if (r.state == "todo") c.onSurfaceVariant else c.onSurface)
                if (r.sub.isNotEmpty()) Text(r.sub, fontSize = 14.sp, lineHeight = 20.sp, color = if (r.state == "bad") c.error else c.onSurfaceVariant)
            }
        }
    }
}

@Composable
fun Field(
    label: String,
    value: String,
    onChange: (String) -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    err: String? = null,
    help: String = "",
    rows: Int = 1,
    digits: Boolean = false,
    mono: Boolean = false,
    secret: Boolean = false,
    fixed: Boolean = false,
    focus: FocusRequester? = null,
    onDone: (() -> Unit)? = null,
    tail: (@Composable () -> Unit)? = null,
) {
    var shown by remember { mutableStateOf(false) }
    val under = err?.takeIf { it.isNotBlank() } ?: help
    OutlinedTextField(
        value = value,
        onValueChange = { Touch.hit(); onChange(it) },
        label = { Text(label) },
        enabled = enabled,
        isError = err != null,
        singleLine = rows == 1,
        minLines = rows,
        maxLines = if (mono && rows > 1) rows else if (rows == 1) 1 else Int.MAX_VALUE,
        textStyle = TextStyle(fontSize = if (mono) 12.sp else 16.sp, lineHeight = 24.sp, fontFamily = if (mono) FontFamily.Monospace else null),
        visualTransformation = if (secret && !shown) PasswordVisualTransformation() else VisualTransformation.None,
        keyboardOptions = KeyboardOptions(keyboardType = if (secret) KeyboardType.Password else if (digits) KeyboardType.Number else KeyboardType.Text, autoCorrectEnabled = if (secret || mono) false else null, imeAction = if (rows > 1) ImeAction.Default else if (onDone != null) ImeAction.Done else ImeAction.Next),
        keyboardActions = KeyboardActions(onDone = { onDone?.invoke() }),
        trailingIcon = if (tail == null && !(secret && !fixed)) null else ({
            Row(Modifier.focusProperties { canFocus = false }, verticalAlignment = Alignment.CenterVertically) {
                tail?.invoke()
                if (secret && !fixed) IconButton(onClick = { shown = !shown }) { Icon(if (shown) Sym.visibility else Sym.visibilityOff, contentDescription = if (shown) w("PhoneHide") else w("PhoneShow"), tint = MaterialTheme.colorScheme.onSurfaceVariant) }
            }
        }),
        supportingText = if (under.isEmpty()) null else ({ Text(under) }),
        colors = OutlinedTextFieldDefaults.colors(),
        modifier = (focus?.let { modifier.focusRequester(it) } ?: modifier).fillMaxWidth(),
    )
}

@Composable
fun PickField(label: String, value: String, icon: ImageVector, enabled: Boolean = true, hint: String = w("PickNone"), err: String? = null, onClick: () -> Unit) {
    val c = MaterialTheme.colorScheme
    Box {
        OutlinedTextField(
            value = value.ifEmpty { hint },
            onValueChange = {},
            label = { Text(label) },
            readOnly = true,
            enabled = false,
            isError = err != null,
            singleLine = true,
            trailingIcon = { Icon(icon, contentDescription = null) },
            supportingText = err?.takeIf { it.isNotBlank() }?.let { e -> { Text(e, color = c.error) } },
            colors = OutlinedTextFieldDefaults.colors(
                disabledTextColor = (if (value.isEmpty()) c.onSurfaceVariant else c.onSurface).copy(alpha = if (enabled) 1f else DIM),
                disabledBorderColor = if (err != null) c.error else c.outline.copy(alpha = if (enabled) 1f else DIM),
                disabledLabelColor = if (err != null) c.error else c.onSurfaceVariant,
                disabledTrailingIconColor = c.onSurfaceVariant.copy(alpha = if (enabled) 1f else DIM),
            ),
            modifier = Modifier.fillMaxWidth(),
        )
        if (enabled) Box(Modifier.matchParentSize().clip(RoundedCornerShape(4.dp)).semantics { contentDescription = listOf(label, value.ifEmpty { hint }, err.orEmpty()).filter { it.isNotBlank() }.joinToString(", ") }.clickable(onClick = onClick))
    }
}

@Composable
fun FormCol(top: Int = 12, content: @Composable ColumnScope.() -> Unit) = Column(Modifier.fillMaxWidth().padding(start = LocalInset.current.dp, end = LocalInset.current.dp, top = top.dp), verticalArrangement = Arrangement.spacedBy(12.dp), content = content)

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun Seg(items: List<Pair<String, String>>, at: String, enabled: Boolean = true, side: Int = LocalInset.current, pick: (String) -> Unit) {
    SingleChoiceSegmentedButtonRow(Modifier.focusProperties { canFocus = false }.fillMaxWidth().padding(horizontal = side.dp, vertical = 8.dp)) {
        items.forEachIndexed { i, (k, name) ->
            SegmentedButton(selected = k == at, enabled = enabled, onClick = { if (k != at) pick(k) }, shape = SegmentedButtonDefaults.itemShape(i, items.size)) { Text(name, maxLines = 1, overflow = TextOverflow.Ellipsis) }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun TabsRow(items: List<Pair<String, String>>, at: String, pick: (String) -> Unit) {
    PrimaryTabRow(selectedTabIndex = items.indexOfFirst { it.first == at }.coerceAtLeast(0), containerColor = MaterialTheme.colorScheme.background) {
        for ((k, name) in items) Tab(selected = k == at, onClick = { pick(k) }, unselectedContentColor = MaterialTheme.colorScheme.onSurfaceVariant, text = { Text(name, fontSize = 14.sp, lineHeight = 20.sp, fontWeight = FontWeight.Medium, maxLines = 1) })
    }
}

@Composable
fun SearchBar(value: String, hint: String, onChange: (String) -> Unit, tail: (@Composable () -> Unit)? = null) {
    val c = MaterialTheme.colorScheme
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp), modifier = Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, top = 12.dp, bottom = 8.dp).height(56.dp).background(c.surfaceContainerHigh, RoundedCornerShape(28.dp)).padding(start = 16.dp, end = 8.dp)) {
        Icon(Sym.search, contentDescription = null, tint = c.onSurfaceVariant)
        Box(Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
            if (value.isEmpty()) Text(hint, fontSize = 16.sp, lineHeight = 24.sp, color = c.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
            BasicTextField(value = value, onValueChange = { Touch.hit(); onChange(it) }, singleLine = true, textStyle = TextStyle(fontSize = 16.sp, lineHeight = 24.sp, color = c.onSurface), cursorBrush = SolidColor(c.primary), modifier = Modifier.fillMaxWidth())
        }
        if (value.isNotEmpty()) IconButton(onClick = { onChange("") }, modifier = Modifier.size(40.dp)) { Icon(Sym.close, contentDescription = w("PickClear"), tint = c.onSurfaceVariant) }
        tail?.invoke()
    }
}

@Composable
fun StateWord(st: org.json.JSONObject?, small: Boolean = true) {
    if (st == null) return
    val c = MaterialTheme.colorScheme
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
        if (st.optBoolean("run")) Spin(14)
        Text(st.optString("word"), fontSize = if (small) 13.sp else 14.sp, lineHeight = 20.sp, maxLines = 1, color = if (st.optBoolean("bad")) c.error else c.onSurfaceVariant)
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun Sheet(onClose: () -> Unit, title: String, sub: String = "", lock: Boolean = false, say: String = "", keys: (@Composable RowScope.() -> Unit)? = null, body: @Composable ColumnScope.() -> Unit) {
    val ui = LocalHost.current.ui
    val opened = remember { ui.toast?.id ?: -1 }
    val held = rememberUpdatedState(lock)
    val state = rememberModalBottomSheetState(skipPartiallyExpanded = true, confirmValueChange = { it != SheetValue.Hidden || !held.value })
    val most = (LocalConfiguration.current.screenHeightDp * 0.88f).dp
    ModalBottomSheet(onDismissRequest = { if (!held.value) onClose() }, sheetState = state, modifier = Modifier.touches(), contentWindowInsets = { androidx.compose.foundation.layout.WindowInsets(0) }) {
        CompositionLocalProvider(LocalInset provides 24, LocalKeyHeight provides 56) {
            Column(Modifier.fillMaxWidth().heightIn(max = most).imePadding()) {
                Text(title, fontSize = 24.sp, lineHeight = 32.sp, modifier = Modifier.padding(horizontal = 24.dp))
                if (sub.isNotEmpty()) Text(sub, fontSize = 14.sp, lineHeight = 20.sp, color = MaterialTheme.colorScheme.onSurfaceVariant, modifier = Modifier.padding(start = 24.dp, end = 24.dp, top = 2.dp))
                Column(Modifier.weight(1f, fill = false).verticalScroll(rememberScrollState()).padding(top = 12.dp)) {
                    ErrBox(ui.saidSince(opened))
                    body()
                }
                Column(Modifier.padding(start = 24.dp, end = 24.dp, top = 16.dp).navigationBarsPadding().padding(bottom = 20.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    if (say.isNotEmpty()) KeySay(say)
                    if (keys != null) Row(horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically, content = keys)
                }
            }
        }
    }
}

@Composable
fun Tell(title: String, onClose: () -> Unit, msg: String = "", raw: String = "", leave: String = w("ToastClose"), go: String? = null, red: Boolean = false, can: Boolean = true, onGo: () -> Unit = {}, extra: (@Composable () -> Unit)? = null) {
    Ask(
        onDismissRequest = onClose,
        title = { Text(title, fontSize = 24.sp, lineHeight = 32.sp) },
        text = if (msg.isEmpty() && raw.isEmpty() && extra == null) null else ({
            CompositionLocalProvider(LocalInset provides 0) {
                Column {
                    if (msg.isNotEmpty()) Text(msg, fontSize = 14.sp, lineHeight = 20.sp)
                    if (raw.isNotEmpty()) Selectable(Modifier.padding(top = 12.dp)) { Text(raw, fontSize = 12.sp, lineHeight = 16.sp, fontFamily = FontFamily.Monospace) }
                    extra?.invoke()
                }
            }
        }),
        dismissButton = { TextButton(onClick = onClose) { Text(leave) } },
        confirmButton = {
            val c = MaterialTheme.colorScheme
            if (go != null) TextButton(onClick = onGo, enabled = can, colors = ButtonDefaults.textButtonColors(contentColor = if (red) c.error else c.primary)) { Text(go) }
        },
    )
}

@Composable
fun FigureText(n: String, unit: String) {
    val dim = MaterialTheme.colorScheme.onSurfaceVariant
    Text(buildAnnotatedString {
        append(n)
        withStyle(SpanStyle(fontSize = 16.sp, fontWeight = FontWeight.Medium, color = dim)) { append("  $unit") }
    }, fontSize = 36.sp, lineHeight = 44.sp)
}

@Composable
fun Ring(part: Float, size: Int, ink: Color = LocalContentColor.current) {
    Box(Modifier.size(size.dp).drawBehind {
        val w = this.size.minDimension * 0.09f
        val box = Size(this.size.width - w, this.size.height - w)
        val at = Offset(w / 2, w / 2)
        drawArc(ink.copy(alpha = 0.24f), 0f, 360f, false, at, box, style = Stroke(w))
        drawArc(ink, -90f, 360f * part.coerceIn(0f, 1f), false, at, box, style = Stroke(w, cap = StrokeCap.Round))
    })
}

@Composable
fun ProgressBar(part: Float) {
    val c = MaterialTheme.colorScheme
    Box(Modifier.fillMaxWidth().height(4.dp).clip(RoundedCornerShape(2.dp)).background(c.secondaryContainer)) {
        val at by androidx.compose.animation.core.animateFloatAsState(part.coerceIn(0f, 1f), tween(300))
        Box(Modifier.fillMaxWidth(at).height(4.dp).clip(RoundedCornerShape(2.dp)).background(c.primary))
    }
}

@Composable
fun DateChip(from: String, to: String, clear: () -> Unit) {
    if (from.isEmpty()) return
    Row(Modifier.fillMaxWidth().padding(horizontal = 16.dp)) { RangeChip(from, to, rangeWords(from, to), clear) }
}
