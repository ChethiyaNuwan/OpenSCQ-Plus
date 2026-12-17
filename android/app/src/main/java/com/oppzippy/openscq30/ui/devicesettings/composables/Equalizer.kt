package com.oppzippy.openscq30.ui.devicesettings.composables

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.setProgress
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.tooling.preview.Preview
import androidx.compose.ui.unit.dp
import com.oppzippy.openscq30.R
import com.oppzippy.openscq30.ui.theme.OpenSCQ30Theme
import com.oppzippy.openscq30.ui.utils.throttledState
import java.math.BigDecimal
import kotlin.math.pow
import kotlin.math.roundToInt

@Composable
fun Equalizer(
    bands: List<UShort>,
    values: List<Short>,
    minValue: Short,
    maxValue: Short,
    fractionDigits: Short,
    onValueChange: (index: Int, value: Short) -> Unit,
) {
    // The shape of the whole profile, above the bars that change it
    ReadOnlyEqualizer(
        modifier = Modifier
            .fillMaxWidth()
            .height(72.dp)
            .padding(horizontal = 8.dp, vertical = 4.dp),
        color = MaterialTheme.colorScheme.primary,
        bands = bands,
        values = values,
        minValue = minValue,
        maxValue = maxValue,
        fractionDigits = fractionDigits,
        drawHorizontalGuide = false,
        strokeWidthDp = 3.dp,
    )
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(2.dp)) {
        bands.zip(values).forEachIndexed { index, (hz, value) ->
            EqualizerColumn(
                modifier = Modifier.weight(1f),
                hz = hz,
                value = value,
                minValue = minValue,
                maxValue = maxValue,
                fractionDigits = fractionDigits,
                onValueChange = {
                    onValueChange(index, it)
                },
            )
        }
    }
}

private val removeSecondDecimalRegex = Regex("^([^.]*\\.[^.]*)\\..*$")

@Composable
private fun EqualizerColumn(
    modifier: Modifier,
    hz: UShort,
    value: Short,
    minValue: Short,
    maxValue: Short,
    fractionDigits: Short,
    onValueChange: (Short) -> Unit,
) {
    val (displayedValue, setDisplayedValue) = throttledState(
        value,
        250,
        onValueChange = { onValueChange(it) },
    )

    Column(
        modifier = modifier,
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        EqualizerTextInput(
            modifier = Modifier.fillMaxWidth(),
            hz = hz,
            value = displayedValue,
            minValue = minValue,
            maxValue = maxValue,
            fractionDigits = fractionDigits,
            onValueChange = setDisplayedValue,
        )
        EqualizerBar(
            modifier = Modifier
                .fillMaxWidth()
                .height(260.dp),
            value = displayedValue,
            minValue = minValue,
            maxValue = maxValue,
            fractionDigits = fractionDigits,
            onValueChange = setDisplayedValue,
        )
        Text(
            // Short labels, since as many as ten have to fit side by side
            text = if (hz < 1000u) {
                hz.toString()
            } else {
                BigDecimal(hz.toInt()).divide(BigDecimal(1000)).stripTrailingZeros().toPlainString() + "k"
            },
            style = MaterialTheme.typography.labelSmall,
            maxLines = 1,
        )
    }
}

@Composable
private fun EqualizerTextInput(
    modifier: Modifier = Modifier,
    hz: UShort,
    value: Short,
    minValue: Short,
    maxValue: Short,
    fractionDigits: Short,
    onValueChange: (Short) -> Unit,
) {
    var text by remember(hz, value) {
        mutableStateOf(BigDecimal(value.toInt()).scaleByPowerOfTen(-fractionDigits).toString())
    }
    val matches = removeSecondDecimalRegex.matchEntire(text)
    val reformattedText = if (matches != null) {
        matches.groupValues[1]
    } else {
        text
    }
    BasicTextField(
        modifier = modifier
            .testTag("equalizerInput$hz")
            .clip(RoundedCornerShape(8.dp))
            .background(MaterialTheme.colorScheme.surfaceContainerHighest)
            .padding(vertical = 6.dp),
        textStyle = MaterialTheme.typography.labelMedium.copy(
            color = MaterialTheme.colorScheme.onSurface,
            textAlign = TextAlign.Center,
        ),
        cursorBrush = SolidColor(MaterialTheme.colorScheme.onSurface),
        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.DecimalSigned),
        singleLine = true,
        value = reformattedText,
        onValueChange = {
            text = it
            try {
                val newValue = BigDecimal(it).scaleByPowerOfTen(fractionDigits.toInt()).toShort()
                if (newValue in minValue..maxValue) {
                    onValueChange(newValue)
                }
            } catch (_: NumberFormatException) {
            }
        },
    )
}

