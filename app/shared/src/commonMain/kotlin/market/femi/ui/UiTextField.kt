package market.femi.ui

import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.PressInteraction
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.Icon
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextField
import androidx.compose.material3.TextFieldDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation

fun textSlot(scope: UiScope, block: UiBlock, name: String): (@Composable () -> Unit)? =
    if (block.attr(name) == null) null
    else {
        { Text(scope.word(block, name)) }
    }

fun trailingSlot(scope: UiScope, block: UiBlock): (@Composable () -> Unit)? =
    if (block.blocks("trailing").isEmpty()) null
    else {
        { UiDraw(scope, block.blocks("trailing").flatMap { it.body }) }
    }

fun maxLinesOf(scope: UiScope, block: UiBlock): Int =
    if (scope.amount(block, "max_lines") >= 0.0) scope.amount(block, "max_lines").toInt()
    else Int.MAX_VALUE

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun UiTextField(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    val change = block.blocks("on_change").singleOrNull()
    val onChange = { typed: String ->
        if (change != null) scope.run.fire(change, scope.locals + ("it" to typed))
    }
    val submit = block.blocks("on_submit").singleOrNull()
    val keyboardType =
        if (scope.word(block, "keyboard") == "number") KeyboardType.Number
        else KeyboardType.Unspecified
    val keyboardOptions =
        if (submit == null) KeyboardOptions(keyboardType = keyboardType)
        else KeyboardOptions(keyboardType = keyboardType, imeAction = ImeAction.Done)
    val keyboardActions =
        if (submit == null) KeyboardActions.Default
        else KeyboardActions(onDone = { scope.run.fire(submit, scope.locals) })
    val value = text(scope.eval(block.required("value")))
    val pressed = remember { MutableInteractionSource() }
    val press = block.blocks("on_click").singleOrNull()
    LaunchedEffect(pressed, press) {
        pressed.interactions.collect {
            if (it is PressInteraction.Release && press != null) scope.run.fire(press, scope.locals)
        }
    }
    if (scope.flag(block, "filled"))
        FilledUiTextField(
            scope,
            block,
            value,
            onChange,
            keyboardOptions,
            keyboardActions,
            modifier = modifier,
        )
    else
        OutlinedUiTextField(
            scope,
            block,
            value,
            onChange,
            keyboardOptions,
            keyboardActions,
            pressed,
            modifier = modifier,
        )
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun FilledUiTextField(
    scope: UiScope,
    block: UiBlock,
    value: String,
    onChange: (String) -> Unit,
    keyboardOptions: KeyboardOptions,
    keyboardActions: KeyboardActions,
    modifier: Modifier = Modifier,
) {
    TextField(
        value = value,
        onValueChange = onChange,
        modifier = modifier,
        placeholder = textSlot(scope, block, "placeholder"),
        leadingIcon =
            if (block.attr("icon") == null) null
            else {
                { Icon(iconOf(scope.word(block, "icon")), contentDescription = null) }
            },
        trailingIcon = trailingSlot(scope, block),
        keyboardOptions = keyboardOptions,
        keyboardActions = keyboardActions,
        singleLine = scope.flag(block, "single_line"),
        maxLines = maxLinesOf(scope, block),
        shape =
            if (scope.word(block, "shape") == "") TextFieldDefaults.shape
            else scope.shapeOf(scope.word(block, "shape")),
        colors =
            if (scope.flag(block, "no_indicator")) {
                TextFieldDefaults.colors(
                    focusedIndicatorColor = Color.Transparent,
                    unfocusedIndicatorColor = Color.Transparent,
                    disabledIndicatorColor = Color.Transparent,
                )
            } else {
                TextFieldDefaults.colors()
            },
    )
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun OutlinedUiTextField(
    scope: UiScope,
    block: UiBlock,
    value: String,
    onChange: (String) -> Unit,
    keyboardOptions: KeyboardOptions,
    keyboardActions: KeyboardActions,
    pressed: MutableInteractionSource,
    modifier: Modifier = Modifier,
) {
    val supporting =
        block.attr("supporting") != null && scope.eval(block.required("supporting")) != null
    OutlinedTextField(
        value = value,
        onValueChange = onChange,
        modifier = modifier,
        readOnly = scope.flag(block, "read_only"),
        isError = scope.flag(block, "error"),
        interactionSource = pressed,
        enabled = block.attr("enabled") == null || scope.flag(block, "enabled"),
        label = textSlot(scope, block, "label"),
        placeholder = textSlot(scope, block, "placeholder"),
        supportingText = if (supporting) textSlot(scope, block, "supporting") else null,
        suffix = textSlot(scope, block, "suffix"),
        leadingIcon =
            if (block.attr("icon") == null) null
            else {
                {
                    Icon(
                        iconOf(scope.word(block, "icon")),
                        contentDescription =
                            if (block.attr("icon_description") == null) null
                            else scope.word(block, "icon_description"),
                    )
                }
            },
        trailingIcon = trailingSlot(scope, block),
        keyboardOptions = keyboardOptions,
        keyboardActions = keyboardActions,
        visualTransformation =
            if (scope.flag(block, "password")) PasswordVisualTransformation()
            else VisualTransformation.None,
        singleLine = scope.flag(block, "single_line"),
        maxLines = maxLinesOf(scope, block),
        shape =
            if (scope.word(block, "shape") == "") OutlinedTextFieldDefaults.shape
            else scope.shapeOf(scope.word(block, "shape")),
    )
}
