package com.kaptonia.zikaron.app

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.DateRangePicker
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.InputChip
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberDateRangePickerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties

private fun dayOf(ms: Long?): String = ms?.let { java.time.Instant.ofEpochMilli(it).atZone(java.time.ZoneOffset.UTC).toLocalDate().toString() } ?: ""

fun rangeWords(from: String, to: String): String = if (from == to || to.isEmpty()) from else Words.fill("U3FromTo", from, to)

@Composable
fun RangeKey(from: String, to: String, set: (String, String) -> Unit) {
    var open by remember { mutableStateOf(false) }
    IconButton(onClick = { open = true }) {
        Icon(Sym.calendarToday, contentDescription = w("RangePick"), tint = MaterialTheme.colorScheme.onSurfaceVariant)
    }
    if (open) RangePicker(from, to, close = { open = false }, save = { f, t -> open = false; set(f, t) })
}

@Composable
fun RangeChip(from: String, to: String, range: String, clear: () -> Unit) {
    if (from.isEmpty() && to.isEmpty()) return
    InputChip(
        selected = true,
        onClick = {},
        label = { Text(range) },
        leadingIcon = { Icon(Sym.calendarToday, contentDescription = null, modifier = Modifier.size(18.dp)) },
        trailingIcon = { Icon(Sym.close, contentDescription = w("RangeClear"), modifier = Modifier.size(18.dp).clickable(onClick = clear)) },
        modifier = Modifier.padding(vertical = 4.dp),
    )
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun RangePicker(from: String, to: String, close: () -> Unit, save: (String, String) -> Unit) {
    val ms = { d: String -> runCatching { java.time.LocalDate.parse(d).atStartOfDay(java.time.ZoneOffset.UTC).toInstant().toEpochMilli() }.getOrNull() }
    val st = rememberDateRangePickerState(initialSelectedStartDateMillis = ms(from), initialSelectedEndDateMillis = ms(to))
    Dialog(onDismissRequest = close, properties = DialogProperties(usePlatformDefaultWidth = false)) {
        Surface(modifier = Modifier.fillMaxSize().touches()) {
            Column {
                Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.padding(horizontal = 4.dp, vertical = 4.dp)) {
                    IconButton(onClick = close) { Icon(Sym.close, contentDescription = w("ToastClose")) }
                    Spacer(Modifier.weight(1f))
                    TextButton(onClick = { save(dayOf(st.selectedStartDateMillis), dayOf(st.selectedEndDateMillis)) }, enabled = st.selectedStartDateMillis != null) { Text(w("ReadNetSave")) }
                }
                DateRangePicker(
                    state = st,
                    title = { Text(w("RangePick"), modifier = Modifier.padding(start = 24.dp, top = 8.dp)) },
                    headline = { Text(rangeWords(dayOf(st.selectedStartDateMillis), dayOf(st.selectedEndDateMillis)), style = MaterialTheme.typography.headlineSmall, modifier = Modifier.padding(start = 24.dp, bottom = 12.dp)) },
                    showModeToggle = false,
                    modifier = Modifier.weight(1f),
                )
            }
        }
    }
}
