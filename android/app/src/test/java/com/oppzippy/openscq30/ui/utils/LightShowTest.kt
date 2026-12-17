package com.oppzippy.openscq30.ui.utils

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class LightShowTest {
    private val effects = listOf("Rainbow", "Flash", "Flame", "Lightning", "Energy", "Scan", "Cyclone", "Bounce")

    @Test
    fun everyEffectStaysInRangeAndMoves() {
        effects.forEach { effect ->
            val frames = (0..300).map { lightFrame(effect, it / 100f) }
            assertTrue(effect, frames.all { it.level in 0f..1f && it.rotation in 0f..360f })
            assertTrue(effect, frames.distinct().size > 1)
        }
    }

    @Test
    fun unknownEffectIsSteady() = assertEquals(LightFrame(), lightFrame(null, 1.5f))

    @Test
    fun darkColorsAreLightenedAndLightOnesKept() {
        assertTrue(readableAccent(Color.Blue).luminance() >= 0.3f)
        assertTrue(readableAccent(Color.Black).luminance() >= 0.3f)
        assertEquals(Color.Yellow, readableAccent(Color.Yellow))
    }
}
