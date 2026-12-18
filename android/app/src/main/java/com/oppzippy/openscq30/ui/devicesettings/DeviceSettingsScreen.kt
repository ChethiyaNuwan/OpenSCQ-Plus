package com.oppzippy.openscq30.ui.devicesettings

import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.currentBackStackEntryAsState
import androidx.navigation.compose.rememberNavController
import androidx.navigation.toRoute
import com.oppzippy.openscq30.R
import com.oppzippy.openscq30.features.equalizer.storage.LegacyEqualizerProfile
import com.oppzippy.openscq30.features.soundcoredevice.service.ConnectionStatus
import com.oppzippy.openscq30.lib.bindings.translateCategoryId
import com.oppzippy.openscq30.lib.bindings.translateDeviceModel
import com.oppzippy.openscq30.lib.wrapper.QuickPreset
import com.oppzippy.openscq30.lib.wrapper.Setting
import com.oppzippy.openscq30.lib.wrapper.Value
import com.oppzippy.openscq30.ui.devicesettings.screens.CategorySelectionScreen
import com.oppzippy.openscq30.ui.devicesettings.screens.DashboardScreen
import com.oppzippy.openscq30.ui.devicesettings.screens.Disconnected
import com.oppzippy.openscq30.ui.devicesettings.screens.EditQuickPresetPage
import com.oppzippy.openscq30.ui.devicesettings.screens.MigrateLegacyEqualizerProfilesScreen
import com.oppzippy.openscq30.ui.devicesettings.screens.QuickPresetsScreen
import com.oppzippy.openscq30.ui.devicesettings.screens.SettingCategoryScreen
import com.oppzippy.openscq30.ui.devicesettings.screens.StatusNotificationScreen
import com.oppzippy.openscq30.ui.theme.LightSystemBarIcons
import com.oppzippy.openscq30.ui.theme.StageTheme
import com.oppzippy.openscq30.ui.utils.Loading
import com.oppzippy.openscq30.ui.utils.backEnterTransition
import com.oppzippy.openscq30.ui.utils.backExitTransition
import kotlinx.coroutines.flow.Flow

private const val EQUALIZER = "equalizer"
private const val EQUALIZER_IMPORT_EXPORT = "equalizerImportExport"