/** A vertical slider, filled from the 0dB line towards the value */
@Composable
private fun EqualizerBar(
    modifier: Modifier,
    value: Short,
    minValue: Short,
    maxValue: Short,
    fractionDigits: Short,
    onValueChange: (Short) -> Unit,
) {
    val divisor = 10f.pow(fractionDigits.toInt())
    val currentOnValueChange by rememberUpdatedState(onValueChange)
    val track = MaterialTheme.colorScheme.surfaceContainerHighest
    val fill = MaterialTheme.colorScheme.primary
    val guide = MaterialTheme.colorScheme.outline

    fun valueAt(y: Float, height: Int, padding: Float): Short {
        val fraction = 1f - ((y - padding) / (height - 2 * padding)).coerceIn(0f, 1f)
        return (minValue + fraction * (maxValue - minValue)).roundToInt().toShort()
    }

    Canvas(
        modifier
            .testTag("equalizerSlider")
            .semantics {
                progressBarRangeInfo = ProgressBarRangeInfo(
                    value / divisor,
                    (minValue / divisor)..(maxValue / divisor),
                )
                setProgress {
                    currentOnValueChange((it * divisor).roundToInt().toShort())
                    true
                }
            }
            .pointerInput(minValue, maxValue) {
                detectTapGestures { currentOnValueChange(valueAt(it.y, size.height, 10.dp.toPx())) }
            }
            .pointerInput(minValue, maxValue) {
                detectVerticalDragGestures { change, _ ->
                    change.consume()
                    currentOnValueChange(valueAt(change.position.y, size.height, 10.dp.toPx()))
                }
            },
    ) {
        val padding = 10.dp.toPx()
        val usable = size.height - 2 * padding
        fun yOf(v: Float) = padding + usable * (1f - (v - minValue) / (maxValue - minValue))
        val x = size.width / 2
        val width = 8.dp.toPx()
        val valueY = yOf(value.toFloat())
        val zeroY = yOf(0f.coerceIn(minValue.toFloat(), maxValue.toFloat()))

        drawLine(track, Offset(x, padding), Offset(x, size.height - padding), width, StrokeCap.Round)
        drawLine(fill, Offset(x, zeroY), Offset(x, valueY), width, StrokeCap.Round)
        drawLine(guide, Offset(x - width, zeroY), Offset(x + width, zeroY), 1.dp.toPx())
        drawCircle(fill, 9.dp.toPx(), Offset(x, valueY))
        drawCircle(Color.White, 3.dp.toPx(), Offset(x, valueY))
    }
}

@Preview(showBackground = true)
@Composable
private fun PreviewEqualizer() {
    val bands = listOf<UShort>(100u, 200u, 400u, 800u, 1600u, 3200u, 6400u, 12000u)
    var values by remember { mutableStateOf(listOf<Short>(0, 0, 0, 0, 0, 0, 0, 0)) }
    OpenSCQ30Theme {
        Equalizer(
            bands = bands,
            values = values,
            minValue = -120,
            maxValue = 135,
            fractionDigits = 1,
            onValueChange = { changedIndex, changedValue ->
                values = values.mapIndexed { index, value ->
                    if (index == changedIndex) {
                        changedValue
                    } else {
                        value
                    }
                }
            },
        )
    }
}
