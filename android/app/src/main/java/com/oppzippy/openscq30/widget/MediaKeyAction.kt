package com.oppzippy.openscq30.widget

import android.content.Context
import android.media.AudioManager
import androidx.glance.GlanceId
import androidx.glance.action.Action
import androidx.glance.action.ActionParameters
import androidx.glance.action.actionParametersOf
import androidx.glance.appwidget.action.ActionCallback
import androidx.glance.appwidget.action.actionRunCallback
import com.oppzippy.openscq30.ui.devicesettings.screens.press

private val keyCodeParameter = ActionParameters.Key<Int>("keyCode")

/** Presses a media button, which controls whatever is playing on the phone */
class MediaKeyAction : ActionCallback {
    override suspend fun onAction(context: Context, glanceId: GlanceId, parameters: ActionParameters) {
        val keyCode = parameters[keyCodeParameter] ?: return
        (context.getSystemService(Context.AUDIO_SERVICE) as AudioManager).press(keyCode)
    }
}

fun actionMediaKey(keyCode: Int): Action =
    actionRunCallback<MediaKeyAction>(actionParametersOf(keyCodeParameter to keyCode))
