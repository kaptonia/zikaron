package com.kaptonia.zikaron.app

import android.app.Activity
import android.content.res.Configuration
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.style.TextDirection
import androidx.core.view.WindowCompat

private val light = lightColorScheme(
    primary = Color(0xFF255DC8),
    onPrimary = Color.White,
    primaryContainer = Color(0xFFD9E2FF),
    onPrimaryContainer = Color(0xFF0E2C6B),
    secondary = Color(0xFF575E71),
    secondaryContainer = Color(0xFFDCE2F9),
    onSecondaryContainer = Color(0xFF141B2C),
    background = Color(0xFFF9F9FF),
    onBackground = Color(0xFF1A1C20),
    surface = Color(0xFFF9F9FF),
    onSurface = Color(0xFF1A1C20),
    onSurfaceVariant = Color(0xFF44474E),
    surfaceContainerLowest = Color(0xFFFFFFFF),
    surfaceContainerLow = Color(0xFFF3F3FA),
    surfaceContainer = Color(0xFFEDEDF4),
    surfaceContainerHigh = Color(0xFFE7E8EE),
    surfaceContainerHighest = Color(0xFFE2E2E9),
    outline = Color(0xFF74777F),
    outlineVariant = Color(0xFFC4C6D0),
    error = Color(0xFFBA1A1A),
    errorContainer = Color(0xFFFFDAD6),
    onErrorContainer = Color(0xFF410002),
    inverseSurface = Color(0xFF2E3036),
    inverseOnSurface = Color(0xFFF0F0F7),
    inversePrimary = Color(0xFFAFC6FF),
    onError = Color(0xFFFFFFFF),
)

private val dark = darkColorScheme(
    primary = Color(0xFFAFC6FF),
    onPrimary = Color(0xFF002D6F),
    primaryContainer = Color(0xFF1F4596),
    onPrimaryContainer = Color(0xFFD9E2FF),
    secondary = Color(0xFFBEC6DC),
    secondaryContainer = Color(0xFF3D4659),
    onSecondaryContainer = Color(0xFFDCE2F9),
    background = Color(0xFF111318),
    onBackground = Color(0xFFE2E2E9),
    surface = Color(0xFF111318),
    onSurface = Color(0xFFE2E2E9),
    onSurfaceVariant = Color(0xFFC4C6D0),
    surfaceContainerLowest = Color(0xFF0C0E13),
    surfaceContainerLow = Color(0xFF191C20),
    surfaceContainer = Color(0xFF1D2024),
    surfaceContainerHigh = Color(0xFF282A2F),
    surfaceContainerHighest = Color(0xFF33353A),
    outline = Color(0xFF8E9099),
    outlineVariant = Color(0xFF44474E),
    error = Color(0xFFFFB4AB),
    errorContainer = Color(0xFF93000A),
    onErrorContainer = Color(0xFFFFDAD6),
    inverseSurface = Color(0xFFE2E2E9),
    inverseOnSurface = Color(0xFF2E3036),
    inversePrimary = Color(0xFF255DC8),
    onError = Color(0xFF690005),
)

class Tones(val ok: Color, val okC: Color, val onOkC: Color, val warn: Color, val warnC: Color, val onWarnC: Color)

private val lightTones = Tones(Color(0xFF1D7A3A), Color(0xFFD4F1DA), Color(0xFF06290F), Color(0xFF7C5800), Color(0xFFFFDF9F), Color(0xFF271900))
private val darkTones = Tones(Color(0xFF8AD8A0), Color(0xFF13512A), Color(0xFFD4F1DA), Color(0xFFF0C048), Color(0xFF5B4300), Color(0xFFFFDF9F))

private val byContent = Typography().run {
    fun TextStyle.own() = copy(textDirection = TextDirection.ContentOrLtr)
    copy(
        displayLarge = displayLarge.own(), displayMedium = displayMedium.own(), displaySmall = displaySmall.own(),
        headlineLarge = headlineLarge.own(), headlineMedium = headlineMedium.own(), headlineSmall = headlineSmall.own(),
        titleLarge = titleLarge.own(), titleMedium = titleMedium.own(), titleSmall = titleSmall.own(),
        bodyLarge = bodyLarge.own(), bodyMedium = bodyMedium.own(), bodySmall = bodySmall.own(),
        labelLarge = labelLarge.own(), labelMedium = labelMedium.own(), labelSmall = labelSmall.own(),
    )
}

val LocalTones = staticCompositionLocalOf { lightTones }

@Composable
fun ZikaronTheme(look: String, lang: String, content: @Composable () -> Unit) {
    val darkNow = when (look) {
        "dark" -> true
        "light" -> false
        else -> isSystemInDarkTheme()
    }
    val view = LocalView.current
    SideEffect {
        val window = (view.context as? Activity)?.window ?: return@SideEffect
        WindowCompat.getInsetsController(window, view).apply {
            isAppearanceLightStatusBars = !darkNow
            isAppearanceLightNavigationBars = !darkNow
        }
    }
    val config = LocalConfiguration.current
    val spoken = remember(config, lang) { Configuration(config).apply { setLocale(Words.locale(lang)) } }
    CompositionLocalProvider(
        LocalTones provides if (darkNow) darkTones else lightTones,
        LocalConfiguration provides spoken,
    ) {
        MaterialTheme(colorScheme = if (darkNow) dark else light, typography = byContent, content = content)
    }
}
