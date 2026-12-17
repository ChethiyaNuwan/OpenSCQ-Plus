package com.oppzippy.openscq30.widget

import android.appwidget.AppWidgetManager
import android.content.Context
import android.content.Intent
import androidx.glance.appwidget.GlanceAppWidget
import androidx.glance.appwidget.GlanceAppWidgetReceiver
import com.oppzippy.openscq30.features.soundcoredevice.service.DeviceService

class QuickControlsWidgetReceiver : GlanceAppWidgetReceiver() {
    override val glanceAppWidget: GlanceAppWidget = QuickControlsWidget()

    override fun onUpdate(context: Context, appWidgetManager: AppWidgetManager, appWidgetIds: IntArray) {
        super.onUpdate(context, appWidgetManager, appWidgetIds)
        // A newly added widget has to ask for the state of an already connected device
        context.sendBroadcast(Intent(DeviceService.ACTION_UPDATE_QUICK_CONTROLS).setPackage(context.packageName))
    }
}
