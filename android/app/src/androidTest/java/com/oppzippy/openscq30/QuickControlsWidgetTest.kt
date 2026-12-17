package com.oppzippy.openscq30

import android.content.Intent
import androidx.core.net.toUri
import androidx.test.platform.app.InstrumentationRegistry
import com.oppzippy.openscq30.features.soundcoredevice.service.DeviceService
import com.oppzippy.openscq30.features.soundcoredevice.connectionBackends
import com.oppzippy.openscq30.features.soundcoredevice.service.ConnectionStatus
import com.oppzippy.openscq30.features.soundcoredevice.service.DeviceConnectionManager
import com.oppzippy.openscq30.lib.bindings.OpenScq30Session
import com.oppzippy.openscq30.lib.wrapper.PairedDevice
import com.oppzippy.openscq30.widget.QuickControlsState
import com.oppzippy.openscq30.widget.quickControlsState
import dagger.hilt.android.testing.HiltAndroidTest
import javax.inject.Inject
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

@HiltAndroidTest
class QuickControlsWidgetTest : EmptyActivityTestBase() {
    @Inject
    lateinit var session: OpenScq30Session

    @Test
    fun speakerStateCanBeRead() = assertStateCanBeRead("SoundcoreA3134", "bassUp")

    @Test
    fun earbudStateCanBeRead() = assertStateCanBeRead("SoundcoreA3951", "ambientSoundMode")

    @Test
    fun widgetButtonPressesAreReceived() {
        val press = Intent(DeviceService.ACTION_SET_SETTING_VALUE)
        // what Glance does to the intent of a button
        val fromWidget = Intent(press).setData("glance-action:/CALLBACK?appWidgetId=1&viewId=2".toUri())

        listOf(press, fromWidget).forEach { intent ->
            assertTrue(
                DeviceService.broadcastFilters().any {
                    it.match(intent.action, intent.type, intent.scheme, intent.data, intent.categories, "test") > 0
                },
            )
        }
    }

    private fun assertStateCanBeRead(model: String, expectedSettingId: String) = runBlocking {
        val context = InstrumentationRegistry.getInstrumentation().targetContext
        val address = session.listDemoDevices(model).first().macAddress
        session.pair(PairedDevice(macAddress = address, model = model, isDemo = true))
        val device = session.connectWithBackends(connectionBackends(context, this), address)
        val connection = DeviceConnectionManager(device)
        try {
            val state = quickControlsState(context, session, ConnectionStatus.Connected(connection))()
            val connected = state as QuickControlsState.Connected
            assertEquals(model, connected.model)
            assertTrue(expectedSettingId in connected.settings)
        } finally {
            connection.close()
        }
    }
}
