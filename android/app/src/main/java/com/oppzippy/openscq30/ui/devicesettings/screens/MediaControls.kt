package com.oppzippy.openscq30.ui.devicesettings.screens

import android.content.Context
import android.media.AudioManager
import android.view.KeyEvent
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.size
import androidx.compose.material3.FilledIconButton
import androidx.compose.material3.FilledTonalIconButton
import androidx.compose.material3.Icon
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import com.oppzippy.openscq30.R
import kotlinx.coroutines.delay

/** How long to wait for another press of the play button before acting */
private const val MULTI_PRESS_TIMEOUT_MILLIS = 350L

/** The same gestures as the buttons on most headsets */
fun mediaKeyForPresses(presses: Int): Int = when (presses) {
    1 -> KeyEvent.KEYCODE_MEDIA_PLAY_PAUSE
    2 -> KeyEvent.KEYCODE_MEDIA_NEXT
    else -> KeyEvent.KEYCODE_MEDIA_PREVIOUS
}

internal fun AudioManager.press(keyCode: Int) {
    dispatchMediaKeyEvent(KeyEvent(KeyEvent.ACTION_DOWN, keyCode))
    dispatchMediaKeyEvent(KeyEvent(KeyEvent.ACTION_UP, keyCode))
}

@Composable
private fun rememberAudioManager(): AudioManager {
    val context = LocalContext.current
    return remember { context.getSystemService(Context.AUDIO_SERVICE) as AudioManager }
}

/** Whether the phone is playing anything */
@Composable
fun rememberIsPlaying(): State<Boolean> {
    val audio = rememberAudioManager()
    return produceState(audio.isMusicActive) {
        while (true) {
            delay(500)
            value = audio.isMusicActive
        }
    }
}

/** Controls whatever is playing on the phone, so it needs nothing from the connected device */
@Composable
fun MediaControls() {
    val audio = rememberAudioManager()
    val playing by rememberIsPlaying()

    var presses by remember { mutableIntStateOf(0) }
    LaunchedEffect(presses) {
        if (presses > 0) {
            delay(MULTI_PRESS_TIMEOUT_MILLIS)
            audio.press(mediaKeyForPresses(presses))
            presses = 0
        }
    }

    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(24.dp, Alignment.CenterHorizontally),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        FilledTonalIconButton(
            onClick = { audio.press(KeyEvent.KEYCODE_MEDIA_PREVIOUS) },
            modifier = Modifier.size(56.dp),
        ) {
            Icon(painterResource(R.drawable.skip_previous_24px), stringResource(R.string.previous_track))
        }
        FilledIconButton(onClick = { presses += 1 }, modifier = Modifier.size(72.dp)) {
            Icon(
                painterResource(if (playing) R.drawable.pause_24px else R.drawable.play_arrow_24px),
                stringResource(R.string.play_pause),
                Modifier.size(36.dp),
            )
        }
        FilledTonalIconButton(
            onClick = { audio.press(KeyEvent.KEYCODE_MEDIA_NEXT) },
            modifier = Modifier.size(56.dp),
        ) {
            Icon(painterResource(R.drawable.skip_next_24px), stringResource(R.string.next_track))
        }
    }
}
