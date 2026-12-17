package com.oppzippy.openscq30

import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import dagger.hilt.android.testing.HiltAndroidTest
import org.junit.Test

@HiltAndroidTest
class AppInfoTest : OpenSCQ30RootTestBase() {
    @Test
    fun theVersionIsShown() {
        composeRule.onNodeWithContentDescription(getString(R.string.info)).performClick()
        composeRule.onNodeWithText(getString(R.string.version_number, BuildConfig.VERSION_NAME)).assertExists()
    }
}
