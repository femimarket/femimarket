@file:OptIn(
    ExperimentalMaterial3Api::class,
    ExperimentalMaterial3ExpressiveApi::class,
    ExperimentalMaterial3AdaptiveApi::class,
    ExperimentalLayoutApi::class,
    ExperimentalFoundationApi::class,
)

package market.femi.ui

import androidx.compose.material3.SwitchDefaults
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Checkbox
import androidx.compose.material3.DatePicker
import androidx.compose.material3.DatePickerDialog
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.RadioButton
import androidx.compose.material3.SelectableDates
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderState
import androidx.compose.material3.Switch
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TimeInput
import androidx.compose.material3.TimePicker
import androidx.compose.material3.TimePickerDialog
import androidx.compose.material3.TimePickerDialogDefaults
import androidx.compose.material3.TimePickerDisplayMode
import androidx.compose.material3.VerticalSlider
import androidx.compose.material3.adaptive.ExperimentalMaterial3AdaptiveApi
import androidx.compose.material3.rememberDatePickerState
import androidx.compose.material3.rememberTimePickerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp

@Composable
fun DrawTimePicker(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    // The minutes of the day, 0 to 1439: the picker cannot be made with a time outside the day.
    val initial = scope.amount(block, "value").toInt().coerceIn(0, 1439)
    val picker =
        rememberTimePickerState(
            initialHour = initial / 60,
            initialMinute = initial % 60,
            is24Hour = true,
        )
    LaunchedEffect(picker.hour, picker.minute) {
        scope.fireWith(
            block,
            "on_change",
            (picker.hour * MINUTES_PER_HOUR + picker.minute).toDouble(),
        )
    }
    if (scope.flag(block, "input"))
        TimeInput(state = picker, modifier = scope.modifier(block, modifier))
    else TimePicker(state = picker, modifier = scope.modifier(block, modifier))
}

@Composable
fun DrawTimeModeToggle(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    TimePickerDialogDefaults.DisplayModeToggle(
        displayMode =
            if (scope.flag(block, "input")) TimePickerDisplayMode.Input
            else TimePickerDisplayMode.Picker,
        onDisplayModeChange = { scope.fireWith(block, "on_change", !scope.flag(block, "input")) },
        modifier = scope.modifier(block, modifier),
    )
}

@Composable
internal fun DrawTimePickerDialog(scope: UiScope, block: UiBlock) {
    if (scope.flag(block, "visible")) {
        TimePickerDialog(
            onDismissRequest = { scope.fire(block, "on_dismiss") },
            confirmButton = {
                TextButton(onClick = { scope.fire(block, "on_confirm") }) {
                    Text(
                        if (block.attr("confirm_label") == null) "Done"
                        else scope.shown(block, "confirm_label"),
                    )
                }
            },
            title = { Text(if (block.attr("title") == null) "" else scope.shown(block, "title")) },
        ) {
            UiDraw(scope, block.body)
        }
    }
}

@Composable
fun DrawDatePicker(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    // The day picked, in ms: one not given, or that is no number, is none.
    val selected = (scope.given(block, "value") as? Number)?.toLong()
    val min = scope.amount(block, "min")
    val max = scope.amount(block, "max")
    val picker =
        rememberDatePickerState(
            initialSelectedDateMillis = selected,
            initialDisplayedMonthMillis =
                if (scope.amount(block, "display") >= 0.0) scope.amount(block, "display").toLong()
                else selected,
            selectableDates =
                object : SelectableDates {
                    override fun isSelectableDate(utcTimeMillis: Long): Boolean =
                        (min < 0.0 || utcTimeMillis >= min.toLong()) &&
                            (max < 0.0 || utcTimeMillis <= max.toLong())
                },
        )
    LaunchedEffect(picker.selectedDateMillis) {
        val millis = picker.selectedDateMillis
        scope.fireWith(block, "on_change", if (millis == null) null else millis.toDouble())
    }
    if (scope.flag(block, "plain")) {
        DatePicker(
            state = picker,
            modifier = scope.modifier(block, modifier),
            title = null,
            headline = null,
            showModeToggle = false,
        )
    } else {
        DatePicker(state = picker, modifier = scope.modifier(block, modifier))
    }
}

