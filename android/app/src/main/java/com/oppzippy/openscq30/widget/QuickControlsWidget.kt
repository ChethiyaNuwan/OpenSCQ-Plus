package com.oppzippy.openscq30.widget

import android.content.Context
import android.graphics.Bitmap
import android.util.Log
import android.view.KeyEvent
import androidx.compose.runtime.Composable
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Canvas
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.graphics.drawscope.CanvasDrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.inset
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.glance.ColorFilter
import androidx.glance.GlanceId
import androidx.glance.GlanceModifier
import androidx.glance.Image
import androidx.glance.ImageProvider
import androidx.glance.LocalContext
import androidx.glance.LocalSize
import androidx.glance.action.Action
import androidx.glance.action.actionStartActivity
import androidx.glance.action.clickable
import androidx.glance.appwidget.GlanceAppWidget
import androidx.glance.appwidget.GlanceAppWidgetManager
import androidx.glance.appwidget.SizeMode
import androidx.glance.appwidget.cornerRadius
import androidx.glance.appwidget.provideContent
import androidx.glance.appwidget.state.updateAppWidgetState
import androidx.glance.background
import androidx.glance.currentState
import androidx.glance.layout.Alignment
import androidx.glance.layout.Box
import androidx.glance.layout.Column
import androidx.glance.layout.Row
import androidx.glance.layout.Spacer
import androidx.glance.layout.fillMaxSize
import androidx.glance.layout.fillMaxWidth
import androidx.glance.layout.height
import androidx.glance.layout.padding
import androidx.glance.layout.size
import androidx.glance.layout.width
import androidx.glance.text.FontWeight
import androidx.glance.text.Text
import androidx.glance.text.TextStyle
import androidx.glance.unit.ColorProvider
import com.oppzippy.openscq30.MainActivity
import com.oppzippy.openscq30.R
import com.oppzippy.openscq30.features.soundcoredevice.service.ConnectionStatus
import com.oppzippy.openscq30.lib.bindings.OpenScq30Session
import com.oppzippy.openscq30.lib.bindings.translateDeviceModel
import com.oppzippy.openscq30.lib.wrapper.PairedDevice
import com.oppzippy.openscq30.lib.wrapper.Setting
import com.oppzippy.openscq30.lib.wrapper.toValue
import com.oppzippy.openscq30.ui.devicesettings.batteryFraction
import com.oppzippy.openscq30.ui.devicesettings.isCharging
import com.oppzippy.openscq30.ui.utils.DeviceKind
import com.oppzippy.openscq30.ui.utils.deviceKind
import com.oppzippy.openscq30.ui.utils.drawDeviceArt
import dagger.hilt.EntryPoint
import dagger.hilt.InstallIn
import dagger.hilt.android.EntryPointAccessors
import dagger.hilt.components.SingletonComponent
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json

@Serializable
sealed class QuickControlsState {
    @Serializable
    data class Disconnected(val device: PairedDevice?) : QuickControlsState()

    @Serializable
    data object Connecting : QuickControlsState()

    @Serializable
    data class Connected(val model: String, val settings: Map<String, Setting>) : QuickControlsState()
}

private val shownSettingIds = listOf(
    "batteryLevel",
    "batteryLevelLeft",
    "batteryLevelRight",
    "isCharging",
    "isChargingLeft",
    "isChargingRight",
    "bassUp",
    "lightsEnabled",
    "ambientSoundMode",
) + (1..8).map { "lightColor$it" }

fun quickControlsState(
    context: Context,
    session: OpenScq30Session,
    connectionStatus: ConnectionStatus,
): suspend () -> QuickControlsState = {
    when (connectionStatus) {
        ConnectionStatus.Disconnected,
        ConnectionStatus.AwaitingConnection,
        -> QuickControlsState.Disconnected(session.pairedDevices().firstOrNull())

        is ConnectionStatus.Connecting -> QuickControlsState.Connecting

        is ConnectionStatus.Connected -> try {
            val device = connectionStatus.deviceManager.device
            QuickControlsState.Connected(
                model = device.model(),
                settings = shownSettingIds
                    // The library throws rather than returning null for ids it does not know about
                    .mapNotNull { id -> runCatching { device.setting(id) }.getOrNull()?.let { id to it } }
                    .toMap(),
            )
        } catch (ex: IllegalStateException) {
            Log.w("QuickControlsWidget", "device was closed, assuming we're disconnected", ex)
            QuickControlsState.Disconnected(null)
        }
    }
}