@Composable
fun DeviceSettingsScreen(
    onBack: () -> Unit = {},
    connectionStatus: ConnectionStatus,
    setSettingValues: (settingValues: List<Pair<String, Value>>) -> Unit,
    allSettingsFlow: Flow<List<Pair<String, Setting>>>,
    categoryIdsFlow: Flow<List<String>>,
    getSettingsInCategoryFlow: (categoryId: String) -> Flow<List<Pair<String, Setting>>>,
    quickPresetSlotsFlow: Flow<List<String?>>,
    onQuickPresetSlotChange: (Int, String?) -> Unit,
    quickPresetsFlow: Flow<List<QuickPreset>>,
    activateQuickPreset: (name: String) -> Unit,
    createQuickPreset: (name: String) -> Unit,
    deleteQuickPreset: (name: String) -> Unit,
    toggleQuickPresetSetting: (name: String, settingId: String, enabled: Boolean) -> Unit,
    featuredSettingSlotsFlow: Flow<List<String?>>,
    onFeaturedSettingSlotChange: (Int, String?) -> Unit,
    onQuickPresetLoadCurrentSettings: (String) -> Unit,
    legacyEqualizerProfilesFlow: Flow<List<LegacyEqualizerProfile>>,
    onMigrateLegacyEqualizerProfile: (LegacyEqualizerProfile) -> Unit,
) {
    when (connectionStatus) {
        is ConnectionStatus.Connected -> {
            DeviceSettingsNavigationScreen(
                connectionStatus = connectionStatus,
                onBack = onBack,
                setSettingValues = setSettingValues,
                allSettingsFlow = allSettingsFlow,
                categoryIdsFlow = categoryIdsFlow,
                getSettingsInCategoryFlow = getSettingsInCategoryFlow,
                quickPresetSlotsFlow = quickPresetSlotsFlow,
                onQuickPresetSlotChange = onQuickPresetSlotChange,
                quickPresetsFlow = quickPresetsFlow,
                activateQuickPreset = activateQuickPreset,
                createQuickPreset = createQuickPreset,
                deleteQuickPreset = deleteQuickPreset,
                toggleQuickPresetSetting = toggleQuickPresetSetting,
                featuredSettingSlotsFlow = featuredSettingSlotsFlow,
                onFeaturedSettingSlotChange = onFeaturedSettingSlotChange,
                onQuickPresetLoadCurrentSettings = onQuickPresetLoadCurrentSettings,
                legacyEqualizerProfilesFlow = legacyEqualizerProfilesFlow,
                onMigrateLegacyEqualizerProfile = onMigrateLegacyEqualizerProfile,
            )
        }

        ConnectionStatus.AwaitingConnection -> Loading()

        is ConnectionStatus.Connecting -> Loading()

        ConnectionStatus.Disconnected -> Disconnected()
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun DeviceSettingsNavigationScreen(
    connectionStatus: ConnectionStatus.Connected,
    onBack: () -> Unit = {},
    setSettingValues: (settingValues: List<Pair<String, Value>>) -> Unit,
    categoryIdsFlow: Flow<List<String>>,
    allSettingsFlow: Flow<List<Pair<String, Setting>>>,
    getSettingsInCategoryFlow: (categoryId: String) -> Flow<List<Pair<String, Setting>>>,
    quickPresetSlotsFlow: Flow<List<String?>>,
    onQuickPresetSlotChange: (Int, String?) -> Unit,
    quickPresetsFlow: Flow<List<QuickPreset>>,
    activateQuickPreset: (name: String) -> Unit,
    createQuickPreset: (name: String) -> Unit,
    deleteQuickPreset: (name: String) -> Unit,
    toggleQuickPresetSetting: (name: String, settingId: String, enabled: Boolean) -> Unit,
    featuredSettingSlotsFlow: Flow<List<String?>>,
    onFeaturedSettingSlotChange: (Int, String?) -> Unit,
    onQuickPresetLoadCurrentSettings: (String) -> Unit,
    legacyEqualizerProfilesFlow: Flow<List<LegacyEqualizerProfile>>,
    onMigrateLegacyEqualizerProfile: (LegacyEqualizerProfile) -> Unit,
) {
    val categoryIds by categoryIdsFlow.collectAsState(emptyList())

    // Anything reachable from the dashboard is left out, as are categories with nothing else in them
    val listedCategoryIds = categoryIds.filter { categoryId ->
        key(categoryId) {
            val flow = remember { getSettingsInCategoryFlow(categoryId) }
            val settings by flow.collectAsState(emptyList())
            categoryId !in dashboardCategoryIds && settings.any { it.first !in dashboardControlIds }
        }
    }
    val listedScreens: MutableList<ScreenInfo> =
        listedCategoryIds.map { Screen.SettingsCategory(it).screenInfo() }.toMutableList()
    listedScreens.add(Screen.QuickPresets.screenInfo)
    listedScreens.add(Screen.StatusNotification.screenInfo)
    listedScreens.add(Screen.MigrateLegacyEqualizerProfiles.screenInfo)

    // compose navigation does not allow us to use polymorphism with routes, so instead a mapping of
    // class path to route name is kept
    val routeNames = listedScreens.associate {
        Pair(it.baseRoute::class.qualifiedName!!, it.name.translated())
    }

    val navController = rememberNavController()
    LightSystemBarIcons()
    StageTheme {
        Scaffold(
            topBar = {
                TopAppBar(
                    title = {
                        val backStackEntry = navController.currentBackStackEntryAsState().value
                        if (backStackEntry != null) {
                            val routeName =
                                backStackEntry.destination.route?.let { routeNames[it] }
                            val settingsCategory = try {
                                translateCategoryId(backStackEntry.toRoute<Screen.SettingsCategory>().categoryId)
                            } catch (_: Exception) {
                                null
                            }
                            val editQuickPreset = try {
                                backStackEntry.toRoute<Screen.EditQuickPreset>().name
                            } catch (_: Exception) {
                                null
                            }
                            val modelName = translateDeviceModel(connectionStatus.deviceManager.device.model())

                            val allSettings = stringResource(R.string.all_settings).takeIf {
                                backStackEntry.destination.route == Screen.ScreenSelection::class.qualifiedName
                            }

                            Text(routeName ?: settingsCategory ?: editQuickPreset ?: allSettings ?: modelName)
                        }
                    },
                    actions = {
                        val route = navController.currentBackStackEntryAsState().value?.destination?.route
                        if (route == Screen.Dashboard::class.qualifiedName) {
                            IconButton(onClick = { navController.navigate(Screen.ScreenSelection) }) {
                                Icon(
                                    painter = painterResource(R.drawable.settings_24px),
                                    contentDescription = stringResource(R.string.all_settings),
                                )
                            }
                        }
                    },
                    navigationIcon = {
                        IconButton(
                            onClick = {
                                val isAtTopOfStack = !navController.popBackStack()
                                if (isAtTopOfStack) {
                                    onBack()
                                }
                            },
                        ) {
                            Icon(
                                painter = painterResource(R.drawable.arrow_back_24px),
                                contentDescription = stringResource(R.string.back),
                            )
                        }
                    },
                )
            },
        ) { innerPadding ->
            NavHost(
                navController = navController,
                startDestination = Screen.Dashboard,
                modifier = Modifier
                    .padding(innerPadding)
                    .padding(horizontal = 8.dp),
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
                composable<Screen.Dashboard> {
                    val settings by allSettingsFlow.collectAsState(emptyList())
                    DashboardScreen(
                        model = connectionStatus.deviceManager.device.model(),
                        settings = settings,
                        categoryIds = categoryIds,
                        setSettings = setSettingValues,
                        onOpenCategory = { navController.navigate(Screen.SettingsCategory(it)) },
                    )
                }
                composable<Screen.ScreenSelection> {
                    CategorySelectionScreen(
                        screens = listedScreens,
                        onNavigation = { screen ->
                            navController.navigate(screen) {
                                popUpTo(Screen.ScreenSelection)
                                launchSingleTop = true
                            }
                        },
                    )
                }
                composable<Screen.SettingsCategory> { backStackEntry ->
                    val route = backStackEntry.toRoute<Screen.SettingsCategory>()
                    val settings by getSettingsInCategoryFlow(route.categoryId).collectAsState(emptyList())
                    val importExportSettings = if (route.categoryId == EQUALIZER &&
                        EQUALIZER_IMPORT_EXPORT in categoryIds
                    ) {
                        getSettingsInCategoryFlow(EQUALIZER_IMPORT_EXPORT).collectAsState(emptyList()).value
                    } else {
                        emptyList()
                    }
                    SettingCategoryScreen(
                        importExportSettings = importExportSettings,
                        deviceModel = connectionStatus.deviceManager.device.model(),
                        categoryId = route.categoryId,
                        settings = settings.filter { it.first !in dashboardControlIds },
                        setSettings = setSettingValues,
                    )
                }

                composable<Screen.QuickPresets> {
                    val quickPresets by quickPresetsFlow.collectAsState(emptyList())
                    QuickPresetsScreen(
                        quickPresets = quickPresets,
                        onActivate = activateQuickPreset,
                        onCreate = createQuickPreset,
                        onEdit = { navController.navigate(Screen.EditQuickPreset(it)) },
                        onDelete = deleteQuickPreset,
                    )
                }

                composable<Screen.EditQuickPreset> { backStackEntry ->
                    val route = backStackEntry.toRoute<Screen.EditQuickPreset>()
                    val quickPresets by quickPresetsFlow.collectAsState(emptyList())
                    val quickPreset = quickPresets.find { it.name == route.name }
                    val settings by allSettingsFlow.collectAsState(emptyList())
                    if (quickPreset != null) {
                        EditQuickPresetPage(
                            settings = settings.toMap(),
                            quickPreset = quickPreset,
                            onToggleSetting = toggleQuickPresetSetting,
                            onLoadCurrentSettings = { onQuickPresetLoadCurrentSettings(quickPreset.name) },
                        )
                    }
                }

                composable<Screen.StatusNotification> {
                    val settings by allSettingsFlow.collectAsState(emptyList())
                    val featuredSettingSlots by featuredSettingSlotsFlow.collectAsState(emptyList())
                    val quickPresets by quickPresetsFlow.collectAsState(emptyList())
                    val quickPresetSlots by quickPresetSlotsFlow.collectAsState(emptyList())
                    StatusNotificationScreen(
                        model = connectionStatus.deviceManager.device.model(),
                        settings = settings,
                        featuredSettingSlots = featuredSettingSlots,
                        onFeaturedSettingSlotChange = onFeaturedSettingSlotChange,
                        quickPresets = quickPresets.map { it.name },
                        quickPresetSlots = quickPresetSlots,
                        onQuickPresetSlotChange = onQuickPresetSlotChange,
                    )
                }

                composable<Screen.MigrateLegacyEqualizerProfiles> {
                    val legacyEqualizerProfiles by legacyEqualizerProfilesFlow.collectAsState(emptyList())
                    MigrateLegacyEqualizerProfilesScreen(
                        legacyEqualizerProfiles = legacyEqualizerProfiles,
                        onMigrateLegacyEqualizerProfile = onMigrateLegacyEqualizerProfile,
                    )
                }
            }
        }
    }
}