@Composable
fun DrawDatePickerDialog(scope: UiScope, block: UiBlock) {
    if (scope.flag(block, "visible")) {
        val picker =
            rememberDatePickerState(
                initialSelectedDateMillis = (scope.given(block, "value") as? Number)?.toLong(),
            )
        DatePickerDialog(
            onDismissRequest = { scope.fire(block, "on_dismiss") },
            confirmButton = {
                TextButton(
                    enabled = picker.selectedDateMillis != null,
                    onClick = {
                        val millis = picker.selectedDateMillis
                        if (millis != null) scope.fireWith(block, "on_confirm", millis.toDouble())
                    },
                ) {
                    Text("OK")
                }
            },
            dismissButton = {
                TextButton(onClick = { scope.fire(block, "on_dismiss") }) { Text("Cancel") }
            },
        ) {
            DatePicker(
                state = picker,
                title = {
                    Text(
                        text = if (block.attr("title") == null) "" else scope.shown(block, "title"),
                        modifier = Modifier.padding(start = 24.dp, end = 12.dp, top = 16.dp),
                    )
                },
            )
        }
    }
}

@Composable
fun DrawSlider(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    val description = if (block.attr("description") == null) "" else scope.shown(block, "description")
    Slider(
        value = scope.amount(block, "value").toFloat(),
        onValueChange = { scope.fireWith(block, "on_change", it.toDouble()) },
        // A max that is not over the min (or a range that failed) is the min and one more.
        valueRange = scope.amount(block, "min").toFloat()..(if (scope.amount(block, "max") > scope.amount(block, "min")) scope.amount(block, "max") else scope.amount(block, "min") + 1.0).toFloat(),
        steps =
            if (scope.amount(block, "steps") >= 0.0) scope.amount(block, "steps").toInt() else 0,
        enabled = block.attr("enabled") == null || scope.flag(block, "enabled"),
        modifier =
            if (description == "") scope.modifier(block, modifier)
            else
                scope.modifier(block, modifier).semantics {
                    contentDescription = description
                },
    )
}

@Composable
fun DrawVerticalSlider(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    val slider = remember { SliderState() }
    val value = scope.amount(block, "value").toFloat()
    slider.onValueChange = { scope.fireWith(block, "on_change", it.toDouble()) }
    LaunchedEffect(value) { slider.value = value }
    VerticalSlider(state = slider, modifier = scope.modifier(block, modifier))
}

@Composable
fun DrawSwitch(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    Switch(
        checked = scope.flag(block, "checked"),
        onCheckedChange =
            if (block.blocks("on_change").isEmpty()) null
            else {
                { scope.fireWith(block, "on_change", it) }
            },
        colors =
            SwitchDefaults.colors(
                checkedTrackColor = scope.colorAttr(block, "checked_track_color", SwitchDefaults.colors().checkedTrackColor),
                uncheckedTrackColor = scope.colorAttr(block, "unchecked_track_color", SwitchDefaults.colors().uncheckedTrackColor),
                uncheckedBorderColor = scope.colorAttr(block, "unchecked_border_color", SwitchDefaults.colors().uncheckedBorderColor),
            ),
        modifier = scope.modifier(block, modifier),
    )
}

@Composable
fun DrawRadioButton(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    RadioButton(
        selected = scope.flag(block, "selected"),
        onClick = null,
        modifier = scope.modifier(block, modifier),
    )
}

@Composable
fun DrawCheckbox(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    Checkbox(
        checked = scope.flag(block, "checked"),
        onCheckedChange =
            if (block.blocks("on_change").isEmpty()) null
            else {
                { scope.fireWith(block, "on_change", it) }
            },
        modifier = scope.modifier(block, modifier),
    )
}