/** A widget that works without any configuration */
class QuickControlsWidget : GlanceAppWidget() {
    companion object {
        private val STATE_KEY = stringPreferencesKey("quickControls")

        suspend fun updateAll(context: Context, state: QuickControlsState) = updateAll(context) { state }

        suspend fun updateAll(context: Context, state: suspend () -> QuickControlsState) {
            val ids = GlanceAppWidgetManager(context).getGlanceIds(QuickControlsWidget::class.java)
            if (ids.isEmpty()) return
            val encoded = Json.encodeToString<QuickControlsState>(state())
            ids.forEach { glanceId ->
                updateAppWidgetState(context, glanceId) { it[STATE_KEY] = encoded }
                QuickControlsWidget().update(context, glanceId)
            }
        }
    }

    override val sizeMode: SizeMode = SizeMode.Exact

    @EntryPoint
    @InstallIn(SingletonComponent::class)
    interface QuickControlsHiltEntryPoint {
        fun session(): OpenScq30Session
    }

    override suspend fun provideGlance(context: Context, id: GlanceId) {
        val session = EntryPointAccessors
            .fromApplication<QuickControlsHiltEntryPoint>(context.applicationContext)
            .session()
        val firstDevice = session.pairedDevices().firstOrNull()

        provideContent {
            val state = currentState<Preferences>()[STATE_KEY]
                ?.let { runCatching { Json.decodeFromString<QuickControlsState>(it) }.getOrNull() }
                ?: QuickControlsState.Disconnected(firstDevice)
            Content(state)
        }
    }
}

private val white = ColorProvider(Color.White)
private val faded = ColorProvider(Color(0xFF9A9CA6))
private val accent = Color(0xFFFFB25B)

@Composable
private fun Content(state: QuickControlsState) {
    val context = LocalContext.current
    val openApp = actionStartActivity<MainActivity>()
    val size = LocalSize.current
    val layout = widgetLayout(size.width.value, size.height.value)

    Box(
        modifier = GlanceModifier
            .fillMaxSize()
            .background(Color(0xFF0B0C10))
            .cornerRadius(28.dp)
            .padding(if (layout == WidgetLayout.Tiny) 4.dp else 12.dp)
            .clickable(openApp),
        contentAlignment = Alignment.Center,
    ) {
        when (state) {
            is QuickControlsState.Connected -> Connected(context, state, layout)

            is QuickControlsState.Connecting -> Text(
                context.getString(R.string.connecting),
                style = TextStyle(color = white, fontSize = 12.sp),
                maxLines = 1,
            )

            is QuickControlsState.Disconnected -> Disconnected(context, state.device, openApp, layout)
        }
    }
}

/** The largest artwork that fits, leaving [reservedHeight] for what goes around it */
@Composable
private fun artworkSize(reservedHeight: Int, max: Int): Dp {
    val size = LocalSize.current
    return minOf(size.width.value - 16f, size.height.value - reservedHeight, max.toFloat()).coerceAtLeast(32f).dp
}

