package com.oppzippy.openscq30.ui.utils

import android.provider.Settings
import androidx.compose.animation.core.withInfiniteAnimationFrameMillis
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.produceState
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.platform.LocalContext
import kotlin.math.PI
import kotlin.math.abs
import kotlin.math.sin

/**
 * How a light effect looks at one moment: how bright it is and how far the ring has turned. Both sides of a speaker
 * do the same thing.
 */
data class LightFrame(val level: Float = 1f, val rotation: Float = 0f)

val rainbow = listOf(
    Color(0xFFFF4D5E),
    Color(0xFFFFB02E),
    Color(0xFFE8F044),
    Color(0xFF3DE08A),
    Color(0xFF38B6FF),
    Color(0xFF8E6BFF),
    Color(0xFFFF5CC8),
)

private fun wave(seconds: Float, hertz: Float): Float = (sin(seconds * hertz * 2f * PI.toFloat()) + 1f) / 2f

/**
 * An impression of each of the device's light effects. Nothing flashes more than three times a second, which can
 * trigger seizures.
 */
fun lightFrame(effect: String?, seconds: Float): LightFrame = when (effect) {
    "Rainbow" -> LightFrame(rotation = seconds * 60f % 360f)

    "Cyclone" -> LightFrame(rotation = seconds * 240f % 360f)

    "Flash" -> LightFrame(0.2f + 0.8f * wave(seconds, 1.5f))

    "Flame" -> LightFrame(0.6f + 0.25f * wave(seconds, 1.3f) + 0.15f * wave(seconds, 2.9f))

    "Lightning" -> {
        val phase = seconds % 2.4f
        LightFrame(if (phase < 0.12f || phase in 0.45f..0.55f) 1f else 0.25f)
    }

    "Energy" -> LightFrame(0.35f + 0.65f * wave(seconds, 0.6f), seconds * 30f % 360f)

    "Scan" -> LightFrame(0.4f + 0.6f * wave(seconds, 0.6f), seconds * 120f % 360f)

    "Bounce" -> LightFrame(0.2f + 0.8f * abs(seconds % 1.2f - 0.6f) / 0.6f)

    else -> LightFrame()
}

/** Lightens a color until it can be read on the dark background */
fun readableAccent(color: Color): Color {
    var result = color
    var amount = 0f
    while (result.luminance() < 0.3f && amount < 1f) {
        amount += 0.05f
        result = lerp(color, Color.White, amount.coerceAtMost(1f))
    }
    return result
}

/** Seconds since this started, which stands still when animations are turned off in system settings */
@Composable
fun rememberAnimationSeconds(): State<Float> {
    val resolver = LocalContext.current.contentResolver
    return produceState(0f) {
        if (Settings.Global.getFloat(resolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f) == 0f) return@produceState
        val start = withInfiniteAnimationFrameMillis { it }
        while (true) {
            withInfiniteAnimationFrameMillis { value = (it - start) / 1000f }
        }
    }
}
