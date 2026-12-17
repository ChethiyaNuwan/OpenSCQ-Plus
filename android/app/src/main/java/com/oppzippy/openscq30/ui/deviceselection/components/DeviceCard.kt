package com.oppzippy.openscq30.ui.deviceselection.components

import androidx.compose.runtime.remember
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.getValue
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.material3.TextButton
import androidx.compose.material3.AlertDialog
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.material3.FilledTonalIconButton
import androidx.compose.material3.Icon
import androidx.compose.ui.res.painterResource
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.border
import com.oppzippy.openscq30.ui.utils.BatteryPill
import com.oppzippy.openscq30.ui.deviceselection.ConnectedDevice
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import com.oppzippy.openscq30.R
import com.oppzippy.openscq30.ui.theme.OpenSCQ30Theme
import com.oppzippy.openscq30.ui.utils.DeviceArt
import com.oppzippy.openscq30.ui.utils.deviceKind

@Composable
fun ConnectToDeviceCard(
    modifier: Modifier = Modifier,
    name: String,
    model: String,
    isDemo: Boolean,
    connected: ConnectedDevice? = null,
    onDisconnect: () -> Unit = {},
    onPowerOff: () -> Unit = {},
) {
    val shape = RoundedCornerShape(28.dp)
    val accent = MaterialTheme.colorScheme.primary
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .clip(shape)
            .background(MaterialTheme.colorScheme.surfaceContainer)
            // the connected device is lit, like it is on its own page
            .then(
                if (connected != null) {
                    Modifier
                        .background(Brush.verticalGradient(listOf(accent.copy(alpha = 0.22f), Color.Transparent)))
                        .border(1.dp, accent.copy(alpha = 0.45f), shape)
                } else {
                    Modifier
                },
            )
            .then(modifier)
            .padding(16.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        Box(Modifier.fillMaxWidth()) {
            DeviceArt(
                kind = deviceKind(model),
                modifier = Modifier
                    .fillMaxWidth()
                    // leaves room for the button above the artwork
                    .padding(top = if (connected != null) 40.dp else 0.dp)
                    .height(120.dp),
                glow = if (connected != null) listOf(accent) else emptyList(),
            )
            if (connected != null) {
                Row(Modifier.align(Alignment.TopEnd), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    if (connected.canPowerOff) {
                        PowerOffButton(onPowerOff)
                    }
                    FilledTonalIconButton(onClick = onDisconnect) {
                        Icon(
                            painterResource(R.drawable.link_off_24px),
                            contentDescription = stringResource(R.string.disconnect),
                        )
                    }
                }
            }
        }
        Spacer(Modifier.height(12.dp))
        Text(name, style = MaterialTheme.typography.titleLarge, textAlign = TextAlign.Center)
        if (connected == null) {
            Text(
                stringResource(if (isDemo) R.string.demo else R.string.tap_to_connect),
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        connected?.battery?.let { battery ->
            Spacer(Modifier.height(8.dp))
            BatteryPill(null, battery, connected.charging)
        }
    }
}

/** Asks first, because the device can only be turned back on by hand */
@Composable
private fun PowerOffButton(onPowerOff: () -> Unit) {
    var isAsking by remember { mutableStateOf(false) }
    FilledTonalIconButton(onClick = { isAsking = true }) {
        Icon(painterResource(R.drawable.power_24px), contentDescription = stringResource(R.string.power_off))
    }
    if (isAsking) {
        AlertDialog(
            onDismissRequest = { isAsking = false },
            title = { Text(stringResource(R.string.power_off_question)) },
            confirmButton = {
                TextButton(
                    onClick = {
                        isAsking = false
                        onPowerOff()
                    },
                ) { Text(stringResource(R.string.power_off)) }
            },
            dismissButton = {
                TextButton(onClick = { isAsking = false }) { Text(stringResource(android.R.string.cancel)) }
            },
        )
    }
}

@Composable
fun AddDeviceModelCard(modifier: Modifier = Modifier, name: String, model: String) {
    DeviceCardContainer(modifier, model) {
        Text(name, style = MaterialTheme.typography.titleMedium)
    }
}

@Composable
fun AddDeviceCard(modifier: Modifier = Modifier, name: String, model: String) {
    DeviceCardContainer(modifier, model) {
        Text(name, style = MaterialTheme.typography.titleMedium)
    }
}

@Composable
private fun DeviceCardContainer(modifier: Modifier, model: String, content: @Composable () -> Unit) {
    Card(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(20.dp))
            .then(modifier),
        shape = RoundedCornerShape(20.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainer),
    ) {
        Row(Modifier.padding(12.dp), verticalAlignment = Alignment.CenterVertically) {
            DeviceArt(
                kind = deviceKind(model),
                modifier = Modifier
                    .size(width = 96.dp, height = 68.dp)
                    .clip(RoundedCornerShape(14.dp))
                    .background(Brush.verticalGradient(listOf(Color(0xFF2A2D36), Color(0xFF121318))))
                    .padding(6.dp),
            )
            Column(Modifier.padding(start = 16.dp)) {
                content()
            }
        }
    }
}

@Preview(showBackground = true)
@Composable
private fun PreviewDeviceCard() {
    OpenSCQ30Theme {
        ConnectToDeviceCard(
            name = "Soundcore Life Q30",
            model = "SoundcoreA3028",
            isDemo = false,
        )
    }
}