@Composable
private fun Disconnected(context: Context, device: PairedDevice?, openApp: Action, layout: WidgetLayout) {
    val connect = device?.let { actionConnectToPairedDevice(context, it.macAddress) } ?: openApp
    val kind = device?.let { deviceKind(it.model) } ?: DeviceKind.Speaker
    val modifier = GlanceModifier.fillMaxSize().clickable(connect)
    if (layout == WidgetLayout.Tiny) {
        Box(modifier, contentAlignment = Alignment.Center) {
            Artwork(context, kind, emptyList(), battery = null, charging = false, side = artworkSize(8, 64))
        }
        return
    }
    Row(modifier, verticalAlignment = Alignment.CenterVertically) {
        Artwork(context, kind, emptyList(), battery = null, charging = false)
        Spacer(GlanceModifier.width(12.dp))
        Column {
            Text(
                device?.let { translateDeviceModel(it.model) } ?: context.getString(R.string.app_name),
                style = TextStyle(color = white, fontWeight = FontWeight.Medium),
                maxLines = 1,
            )
            Text(context.getString(R.string.tap_to_connect), style = TextStyle(color = faded, fontSize = 12.sp))
        }
    }
}

@Composable
private fun Connected(context: Context, state: QuickControlsState.Connected, layout: WidgetLayout) {
    val settings = state.settings
    val batteryId = listOf("batteryLevel", "batteryLevelLeft", "batteryLevelRight")
        .firstOrNull { settings[it] is Setting.InformationSetting }
    val battery = (batteryId?.let { settings[it] } as? Setting.InformationSetting)?.translatedValue
    val charging = batteryId != null && isCharging(settings, batteryId)
    val batteryText = battery?.let {
        context.getString(if (charging) R.string.charging_battery else R.string.battery, it)
    }
    val glow = if ((settings["lightsEnabled"] as? Setting.ToggleSetting)?.value == true) {
        (1..8).mapNotNull { index ->
            (settings["lightColor$index"] as? Setting.ColorPicker)?.let { Color(it.red, it.green, it.blue) }
        }.ifEmpty { listOf(accent) }
    } else {
        emptyList()
    }
    val kind = deviceKind(state.model)
    val width = LocalSize.current.width.value

    val nameAndBattery = @Composable {
        Row(GlanceModifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
            Artwork(context, kind, glow, battery, charging)
            Spacer(GlanceModifier.width(12.dp))
            Column {
                Text(
                    translateDeviceModel(state.model),
                    style = TextStyle(color = white, fontWeight = FontWeight.Medium),
                    maxLines = 1,
                )
                if (battery != null) {
                    Text(
                        batteryText.orEmpty(),
                        style = TextStyle(color = faded, fontSize = 12.sp),
                    )
                }
            }
        }
    }

    when (layout) {
        WidgetLayout.Tiny -> {
            // below this height there is only room for the artwork, whose ring still shows the battery
            val showText = battery != null && LocalSize.current.height.value >= 90f
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Artwork(context, kind, glow, battery, charging, side = artworkSize(if (showText) 30 else 8, 120))
                if (showText) {
                    Text(
                        if (charging) "⚡$battery" else battery,
                        style = TextStyle(color = white, fontSize = 14.sp, fontWeight = FontWeight.Medium),
                    )
                }
            }
        }

        WidgetLayout.Row -> Row(GlanceModifier.fillMaxSize(), verticalAlignment = Alignment.CenterVertically) {
            Artwork(context, kind, glow, battery, charging, side = artworkSize(24, 64))
            Spacer(GlanceModifier.width(8.dp))
            // the artwork takes 72 and each button 52
            Buttons(context, settings, media = true, toggles = width >= 24 + 72 + 5 * 52)
        }

        WidgetLayout.Medium -> Column(GlanceModifier.fillMaxSize()) {
            nameAndBattery()
            Spacer(GlanceModifier.defaultWeight())
            Buttons(context, settings, media = true, toggles = width >= 24 + 5 * 52)
        }

        WidgetLayout.Full -> Column(GlanceModifier.fillMaxSize()) {
            nameAndBattery()
            Spacer(GlanceModifier.defaultWeight())
            Buttons(context, settings, media = true, toggles = false)
            Spacer(GlanceModifier.height(8.dp))
            Buttons(context, settings, media = false, toggles = true)
        }

        WidgetLayout.Wide -> Row(GlanceModifier.fillMaxSize(), verticalAlignment = Alignment.CenterVertically) {
            // leaves the buttons on the right at least the width of the playback row
            val side = minOf(LocalSize.current.height.value - 56f, width - 24f - 12f - 3 * 52f, 160f).dp
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Artwork(context, kind, glow, battery, charging, side = side)
                if (battery != null) {
                    Text(
                        if (charging) "⚡$battery" else battery,
                        style = TextStyle(color = white, fontSize = 20.sp, fontWeight = FontWeight.Bold),
                    )
                }
            }
            Spacer(GlanceModifier.width(12.dp))
            Column(GlanceModifier.defaultWeight(), horizontalAlignment = Alignment.CenterHorizontally) {
                Text(
                    translateDeviceModel(state.model),
                    style = TextStyle(color = faded, fontSize = 13.sp),
                    maxLines = 1,
                )
                Spacer(GlanceModifier.height(8.dp))
                Buttons(context, settings, media = true, toggles = false)
                Spacer(GlanceModifier.height(8.dp))
                Buttons(context, settings, media = false, toggles = true)
            }
        }

        WidgetLayout.Large -> Column(
            GlanceModifier.fillMaxSize(),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            val hasButtons = width >= 180f
            Text(
                translateDeviceModel(state.model),
                style = TextStyle(color = faded, fontSize = 13.sp),
                maxLines = 1,
            )
            Spacer(GlanceModifier.defaultWeight())
            Artwork(context, kind, glow, battery, charging, side = artworkSize(if (hasButtons) 220 else 100, 180))
            if (battery != null) {
                Text(battery, style = TextStyle(color = white, fontSize = 32.sp, fontWeight = FontWeight.Bold))
                if (charging) {
                    Text(context.getString(R.string.charging), style = TextStyle(color = faded, fontSize = 13.sp))
                }
            }
            Spacer(GlanceModifier.defaultWeight())
            if (hasButtons) {
                Buttons(context, settings, media = true, toggles = false)
                Spacer(GlanceModifier.height(8.dp))
                Buttons(context, settings, media = false, toggles = true)
            }
        }
    }
}

