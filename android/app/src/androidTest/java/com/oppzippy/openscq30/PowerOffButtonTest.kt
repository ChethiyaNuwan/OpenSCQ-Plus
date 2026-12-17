package com.oppzippy.openscq30

import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.test.espresso.Espresso
import com.oppzippy.openscq30.actions.addAndConnectToDemoDevice
import com.oppzippy.openscq30.lib.bindings.translateDeviceModel
import dagger.hilt.android.testing.HiltAndroidTest
import org.junit.Test

@HiltAndroidTest
class PowerOffButtonTest : OpenSCQ30RootTestBase() {
    @Test
    fun aDeviceThatCanBeTurnedOffAsksFirst() {
        addAndConnectToDemoDevice(composeRule, translateDeviceModel("SoundcoreA3116"))
        Espresso.pressBack()

        composeRule.waitUntil(4000) {
            composeRule.onAllNodesWithContentDescription(getString(R.string.power_off))
                .fetchSemanticsNodes().isNotEmpty()
        }
        composeRule.onNodeWithContentDescription(getString(R.string.power_off)).performClick()
        composeRule.onNodeWithText(getString(R.string.power_off_question)).assertExists()
        composeRule.onNodeWithText(getString(R.string.power_off)).performClick()
        composeRule.onNodeWithText(getString(R.string.power_off_question)).assertDoesNotExist()

        // the connection would otherwise outlive the test
        composeRule.onNodeWithContentDescription(getString(R.string.disconnect)).performClick()
        composeRule.waitUntil(4000) {
            composeRule.onAllNodesWithContentDescription(getString(R.string.disconnect))
                .fetchSemanticsNodes().isEmpty()
        }
    }
}
