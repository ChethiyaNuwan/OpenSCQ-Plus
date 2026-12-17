package com.oppzippy.openscq30.ui

import com.oppzippy.openscq30.ui.utils.backExitTransition
import com.oppzippy.openscq30.ui.utils.backEnterTransition
import com.oppzippy.openscq30.ui.theme.LightSystemBarIcons
import com.oppzippy.openscq30.ui.theme.StageTheme
import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.SizeTransform
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.hilt.lifecycle.viewmodel.compose.hiltViewModel
import com.oppzippy.openscq30.R
import com.oppzippy.openscq30.features.preferences.prefersDarkTheme
import com.oppzippy.openscq30.features.preferences.prefersDynamicColor
import com.oppzippy.openscq30.features.soundcoredevice.service.ConnectionStatus
import com.oppzippy.openscq30.ui.deviceselection.DeviceSelectionScreen
import com.oppzippy.openscq30.ui.devicesettings.DeviceSettingsScreen
import com.oppzippy.openscq30.ui.utils.Loading

@Composable
fun OpenSCQ30Root(viewModel: OpenSCQ30RootViewModel = hiltViewModel()) {
    viewModel.toastHandler.Show()
    LightSystemBarIcons()
    StageTheme {
        Surface(
            modifier = Modifier.fillMaxSize(),
            color = MaterialTheme.colorScheme.background,
        ) {
            Box(Modifier.safeDrawingPadding()) {
                if (viewModel.version2BreakingChangesMessage.shouldShow.collectAsState(false).value) {
                    WhatsNew(
                        messageHtml = stringResource(R.string.version_2_breaking_changes),
                        onClose = { viewModel.version2BreakingChangesMessage.setShown() },
                    )
                }

                val connectionStatus by viewModel.connectionStatusFlow.collectAsState()

                val isConnected =
                    connectionStatus is ConnectionStatus.Connected || connectionStatus is ConnectionStatus.Connecting
                val isListShown by viewModel.isListShown.collectAsState()
                val connectedDevice by viewModel.connectedDevice.collectAsState(null)
                BackHandler(enabled = isConnected && !isListShown) {
                    viewModel.isListShown.value = true
                }
                AnimatedContent(
                    targetState = isConnected && !isListShown,
                    transitionSpec = {
                        if (targetState) {
                            slideInHorizontally { width -> width / 2 } + fadeIn() togetherWith
                                slideOutHorizontally { width -> -width / 2 } + fadeOut() using
                                SizeTransform(clip = false)
                        } else {
                            backEnterTransition() togetherWith backExitTransition() using SizeTransform(clip = false)
                        }
                    },
                    label = "Selection to Settings animation",
                ) { animationIsConnected ->
                    if (animationIsConnected) {
                        val deviceSettings = viewModel.deviceSettingsManager.collectAsState().value
                        if (deviceSettings != null) {
                            DeviceSettingsScreen(
                                connectionStatus = connectionStatus,
                                onBack = { viewModel.isListShown.value = true },
                                setSettingValues = { deviceSettings.setSettingValues(it) },
                                allSettingsFlow = deviceSettings.allSettingsFlow,
                                categoryIdsFlow = deviceSettings.categoryIdsFlow,
                                getSettingsInCategoryFlow = { deviceSettings.getSettingsInCategoryFlow(it) },
                                quickPresetSlotsFlow = deviceSettings.quickPresetSlots,
                                onQuickPresetSlotChange = { index, name ->
                                    deviceSettings.setQuickPresetSlot(index, name)
                                },
                                quickPresetsFlow = deviceSettings.quickPresetsFlow,
                                activateQuickPreset = { deviceSettings.activateQuickPreset(it) },
                                createQuickPreset = { deviceSettings.createQuickPreset(it) },
                                deleteQuickPreset = { deviceSettings.deleteQuickPreset(it) },
                                toggleQuickPresetSetting = { name: String, settingId: String, enabled: Boolean ->
                                    deviceSettings.toggleQuickPresetSetting(name, settingId, enabled)
                                },
                                featuredSettingSlotsFlow = deviceSettings.featuredSettingSlots,
                                onFeaturedSettingSlotChange = { index, name ->
                                    deviceSettings.setFeaturedSettingSlot(index, name)
                                },
                                onQuickPresetLoadCurrentSettings = { deviceSettings.createQuickPreset(it) },
                                legacyEqualizerProfilesFlow = deviceSettings.legacyEqualizerProfilesFlow,
                                onMigrateLegacyEqualizerProfile = { deviceSettings.migrateLegacyEqualizerProfile(it) },
                            )
                        } else {
                            Loading()
                        }
                    } else {
                        DeviceSelectionScreen(
                            onDeviceSelected = { viewModel.selectDevice(it.macAddress) },
                            connectedDevice = connectedDevice,
                            onDisconnect = { viewModel.stopDeviceService() },
                            onPowerOff = { viewModel.powerOff() },
                        )
                    }
                }
            }
        }
    }
}
