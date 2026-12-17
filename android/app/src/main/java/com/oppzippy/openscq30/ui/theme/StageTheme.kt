package com.oppzippy.openscq30.ui.theme

import android.app.Activity
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.platform.LocalView
import androidx.core.view.WindowCompat

val stageInk = Color(0xFF0B0C10)
val stagePanel = Color(0xFF15171D)
val stageRaised = Color(0xFF22252E)
val stageBone = Color(0xFFF2EFE8)
val stageMuted = Color(0xFF9A9CA6)
val stageAmber = Color(0xFFFFB25B)

/** The look of the device screens: a dark room, where the only color is the light of the device */
@Composable
fun StageTheme(accent: Color = stageAmber, content: @Composable () -> Unit) {
    val container = lerp(stagePanel, accent, 0.25f)
    MaterialTheme(
        colorScheme = darkColorScheme(
            primary = accent,
            onPrimary = stageInk,
            primaryContainer = container,
            onPrimaryContainer = stageBone,
            secondaryContainer = container,
            onSecondaryContainer = stageBone,
            background = stageInk,
            onBackground = stageBone,
            surface = stageInk,
            onSurface = stageBone,
            surfaceVariant = stageRaised,
            onSurfaceVariant = stageMuted,
            surfaceContainerLowest = stageInk,
            surfaceContainerLow = stagePanel,
            surfaceContainer = stagePanel,
            surfaceContainerHigh = stageRaised,
            surfaceContainerHighest = stageRaised,
            outline = stageMuted,
            outlineVariant = stageRaised,
        ),
        typography = Typography,
        content = content,
    )
}

/** Light status bar icons while a stage screen is shown, whatever the app's theme is */
@Composable
fun LightSystemBarIcons() {
    val view = LocalView.current
    DisposableEffect(view) {
        val window = (view.context as? Activity)?.window
        val controller = window?.let { WindowCompat.getInsetsController(it, view) }
        val previousStatus = controller?.isAppearanceLightStatusBars
        val previousNavigation = controller?.isAppearanceLightNavigationBars
        controller?.isAppearanceLightStatusBars = false
        controller?.isAppearanceLightNavigationBars = false
        onDispose {
            previousStatus?.let { controller.isAppearanceLightStatusBars = it }
            previousNavigation?.let { controller.isAppearanceLightNavigationBars = it }
        }
    }
}
