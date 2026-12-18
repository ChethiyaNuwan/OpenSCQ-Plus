package com.oppzippy.openscq30.ui.devicesettings.screens

import android.Manifest
import android.content.Intent
import android.os.Build
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import com.oppzippy.openscq30.R
import com.oppzippy.openscq30.features.soundcoredevice.service.DeviceService
import com.oppzippy.openscq30.lib.bindings.translateDeviceModel
import com.oppzippy.openscq30.lib.bindings.translateSettingId
import com.oppzippy.openscq30.lib.wrapper.Setting
import com.oppzippy.openscq30.lib.wrapper.toValue
import com.oppzippy.openscq30.ui.utils.OptionalSelect
import com.oppzippy.openscq30.ui.utils.PermissionCheck
import com.oppzippy.openscq30.ui.utils.readableValue

@Composable
fun StatusNotificationScreen(
    model: String,
    settings: List<Pair<String, Setting>>,
    featuredSettingSlots: List<String?>,
    onFeaturedSettingSlotChange: (Int, String?) -> Unit,
    quickPresets: List<String>,
    quickPresetSlots: List<String?>,
    onQuickPresetSlotChange: (Int, String?) -> Unit,
) {
    val context = LocalContext.current
    val inner = @Composable {
        StatusNotificationInner(
            model = model,
            settings = settings,
            featuredSettingSlots = featuredSettingSlots,
            onFeaturedSettingSlotChange = onFeaturedSettingSlotChange,
            quickPresets = quickPresets,
            quickPresetSlots = quickPresetSlots,
            onQuickPresetSlotChange = onQuickPresetSlotChange,
        )
    }

    // Older android versions don't require any special permission for foreground service notifications
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
        PermissionCheck(
            prompt = stringResource(R.string.notification_permission_is_required),
            permission = Manifest.permission.POST_NOTIFICATIONS,
            onPermissionGranted = {
                // Since we may have not had notification permission before this point, we need to resend the
                // notification to ensure it is visible.
                context.sendBroadcast(
                    Intent().apply {
                        action = DeviceService.ACTION_SEND_NOTIFICATION
                        `package` = context.packageName
                    },
                )
            },
        ) {
            inner()
        }
    } else {
        inner()
    }
}

@Composable
private fun StatusNotificationInner(
    model: String,
    settings: List<Pair<String, Setting>>,
    featuredSettingSlots: List<String?>,
    onFeaturedSettingSlotChange: (Int, String?) -> Unit,
    quickPresets: List<String>,
    quickPresetSlots: List<String?>,
    onQuickPresetSlotChange: (Int, String?) -> Unit,
) {
    // actions have no value to show
    val settingIds = settings.map { it.first }.filter { it != "playPause" && it != "powerOff" }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(horizontal = 12.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        NotificationPreview(model, settings.toMap(), featuredSettingSlots, quickPresetSlots)

        NotificationCard(stringResource(R.string.featured_settings)) {
            featuredSettingSlots.forEachIndexed { index, settingId ->
                OptionalSelect(
                    name = stringResource(R.string.featured_setting_x, index + 1),
                    options = settingIds.map { translateSettingId(it) },
                    onSelect = { onFeaturedSettingSlotChange(index, it?.let { settingIds[it] }) },
                    selectedIndex = settingIds.indexOf(settingId),
                )
            }
        }

        NotificationCard(stringResource(R.string.quick_preset_buttons)) {
            quickPresetSlots.forEachIndexed { index, slot ->
                OptionalSelect(
                    name = stringResource(R.string.quick_preset_slot_x, index + 1),
                    options = quickPresets,
                    onSelect = { onQuickPresetSlotChange(index, it?.let { quickPresets[it] }) },
                    selectedIndex = quickPresets.indexOf(slot),
                )
            }
        }
        Spacer(Modifier.height(8.dp))
    }
}

/** How the notification will look with what is picked below */
@Composable
private fun NotificationPreview(
    model: String,
    settings: Map<String, Setting>,
    featuredSettingSlots: List<String?>,
    quickPresetSlots: List<String?>,
) {
    val context = LocalContext.current
    Card(
        modifier = Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(24.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainerHighest),
    ) {
        Column(Modifier.padding(20.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
            Text(
                stringResource(R.string.connected_to, translateDeviceModel(model)),
                style = MaterialTheme.typography.titleMedium,
            )
            featuredSettingSlots.filterNotNull().forEach { settingId ->
                settings[settingId]?.let { setting ->
                    Text(
                        stringResource(
                            R.string.setting_id_with_value,
                            translateSettingId(settingId),
                            readableValue(context, setting, setting.toValue()),
                        ),
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }
            Row(
                Modifier
                    .padding(top = 8.dp)
                    .horizontalScroll(rememberScrollState()),
                horizontalArrangement = Arrangement.spacedBy(20.dp),
            ) {
                (listOf(stringResource(R.string.disconnect)) + quickPresetSlots.take(2).filterNotNull()).forEach {
                    Text(
                        it,
                        color = MaterialTheme.colorScheme.primary,
                        style = MaterialTheme.typography.labelLarge,
                    )
                }
            }
        }
    }
}

@Composable
private fun NotificationCard(title: String, content: @Composable ColumnScope.() -> Unit) {
    Card(
        modifier = Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(24.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainer),
    ) {
        Column(Modifier.padding(20.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            Text(title, style = MaterialTheme.typography.titleMedium)
            content()
        }
    }
}
