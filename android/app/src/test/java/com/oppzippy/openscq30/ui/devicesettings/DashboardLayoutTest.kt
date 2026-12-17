package com.oppzippy.openscq30.ui.devicesettings

import com.oppzippy.openscq30.lib.wrapper.Setting
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class DashboardLayoutTest {
    @Test
    fun speakerShowsVolumeEqualizerAndLights() {
        val settings = listOf("batteryLevel", "volume", "bassUp", "presetEqualizerProfile", "lightsEnabled", "auracast")
        assertEquals(
            listOf(
                DashboardCard(listOf("volume", "bassUp", "auracast"), null),
                DashboardCard(listOf("presetEqualizerProfile"), "equalizer"),
                DashboardCard(listOf("lightsEnabled"), "lights"),
            ),
            dashboardCards(settings, listOf("miscellaneous", "equalizer", "lights")),
        )
        assertEquals(listOf("batteryLevel"), dashboardBatterySettingIds(settings))
    }

    @Test
    fun earbudsShowSoundModesAndBothBatteries() {
        val settings = listOf("batteryLevelRight", "batteryLevelLeft", "ambientSoundMode", "presetEqualizerProfile")
        assertEquals(
            listOf(
                DashboardCard(listOf("ambientSoundMode"), "soundModes"),
                DashboardCard(listOf("presetEqualizerProfile"), "equalizer"),
            ),
            dashboardCards(settings, listOf("soundModes", "equalizer")),
        )
        assertEquals(listOf("batteryLevelLeft", "batteryLevelRight"), dashboardBatterySettingIds(settings))
    }

    @Test
    fun dualConnectionsGetsACard() {
        assertEquals(
            listOf(DashboardCard(listOf("dualConnections"), "dualConnections")),
            dashboardCards(listOf("dualConnections"), listOf("dualConnections")),
        )
    }

    @Test
    fun settingsOnTheDashboardAreNotRepeated() {
        assertTrue(
            dashboardControlIds.containsAll(listOf("volume", "auracast", "lightsMode", "batteryLevel", "playPause")),
        )
        // the equalizer card only opens the equalizer screen, which still needs this
        assertFalse("presetEqualizerProfile" in dashboardControlIds)
    }

    @Test
    fun chargingFollowsItsBattery() {
        val settings = mapOf(
            "isCharging" to Setting.InformationSetting("Yes", "Charging"),
            "isChargingRight" to Setting.InformationSetting("No", "Not Charging"),
        )
        assertTrue(isCharging(settings, "batteryLevel"))
        assertFalse(isCharging(settings, "batteryLevelRight"))
        assertFalse(isCharging(settings, "batteryLevelLeft"))
        assertFalse(isCharging(settings, "caseBatteryLevel"))
    }

    @Test
    fun deviceWithoutCommonSettingsShowsNoCards() {
        assertEquals(emptyList<DashboardCard>(), dashboardCards(listOf("serialNumber"), listOf("deviceInformation")))
    }
}
