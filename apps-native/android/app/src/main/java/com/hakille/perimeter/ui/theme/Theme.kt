package com.hakille.perimeter.ui.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

/**
 * Thème PERIMETER (DESIGN.md §1) : le même vert protecteur que sur
 * iOS et le Web. Clair : fond groupé, surfaces blanches.
 * Sombre : fond #0B1220, surfaces #111C33 — identique à la démo PWA.
 */
private val LightColors = lightColorScheme(
    primary = Color(0xFF16A34A),
    onPrimary = Color.White,
    background = Color(0xFFF2F2F7),
    surface = Color.White,
    surfaceVariant = Color(0xFFE5E7EB),
    onSurface = Color(0xFF1C1C1E),
    onSurfaceVariant = Color(0xFF6B7280),
    error = Color(0xFFDC2626)
)

private val DarkColors = darkColorScheme(
    primary = Color(0xFF16A34A),
    onPrimary = Color.White,
    background = Color(0xFF0B1220),
    surface = Color(0xFF111C33),
    surfaceVariant = Color(0xFF1E293B),
    onSurface = Color(0xFFE8EEF7),
    onSurfaceVariant = Color(0xFF9FB0CC),
    error = Color(0xFFF87171)
)

@Composable
fun PerimeterTheme(
    darkTheme: Boolean = isSystemInDarkTheme(),
    content: @Composable () -> Unit
) {
    MaterialTheme(
        colorScheme = if (darkTheme) DarkColors else LightColors,
        content = content
    )
}
