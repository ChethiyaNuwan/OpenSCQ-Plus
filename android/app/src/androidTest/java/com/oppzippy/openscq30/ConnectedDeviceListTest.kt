package com.oppzippy.openscq30

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
import com.oppzippy.openscq30.actions.addAndConnectToDemoDevice
import com.oppzippy.openscq30.lib.bindings.translateDeviceModel
import dagger.hilt.android.testing.HiltAndroidTest
import org.junit.Test

@HiltAndroidTest
class ConnectedDeviceListTest : OpenSCQ30RootTestBase() {
    @Test
    fun goingBackKeepsTheDeviceConnected() {
        addAndConnectToDemoDevice(composeRule, translateDeviceModel("SoundcoreA3134"))
        composeRule.onNodeWithContentDescription(getString(R.string.back)).performClick()

        composeRule.onNodeWithContentDescription(getString(R.string.disconnect)).assertIsDisplayed().performClick()
        composeRule.waitUntil(4000) {
            composeRule.onAllNodesWithContentDescription(getString(R.string.disconnect)).fetchSemanticsNodes().isEmpty()
        }
    }
}