/** A row of buttons for playback, for the device's settings, or both */
@Composable
private fun Buttons(context: Context, settings: Map<String, Setting>, media: Boolean, toggles: Boolean) {
    Row(GlanceModifier.fillMaxWidth(), horizontalAlignment = Alignment.CenterHorizontally) {
        if (media) {
            RoundButton(
                R.drawable.skip_previous_24px,
                context.getString(R.string.previous_track),
                false,
                actionMediaKey(KeyEvent.KEYCODE_MEDIA_PREVIOUS),
            )
            // The widget is not told when playback changes, so this shows both
            RoundButton(
                R.drawable.play_pause_24px,
                context.getString(R.string.play_pause),
                true,
                actionMediaKey(KeyEvent.KEYCODE_MEDIA_PLAY_PAUSE),
            )
            RoundButton(
                R.drawable.skip_next_24px,
                context.getString(R.string.next_track),
                false,
                actionMediaKey(KeyEvent.KEYCODE_MEDIA_NEXT),
            )
        }
        if (!toggles) return@Row
        (settings["bassUp"] as? Setting.ToggleSetting)?.let {
            RoundButton(
                R.drawable.bass_24px,
                "Bass Up",
                it.value,
                actionSetSettingValue(context, "bassUp", (!it.value).toValue()),
            )
        }
        (settings["lightsEnabled"] as? Setting.ToggleSetting)?.let {
            RoundButton(
                R.drawable.light_mode_24px,
                context.getString(R.string.lights),
                it.value,
                actionSetSettingValue(context, "lightsEnabled", (!it.value).toValue()),
            )
        }
        (settings["ambientSoundMode"] as? Setting.SelectSetting)?.let { mode ->
            val options = mode.setting.options
            val next = options[(options.indexOf(mode.value) + 1) % options.size]
            val label = mode.setting.localizedOptions.getOrElse(options.indexOf(mode.value)) { mode.value }
            Text(
                label,
                modifier = GlanceModifier
                    .padding(horizontal = 12.dp, vertical = 12.dp)
                    .background(Color(0xFF22252E))
                    .cornerRadius(22.dp)
                    .clickable(actionSetSettingValue(context, "ambientSoundMode", next.toValue())),
                style = TextStyle(color = white, fontSize = 12.sp),
                maxLines = 1,
            )
        }
    }
}

