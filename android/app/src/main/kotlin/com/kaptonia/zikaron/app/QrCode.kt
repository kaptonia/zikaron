package com.kaptonia.zikaron.app

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp

private val INK = Color(0xFF1A1C20)
private val EYE = Color(0xFF255DC8)
private const val QUIET = 3

private fun DrawScope.eye(x: Float, y: Float, u: Float) {
    fun box(at: Float, side: Float, round: Float, ink: Color) = drawRoundRect(ink, Offset(x + at * u, y + at * u), Size(side * u, side * u), CornerRadius(round * u))
    box(0f, 7f, 2.2f, EYE)
    box(1f, 5f, 1.4f, Color.White)
    box(2f, 3f, 0.9f, EYE)
}

@Composable
fun QrCode(text: String, size: Int = 232, name: String = "") {
    val rows = remember(text) { uniffi.zikaron_mobile.qrModules(text) }
    if (rows.isEmpty()) return
    Canvas(Modifier.size(size.dp).semantics { contentDescription = name }) {
        val n = rows.size
        val u = this.size.minDimension / (n + 2 * QUIET)
        val off = QUIET * u
        drawRoundRect(Color.White, cornerRadius = CornerRadius(16.dp.toPx()))
        for (r in 0 until n) for (c in 0 until n) {
            val inEye = (r < 7 && (c < 7 || c >= n - 7)) || (r >= n - 7 && c < 7)
            if (!inEye && rows[r][c]) drawCircle(INK, u * 0.46f, Offset(off + (c + 0.5f) * u, off + (r + 0.5f) * u))
        }
        eye(off, off, u)
        eye(off + (n - 7) * u, off, u)
        eye(off, off + (n - 7) * u, u)
    }
}
