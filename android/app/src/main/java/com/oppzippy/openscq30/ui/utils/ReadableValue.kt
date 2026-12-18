package com.oppzippy.openscq30.ui.utils

import android.content.Context
import com.oppzippy.openscq30.R
import com.oppzippy.openscq30.lib.bindings.translateValue
import com.oppzippy.openscq30.lib.wrapper.Setting
import com.oppzippy.openscq30.lib.wrapper.Value
import kotlin.math.pow

/** A setting's value as a person would say it, rather than as it is stored */
fun readableValue(context: Context, setting: Setting?, value: Value): String {
    if (value is Value.BoolValue) {
        return context.getString(if (value.value) R.string.value_on else R.string.value_off)
    }
    if (setting is Setting.PresetEqualizerProfileSelect && value is Value.OptionalStringValue) {
        val index = setting.select.options.indexOf(value.value)
        if (index >= 0) return setting.select.localizedOptions[index]
    }
    if (setting is Setting.EqualizerSetting && value is Value.I16VecValue) {
        // stored as whole numbers, shown in dB like on the equalizer's own page
        val digits = setting.setting.fractionDigits.toInt()
        return value.value.joinToString { "%.${digits}f".format(it / 10.0.pow(digits)) }
    }
    return translateValue(setting, value)
}
