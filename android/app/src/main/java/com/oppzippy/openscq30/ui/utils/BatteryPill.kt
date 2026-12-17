package com.oppzippy.openscq30.ui.utils

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import com.oppzippy.openscq30.R
import com.oppzippy.openscq30.ui.devicesettings.batteryFraction

@Composable
fun BatteryPill(name: String?, value: String, charging: Boolean) {
    val fraction = batteryFraction(value)
    val color = if (!charging && fraction != null && fraction <= 0.2f) Color(0xFFFF8A80) else Color(0xFF7CF0A8)
    Surface(shape = CircleShape, color = Color.White.copy(alpha = 0.1f), contentColor = Color.White) {
        Row(
            modifier = Modifier.padding(horizontal = 14.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Box(
                Modifier
                    .size(width = 26.dp, height = 12.dp)
                    .clip(RoundedCornerShape(3.dp))
                    .background(Color.White.copy(alpha = 0.2f)),
            ) {
                Box(
                    Modifier
                        .size(width = 26.dp * (fraction ?: 0f), height = 12.dp)
                        .background(color),
                )
            }
            if (charging) {
                Icon(
                    painterResource(R.drawable.bolt_24px),
                    contentDescription = null,
                    tint = color,
                    modifier = Modifier.size(16.dp),
                )
            }
            Text(
                when {
                    name != null -> "$name $value"
                    charging -> stringResource(R.string.charging_battery, value)
                    else -> stringResource(R.string.battery, value)
                },
                style = MaterialTheme.typography.labelLarge,
            )
        }
    }
}

