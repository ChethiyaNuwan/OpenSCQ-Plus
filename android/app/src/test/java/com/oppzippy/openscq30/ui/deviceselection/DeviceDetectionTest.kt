package com.oppzippy.openscq30.ui.deviceselection

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class DeviceDetectionTest {
    private val models = mapOf(
        "A3028" to "Soundcore Q30 / Life Q30",
        "A3134" to "Soundcore Boom 2 Plus",
        "A3953" to "Soundcore Liberty 4",
        "A3947" to "Soundcore Liberty 4 NC",
        "A3930" to "Soundcore Liberty 2 Pro+",
        "A3909" to "Soundcore Liberty 2 Pro",
        "A3949" to "Soundcore P20i / P25i / R50i",
    )

    @Test
    fun matchesTheNameTheSpeakerReports() {
        assertEquals("A3134", detectModel("soundcore Boom 2 Plus", models))
        assertEquals("A3134", detectModel("soundcore Boom 2 Plus(BLE)", models))
    }

    @Test
    fun prefersTheMostSpecificModel() {
        assertEquals("A3947", detectModel("soundcore Liberty 4 NC", models))
        assertEquals("A3953", detectModel("soundcore Liberty 4", models))
        assertEquals("A3930", detectModel("soundcore Liberty 2 Pro+", models))
        assertEquals("A3909", detectModel("soundcore Liberty 2 Pro", models))
    }

    @Test
    fun matchesEveryVariantInAName() {
        assertEquals("A3028", detectModel("Soundcore Life Q30", models))
        assertEquals("A3949", detectModel("soundcore R50i", models))
    }

    @Test
    fun ignoresUnknownDevices() {
        assertNull(detectModel("soundcore Liberty 40", models))
        assertNull(detectModel("soundcore Motion 300", models))
        assertNull(detectModel("Car Audio", models))
        assertNull(detectModel("Boom 2 Plus", models))
    }
}
