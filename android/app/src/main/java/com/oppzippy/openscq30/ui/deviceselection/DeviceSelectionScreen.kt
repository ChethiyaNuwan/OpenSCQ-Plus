@file:OptIn(ExperimentalMaterial3Api::class)

package com.oppzippy.openscq30.ui.deviceselection

import android.Manifest
import android.os.Build
import androidx.activity.compose.LocalActivity
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.res.stringResource
import androidx.hilt.lifecycle.viewmodel.compose.hiltViewModel
import androidx.navigation.NavHostController
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.rememberNavController
import androidx.navigation.toRoute
import com.oppzippy.openscq30.R
import com.oppzippy.openscq30.lib.wrapper.ConnectionDescriptor
import com.oppzippy.openscq30.lib.wrapper.PairedDevice
import com.oppzippy.openscq30.ui.deviceselection.screens.AppInfoScreen
import com.oppzippy.openscq30.ui.deviceselection.screens.DeviceListingScreen
import com.oppzippy.openscq30.ui.deviceselection.screens.SelectDeviceForPairingScreen
import com.oppzippy.openscq30.ui.deviceselection.screens.SelectModelForPairingScreen
import com.oppzippy.openscq30.ui.settings.SettingsPage
import com.oppzippy.openscq30.ui.utils.PermissionCheck
import com.oppzippy.openscq30.ui.utils.backEnterTransition
import com.oppzippy.openscq30.ui.utils.backExitTransition
import kotlinx.serialization.Serializable

@Composable
fun DeviceSelectionScreen(
    connectedDevice: ConnectedDevice? = null,
    onDisconnect: () -> Unit = {},
    onPowerOff: () -> Unit = {},
    onDeviceSelected: (device: PairedDevice) -> Unit,
    viewModel: DeviceSelectionViewModel = hiltViewModel(),
) {
    val bluetoothPermission = if (Build.VERSION.SDK_INT >= 31) {
        Manifest.permission.BLUETOOTH_CONNECT
    } else {
        Manifest.permission.BLUETOOTH
    }

    val navController = rememberNavController()

    val needsLocationPermission = Build.VERSION.SDK_INT in Build.VERSION_CODES.Q..Build.VERSION_CODES.R

    PermissionCheck(
        permission = bluetoothPermission,
        prompt = stringResource(R.string.bluetooth_permission_is_required),
        onPermissionGranted = { viewModel.refreshPairedDevices() },
    ) {
        if (needsLocationPermission) {
            PermissionCheck(
                permission = Manifest.permission.ACCESS_FINE_LOCATION,
                prompt = stringResource(R.string.location_permission_is_required),
                onPermissionGranted = { viewModel.refreshPairedDevices() },
            ) {
                DeviceSelectionContent(
                    navController,
                    viewModel,
                    onDeviceSelected,
                    connectedDevice,
                    onDisconnect,
                    onPowerOff,
                )
            }
        } else {
            DeviceSelectionContent(
                navController,
                viewModel,
                onDeviceSelected,
                connectedDevice,
                onDisconnect,
                onPowerOff,
            )
        }
    }
}

@Composable
private fun DeviceSelectionContent(
    navController: NavHostController,
    viewModel: DeviceSelectionViewModel,
    onDeviceSelected: (device: PairedDevice) -> Unit,
    connectedDevice: ConnectedDevice?,
    onDisconnect: () -> Unit,
    onPowerOff: () -> Unit,
) {
    NavHost(
        navController = navController,
        startDestination = Screen.Connect,
        enterTransition = {
            slideInHorizontally { width -> width / 2 } + fadeIn()
        },
        exitTransition = {
            slideOutHorizontally { width -> -width / 2 } + fadeOut()
        },
        popEnterTransition = { backEnterTransition() },
        popExitTransition = { backExitTransition() },
        predictivePopEnterTransition = { backEnterTransition() },
        predictivePopExitTransition = { backExitTransition() },
    ) {
        composable<Screen.Connect> {
            val activity = LocalActivity.current!!

            DeviceListingScreen(
                devices = viewModel.pairedDevices.collectAsState().value,
                onDeviceClick = { onDeviceSelected(it) },
                connectedDevice = connectedDevice,
                onDisconnect = onDisconnect,
                onPowerOff = onPowerOff,
                onUnpair = { viewModel.unpair(activity, it) },
                onAddDeviceClick = { navController.navigate(Screen.SelectModelForPairing) },
                onRefreshClick = { viewModel.refreshPairedDevices() },
                onSettingsClick = { navController.navigate(Screen.Settings) },
                onInfoClick = { navController.navigate(Screen.Info) },
            )
        }

        composable<Screen.SelectDeviceForPairing> { backStackEntry ->
            val screen = backStackEntry.toRoute<Screen.SelectDeviceForPairing>()
            val activity = LocalActivity.current!!

            var isDemoMode by remember { mutableStateOf(false) }
            val devices = remember { mutableStateOf<List<ConnectionDescriptor>?>(null) }
            LaunchedEffect(screen.model, isDemoMode) {
                devices.value = viewModel.listDevices(screen.model, isDemoMode)
            }

            val devicesValue = devices.value
            fun pair(descriptor: ConnectionDescriptor) {
                viewModel.pair(
                    activity = activity,
                    pairedDevice = PairedDevice(
                        macAddress = descriptor.macAddress,
                        model = screen.model,
                        isDemo = isDemoMode,
                    ),
                    onPaired = {
                        navController.popBackStack<Screen.Connect>(false)
                    },
                )
            }

            // If exactly one device has this model's name, start pairing with it right away
            var didAutoSelect by rememberSaveable { mutableStateOf(false) }
            LaunchedEffect(devicesValue) {
                if (didAutoSelect || isDemoMode || devicesValue == null) return@LaunchedEffect
                viewModel.detectDevices()
                    .singleOrNull { it.model == screen.model }
                    ?.let {
                        didAutoSelect = true
                        pair(it.descriptor)
                    }
            }

            SelectDeviceForPairingScreen(
                model = screen.model,
                isDemoMode = isDemoMode,
                devices = devicesValue,
                onDemoModeChange = { isDemoMode = it },
                onDescriptorSelected = { pair(it) },
                onBackClick = { navController.popBackStack() },
            )
        }

        composable<Screen.SelectModelForPairing> {
            val activity = LocalActivity.current!!
            val detected by produceState(emptyList<DetectedDevice>()) { value = viewModel.detectDevices() }

            SelectModelForPairingScreen(
                detected = detected,
                onDetectedSelected = {
                    viewModel.pair(
                        activity = activity,
                        pairedDevice = PairedDevice(
                            macAddress = it.descriptor.macAddress,
                            model = it.model,
                            isDemo = false,
                        ),
                        onPaired = {
                            navController.popBackStack<Screen.Connect>(false)
                        },
                    )
                },
                onModelSelected = { navController.navigate(Screen.SelectDeviceForPairing(it)) },
                onBackClick = { navController.popBackStack() },
            )
        }

        composable<Screen.Info> {
            AppInfoScreen(onBackClick = { navController.popBackStack() })
        }

        composable<Screen.Settings> {
            SettingsPage(onBackClick = { navController.popBackStack() })
        }
    }
}

@Serializable
private sealed class Screen {
    @Serializable
    data object Connect : Screen()

    @Serializable
    data object SelectModelForPairing : Screen()

    @Serializable
    data class SelectDeviceForPairing(val model: String) : Screen()

    @Serializable
    data object Info : Screen()

    @Serializable
    data object Settings : Screen()
}
