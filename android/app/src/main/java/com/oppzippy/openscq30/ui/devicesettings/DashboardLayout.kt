package com.oppzippy.openscq30.ui.devicesettings

import com.oppzippy.openscq30.lib.wrapper.Setting

/**
 * A group of common controls on the dashboard.
 *
 * @param settingIds settings shown inline
 * @param categoryId category that can be opened from this card for the rest of its settings
 */
data class DashboardCard(val settingIds: List<String>, val categoryId: String?)

private val cardTemplates = listOf(
    DashboardCard(listOf("volume", "ambientSoundMode", "bassUp", "auracast"), "soundModes"),
    DashboardCard(listOf("presetEqualizerProfile"), "equalizer"),
    DashboardCard(listOf("lightsEnabled", "lightsBrightness", "lightsMode", "buttonLight"), "lights"),
    DashboardCard(
        listOf("dualConnections", "dualConnectionsDevices", "dualConnectionsPlayingDevice"),
        "dualConnections",
    ),
)

private val batterySettingIds = listOf("batteryLevel", "batteryLevelLeft", "batteryLevelRight", "caseBatteryLevel")

/** Settings that are changed or shown on the dashboard itself, so they are not repeated elsewhere */
val dashboardControlIds: Set<String> =
    cardTemplates.flatMap { it.settingIds }.minus("presetEqualizerProfile").plus(batterySettingIds)
        .plus(batterySettingIds.mapNotNull { chargingSettingId(it) })
        // the media buttons replace the speaker's own play/pause, and the device list has the power off button
        .plus(listOf("playPause", "powerOff"))
        .toSet()

/** Categories that are opened from the dashboard, so they are not listed in all settings */
val dashboardCategoryIds: Set<String> =
    cardTemplates.mapNotNull { it.categoryId }.plus("equalizerImportExport").toSet()

/** Picks what to show based only on what the device reports, so that no model needs its own screen */
fun dashboardCards(settingIds: Collection<String>, categoryIds: Collection<String>): List<DashboardCard> =
    cardTemplates.mapNotNull { template ->
        val card = DashboardCard(
            settingIds = template.settingIds.filter { it in settingIds },
            categoryId = template.categoryId?.takeIf { it in categoryIds },
        )
        card.takeIf { it.settingIds.isNotEmpty() || it.categoryId != null }
    }

/** The setting saying whether the battery of [batterySettingId] is charging, if devices report that */
fun chargingSettingId(batterySettingId: String): String? =
    batterySettingId.takeIf { it.startsWith("batteryLevel") }?.replace("batteryLevel", "isCharging")

fun isCharging(settings: Map<String, Setting>, batterySettingId: String): Boolean =
    (chargingSettingId(batterySettingId)?.let { settings[it] } as? Setting.InformationSetting)?.value == "Yes"

fun dashboardBatterySettingIds(settingIds: Collection<String>): List<String> =
    batterySettingIds.filter { it in settingIds }

/** Accepts either a percentage such as "80%" or a fraction such as "4/5" */
fun batteryFraction(text: String): Float? {
    val numbers = Regex("\\d+").findAll(text).map { it.value.toFloat() }.toList()
    return when {
        numbers.size >= 2 && numbers[1] > 0 -> numbers[0] / numbers[1]
        numbers.size == 1 -> numbers[0] / 100
        else -> null
    }?.coerceIn(0f, 1f)
}
