package com.oppzippy.openscq30.ui.devicesettings.composables

import kotlin.math.atan2
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.geometry.Offset
import androidx.compose.runtime.mutableStateOf
import androidx.compose.material3.TextButton
import androidx.compose.material3.HorizontalDivider
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import com.oppzippy.openscq30.R

data class ColorSlot(val settingId: String, val name: String, val color: Color)

private val palette = listOf(
    0xFFFF0000, 0xFFFF5A00, 0xFFFF9A00, 0xFFFFD000, 0xFFFFFF00, 0xFF9DFF00,
    0xFF00FF00, 0xFF00FF9D, 0xFF00FFFF, 0xFF00A2FF, 0xFF0048FF, 0xFF0000FF,
    0xFF6A00FF, 0xFFB000FF, 0xFFFF00FF, 0xFFFF0090, 0xFFFF6E8A, 0xFFFFFFFF,
).map { Color(it) }

private fun Color.toHex(): String = "#%06x".format(toArgb() and 0xffffff)

private fun hueColor(hue: Float) = Color.hsv(hue.coerceIn(0f, 360f), 1f, 1f)

/**
 * The colors of the device's lights. Pick one or several of them, then tap a swatch to give them all that color.
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun ColorSwatches(slots: List<ColorSlot>, onChange: (settingIds: List<String>, hex: String) -> Unit) {
    var picked by remember { mutableStateOf(setOf(0)) }
    // the number of colors differs between effects
    val selected = picked.filter { it in slots.indices }.toSet().ifEmpty { setOf(0) }
    val selectedColor = selected.map { slots[it].color }.distinct().singleOrNull()
    val currentChange by rememberUpdatedState { color: Color ->
        onChange(selected.sorted().map { slots[it].settingId }, color.toHex())
    }
    val toggle = { index: Int ->
        picked = if (index !in selected) {
            selected + index
        } else if (selected.size > 1) {
            selected - index
        } else {
            selected
        }
    }

    Card(colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surfaceContainer)) {
        Column(
            Modifier.padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically) {
                Text(
                    stringResource(R.string.colors),
                    Modifier.weight(1f),
                    style = MaterialTheme.typography.titleMedium,
                )
                if (slots.size > 1) {
                    TextButton(onClick = { picked = slots.indices.toSet() }) {
                        Text(stringResource(R.string.select_all))
                    }
                }
            }
            ColorRing(slots.map { it.color }, selected, toggle)
            if (slots.size > 1) {
                FlowRow(
                    horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.CenterHorizontally),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                    maxItemsInEachRow = 4,
                ) {
                    slots.forEachIndexed { index, slot ->
                        Swatch(
                            color = slot.color,
                            description = "${slot.name}, ${slot.color.toHex()}",
                            isSelected = index in selected,
                            size = 56,
                            role = Role.Checkbox,
                            number = index + 1,
                        ) { toggle(index) }
                    }
                }
            }
            HorizontalDivider()
            FlowRow(
                Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(10.dp, Alignment.CenterHorizontally),
                verticalArrangement = Arrangement.spacedBy(10.dp),
                maxItemsInEachRow = 6,
            ) {
                palette.forEach { color ->
                    Swatch(
                        color = color,
                        description = color.toHex(),
                        isSelected = color.toArgb() == selectedColor?.toArgb(),
                        size = 44,
                        role = Role.Button,
                    ) { currentChange(color) }
                }
            }
            // any other hue can be picked from the bar, which sends only when the finger is lifted
            var draggedHue by remember { mutableFloatStateOf(0f) }
            Box(
                Modifier
                    .fillMaxWidth()
                    .height(36.dp)
                    .clip(CircleShape)
                    .background(Brush.horizontalGradient((0..6).map { hueColor(it * 60f) }))
                    .testTag("hue bar")
                    .pointerInput(Unit) {
                        detectTapGestures { currentChange(hueColor(360f * it.x / size.width)) }
                    }
                    .pointerInput(Unit) {
                        detectHorizontalDragGestures(
                            onDragEnd = { currentChange(hueColor(draggedHue)) },
                        ) { change, _ -> draggedHue = 360f * change.position.x / size.width }
                    },
            )
        }
    }
}

/** Every color as a segment of a ring, like the lights around a speaker. Selected segments are thicker. */
@Composable
private fun ColorRing(colors: List<Color>, selected: Set<Int>, onToggle: (Int) -> Unit) {
    val currentToggle by rememberUpdatedState(onToggle)
    val sweep = 360f / colors.size
    val gap = if (colors.size > 1) 4f else 0f
    Canvas(
        Modifier
            .size(168.dp)
            .pointerInput(colors.size) {
                detectTapGestures { tap ->
                    // angles are measured clockwise from the top
                    val degrees = Math.toDegrees(
                        atan2((tap.x - size.width / 2f).toDouble(), (size.height / 2f - tap.y).toDouble()),
                    ).toFloat()
                    currentToggle(((degrees + 360f) % 360f / sweep).toInt().coerceIn(0, colors.size - 1))
                }
            },
    ) {
        colors.forEachIndexed { index, color ->
            val width = (if (index in selected) 30.dp else 16.dp).toPx()
            val inset = 15.dp.toPx()
            drawArc(
                color = color,
                startAngle = -90f + index * sweep + gap / 2,
                sweepAngle = sweep - gap,
                useCenter = false,
                topLeft = Offset(inset, inset),
                size = Size(size.width - inset * 2, size.height - inset * 2),
                style = Stroke(width),
            )
        }
    }
}

@Composable
private fun Swatch(
    color: Color,
    description: String,
    isSelected: Boolean,
    size: Int,
    role: Role,
    number: Int? = null,
    onClick: () -> Unit,
) {
    Box(
        modifier = Modifier
            .size(size.dp)
            .border(2.dp, if (isSelected) MaterialTheme.colorScheme.onSurface else Color.Transparent, CircleShape)
            .padding(5.dp)
            .background(color, CircleShape)
            .selectable(selected = isSelected, role = role, onClick = onClick)
            .semantics { contentDescription = description },
        contentAlignment = Alignment.Center,
    ) {
        if (number != null) {
            Text("$number", color = if (color.luminance() > 0.4f) Color.Black else Color.White)
        }
    }
}
