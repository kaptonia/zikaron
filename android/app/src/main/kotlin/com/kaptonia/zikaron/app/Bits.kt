package com.kaptonia.zikaron.app

import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.pulltorefresh.PullToRefreshBox
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay
import org.json.JSONArray
import org.json.JSONObject

@Composable
fun Selectable(modifier: Modifier = Modifier, content: @Composable () -> Unit) = SelectionContainer(modifier = modifier, content = content)

@Composable
fun Spin(size: Int = 20, stroke: Int = 2) = CircularProgressIndicator(Modifier.size(size.dp), strokeWidth = stroke.dp)

@Composable
fun BusyButton(busy: Boolean, onClick: () -> Unit, modifier: Modifier = Modifier, enabled: Boolean = true, pad: PaddingValues = ButtonDefaults.ContentPadding, content: @Composable RowScope.() -> Unit) {
    Button(onClick = onClick, enabled = enabled && !busy, contentPadding = pad, modifier = modifier) {
        if (busy) {
            CircularProgressIndicator(Modifier.size(18.dp), strokeWidth = 2.dp, color = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.38f))
            Spacer(Modifier.width(8.dp))
        }
        content()
    }
}

fun JSONObject.obj(key: String): JSONObject? = optJSONObject(key)

fun JSONObject.arr(key: String): JSONArray = optJSONArray(key) ?: JSONArray()

@Composable
fun Gap(h: Int = 16) = Spacer(Modifier.height(h.dp))

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun Pull(reading: Boolean, refresh: () -> Unit, content: @Composable BoxScope.() -> Unit) {
    var pulled by remember { mutableStateOf(false) }
    var seen by remember { mutableStateOf(false) }
    LaunchedEffect(reading, pulled) {
        if (!pulled) return@LaunchedEffect
        if (reading) seen = true
        else if (seen) {
            pulled = false
            seen = false
        } else {
            delay(1500)
            if (!seen) pulled = false
        }
    }
    PullToRefreshBox(isRefreshing = pulled, onRefresh = {
        pulled = true
        seen = false
        refresh()
    }, modifier = Modifier.fillMaxSize(), content = content)
}
