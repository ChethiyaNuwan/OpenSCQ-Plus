package com.oppzippy.openscq30

import androidx.activity.compose.setContent
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTouchInput
import com.oppzippy.openscq30.ui.devicesettings.composables.ColorSlot
import com.oppzippy.openscq30.ui.devicesettings.composables.ColorSwatches
import dagger.hilt.android.testing.HiltAndroidTest
import org.junit.Assert.assertEquals
import org.junit.Test

@HiltAndroidTest
class ColorSwatchesTest : EmptyActivityTestBase() {
    private val changes = mutableListOf<Pair<List<String>, String>>()

    private fun showColors() = composeRule.activity.setContent {
        ColorSwatches(
            listOf(
                ColorSlot("lightColor1", "One", Color.Red),
                ColorSlot("lightColor2", "Two", Color.Green),
                ColorSlot("lightColor3", "Three", Color.White),
            ),
        ) { ids, hex -> changes.add(ids to hex) }
    }

    @Test
    fun aColorGoesToEveryPickedLight() {
        composeRule.runOnUiThread { showColors() }

        composeRule.onNodeWithContentDescription("#0000ff").performClick()
        composeRule.onNodeWithContentDescription("Three, #ffffff").performClick()
        composeRule.onNodeWithContentDescription("#0000ff").performClick()
        composeRule.onNodeWithText(getString(R.string.select_all)).performClick()
        composeRule.onNodeWithContentDescription("#0000ff").performClick()

        assertEquals(
            listOf(
                listOf("lightColor1") to "#0000ff",
                listOf("lightColor1", "lightColor3") to "#0000ff",
                listOf("lightColor1", "lightColor2", "lightColor3") to "#0000ff",
            ),
            changes,
        )
    }
}

@HiltAndroidTest
class HoldLightEffectTest : OpenSCQ30RootTestBase() {
    @Test
    fun holdingAnEffectOpensItsColors() {
        com.oppzippy.openscq30.actions.addAndConnectToDemoDevice(
            composeRule,
            com.oppzippy.openscq30.lib.bindings.translateDeviceModel("SoundcoreA3134"),
        )
        composeRule.onNodeWithText("Flame").performScrollTo().performTouchInput { longClick() }

        // the demo device has no colors, so the page says so
        composeRule.waitUntil(4000) {
            composeRule.onAllNodes(androidx.compose.ui.test.hasText(getString(R.string.nothing_to_change)))
                .fetchSemanticsNodes().isNotEmpty()
        }
    }
}
