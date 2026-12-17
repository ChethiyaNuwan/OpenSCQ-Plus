package com.oppzippy.openscq30.ui.utils

import androidx.compose.foundation.Canvas
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.rotate

enum class DeviceKind { Speaker, Earbuds, Headphones }

private val speakerModels = setOf("SoundcoreA3116", "SoundcoreA3134")
private val headphoneModels = setOf(
    "SoundcoreA3004", "SoundcoreA3005", "SoundcoreA3027", "SoundcoreA3028", "SoundcoreA3029", "SoundcoreA3030",
    "SoundcoreA3031", "SoundcoreA3033", "SoundcoreA3035", "SoundcoreA3040", "SoundcoreA3062", "SoundcoreDevelopment",
)

fun deviceKind(model: String): DeviceKind = when (model) {
    in speakerModels -> DeviceKind.Speaker
    in headphoneModels -> DeviceKind.Headphones
    else -> DeviceKind.Earbuds
}

private val bodyLight = Color(0xFF3B3E48)
private val bodyDark = Color(0xFF101115)
private val detail = Color(0xFF6B6F7A)

/**
 * Original artwork of a generic speaker, pair of earbuds, or headphones.
 *
 * @param glow colors of the device's lights, or empty if they are off or it has none
 */
@Composable
fun DeviceArt(
    kind: DeviceKind,
    modifier: Modifier = Modifier,
    glow: List<Color> = emptyList(),
    frame: () -> LightFrame = { LightFrame() },
    beat: () -> Float = { 0f },
) {
    // The shapes are drawn on a 200 by 120 grid and scaled to fit
    // The lambdas are read while drawing, so that animating doesn't recompose anything
    Canvas(modifier) { drawDeviceArt(kind, glow, frame(), beat()) }
}

/** The same artwork for places that can't show Compose content, such as widgets */
fun DrawScope.drawDeviceArt(
    kind: DeviceKind,
    glow: List<Color>,
    frame: LightFrame = LightFrame(),
    beat: Float = 0f,
) {
        val unit = minOf(size.width / 200f, size.height / 120f)
        val origin = Offset((size.width - 200f * unit) / 2, (size.height - 120f * unit) / 2)
        val art = ArtScope(this, unit, origin, glow, frame, beat)
        when (kind) {
            DeviceKind.Speaker -> art.speaker()
            DeviceKind.Earbuds -> art.earbuds()
            DeviceKind.Headphones -> art.headphones()
        }
}

private class ArtScope(
    private val scope: DrawScope,
    private val unit: Float,
    private val origin: Offset,
    private val glow: List<Color>,
    private val frame: LightFrame,
    private val beat: Float,
) {
    private val body = Brush.verticalGradient(
        listOf(bodyLight, bodyDark),
        startY = origin.y,
        endY = origin.y + 120f * unit,
    )

    private fun at(x: Float, y: Float) = Offset(origin.x + x * unit, origin.y + y * unit)

    private fun box(x: Float, y: Float, width: Float, height: Float, radius: Float, brush: Brush = body) {
        scope.drawRoundRect(
            brush = brush,
            topLeft = at(x, y),
            size = Size(width * unit, height * unit),
            cornerRadius = CornerRadius(radius * unit),
        )
    }

    private fun circle(x: Float, y: Float, radius: Float, color: Color) =
        scope.drawCircle(color, radius * unit, at(x, y))

    private fun ring(x: Float, y: Float, radius: Float, width: Float, alpha: Float = 1f) {
        val brush = when (glow.size) {
            0 -> Brush.linearGradient(listOf(detail, detail))
            // a single color still needs a darker side to be seen turning
            1 -> Brush.sweepGradient(listOf(glow[0], glow[0].copy(alpha = 0.35f), glow[0]), at(x, y))
            else -> Brush.sweepGradient(glow + glow.first(), at(x, y))
        }
        scope.rotate(frame.rotation, at(x, y)) {
            drawCircle(brush, radius * unit, at(x, y), alpha = alpha, style = Stroke(width * unit))
        }
    }

    private fun halo(x: Float, y: Float, radius: Float, color: Color, alpha: Float) {
        scope.drawCircle(
            Brush.radialGradient(listOf(color.copy(alpha = 0.55f * alpha), Color.Transparent), at(x, y), radius * unit),
            radius * unit,
            at(x, y),
        )
    }

    fun speaker() {
        glow.firstOrNull()?.let { halo(52f, 66f, 72f, it, frame.level) }
        glow.firstOrNull()?.let { halo(148f, 66f, 72f, it, frame.level) }
        // handle
        scope.drawRoundRect(
            color = bodyLight,
            topLeft = at(55f, 12f),
            size = Size(90f * unit, 40f * unit),
            cornerRadius = CornerRadius(18f * unit),
            style = Stroke(8f * unit),
        )
        box(14f, 34f, 172f, 72f, 26f)
        for (x in listOf(52f, 148f)) {
            circle(x, 70f, 28f, bodyDark)
            ring(x, 70f, 27f, 4f, frame.level)
            // the cones move with the music
            circle(x, 70f, 17f + 2.5f * beat, bodyLight)
            circle(x, 70f, 7f + beat, bodyDark)
        }
        for (i in 0..2) box(91f, 58f + i * 11f, 18f, 4f, 2f, Brush.linearGradient(listOf(detail, detail)))
    }

    fun earbuds() {
        for (x in listOf(62f, 138f)) {
            box(x - 9f, 56f, 18f, 52f, 9f)
            circle(x, 45f, 29f, bodyDark)
            circle(x, 45f, 27f, bodyLight)
            ring(x, 45f, 15f, 3f)
        }
    }

    fun headphones() {
        scope.drawArc(
            color = bodyLight,
            startAngle = 180f,
            sweepAngle = 180f,
            useCenter = false,
            topLeft = at(50f, 14f),
            size = Size(100f * unit, 110f * unit),
            style = Stroke(11f * unit),
        )
        for (x in listOf(36f, 132f)) {
            box(x, 56f, 32f, 54f, 15f)
            ring(x + 16f, 83f, 9f, 3f)
        }
    }
}
