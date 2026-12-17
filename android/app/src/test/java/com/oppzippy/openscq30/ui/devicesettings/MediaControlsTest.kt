package com.oppzippy.openscq30.ui.devicesettings

import android.view.KeyEvent
import com.oppzippy.openscq30.ui.devicesettings.screens.mediaKeyForPresses
import org.junit.Assert.assertEquals
import org.junit.Test

class MediaControlsTest {
    @Test
    fun repeatedPressesSkipTracks() {
        assertEquals(KeyEvent.KEYCODE_MEDIA_PLAY_PAUSE, mediaKeyForPresses(1))
        assertEquals(KeyEvent.KEYCODE_MEDIA_NEXT, mediaKeyForPresses(2))
        assertEquals(KeyEvent.KEYCODE_MEDIA_PREVIOUS, mediaKeyForPresses(3))
        assertEquals(KeyEvent.KEYCODE_MEDIA_PREVIOUS, mediaKeyForPresses(5))
    }
}