@Composable
private fun RoundButton(icon: Int, description: String, isOn: Boolean, action: Action) {
    Box(GlanceModifier.padding(horizontal = 4.dp)) {
        Box(
            modifier = GlanceModifier
                .size(44.dp)
                .background(if (isOn) accent else Color(0xFF22252E))
                .cornerRadius(22.dp)
                .clickable(action),
            contentAlignment = Alignment.Center,
        ) {
            Image(
                provider = ImageProvider(icon),
                contentDescription = description,
                modifier = GlanceModifier.size(22.dp),
                colorFilter = ColorFilter.tint(if (isOn) ColorProvider(Color(0xFF0B0C10)) else white),
            )
        }
    }
}

@Composable
private fun Artwork(
    context: Context,
    kind: DeviceKind,
    glow: List<Color>,
    battery: String?,
    charging: Boolean,
    side: Dp = 64.dp,
) {
    Image(
        provider = ImageProvider(artworkBitmap(context, kind, glow, battery, charging, side.value)),
        contentDescription = translateKind(context, kind),
        modifier = GlanceModifier.size(side),
    )
}

private fun translateKind(context: Context, kind: DeviceKind): String = context.getString(
    when (kind) {
        DeviceKind.Speaker -> R.string.audio_speaker
        DeviceKind.Earbuds -> R.string.earbuds
        DeviceKind.Headphones -> R.string.headphones
    },
)

/** The device inside a ring showing how full its battery is */
private fun artworkBitmap(
    context: Context,
    kind: DeviceKind,
    glow: List<Color>,
    battery: String?,
    charging: Boolean,
    sideDp: Float,
): Bitmap {
    val density = context.resources.displayMetrics.density
    val side = (sideDp * density).toInt()
    val bitmap = ImageBitmap(side, side)
    val size = Size(side.toFloat(), side.toFloat())
    val fraction = battery?.let { batteryFraction(it) }

    CanvasDrawScope().draw(Density(density), LayoutDirection.Ltr, Canvas(bitmap), size) {
        val width = (sideDp / 16f).dp.toPx()
        val topLeft = Offset(width / 2, width / 2)
        val arcSize = Size(size.width - width, size.height - width)
        drawArc(Color(0xFF22252E), 0f, 360f, false, topLeft, arcSize, style = Stroke(width))
        if (fraction != null) {
            drawArc(
                if (fraction <= 0.2f && !charging) Color(0xFFFF8A80) else Color(0xFF7CF0A8),
                -90f,
                360f * fraction,
                false,
                topLeft,
                arcSize,
                style = Stroke(width, cap = StrokeCap.Round),
            )
        }
        inset((sideDp * 0.16f).dp.toPx()) { drawDeviceArt(kind, glow) }
        if (charging) {
            // a bolt in a badge at the bottom of the ring
            val radius = size.width * 0.13f
            val center = Offset(size.width / 2, size.height - radius)
            drawCircle(Color(0xFF7CF0A8), radius, center)
            val bolt = Path().apply {
                moveTo(center.x + radius * 0.12f, center.y - radius * 0.7f)
                lineTo(center.x - radius * 0.45f, center.y + radius * 0.12f)
                lineTo(center.x - radius * 0.05f, center.y + radius * 0.12f)
                lineTo(center.x - radius * 0.12f, center.y + radius * 0.7f)
                lineTo(center.x + radius * 0.45f, center.y - radius * 0.12f)
                lineTo(center.x + radius * 0.05f, center.y - radius * 0.12f)
                close()
            }
            drawPath(bolt, Color(0xFF0B0C10))
        }
    }
    return bitmap.asAndroidBitmap()
}
