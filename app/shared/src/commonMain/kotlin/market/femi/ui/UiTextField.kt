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
import androidx.compose.ui.text.input.TransformedText
import androidx.compose.ui.text.input.OffsetMapping
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import io.ktor.client.request.get
import io.ktor.client.statement.readRawBytes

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
    // fallback_fonts as on a text: a letter in a font's ranges is drawn in that font, fetched once it is needed.
    val fallbacks =
        if (block.attr("fallback_fonts") == null) emptyList()
        else
            (scope.eval(block.required("fallback_fonts")) as List<*>).map { fallback ->
                text(scope.get(fallback, "url")) to
                    text(scope.get(fallback, "ranges")).split(" ").map { range ->
                        range.substringBefore("-").toInt(16)..range.substringAfter("-").toInt(16)
                    }
            }
    val needed = fallbacks.filter { (_, ranges) -> value.any { letter -> ranges.any { letter.code in it } } }.map { it.first }
    LaunchedEffect(needed) {
        for (url in needed) if (loadedFonts[url] == null)
            try {
                loadedFonts[url] = fontFamilyOf(url, scope.run.state.http.client.get(url).readRawBytes())
            } catch (e: kotlin.coroutines.cancellation.CancellationException) {
                throw e
            } catch (e: Throwable) {
                scope.run.state.logger.e(e) { "[UiTextField] the font $url did not load" }
            }
    }
    TextField(
        value = value,
        onValueChange = onChange,
        modifier = modifier,
        visualTransformation =
            if (fallbacks.isEmpty()) VisualTransformation.None
            else
                VisualTransformation { typed ->
                    TransformedText(
                        buildAnnotatedString {
                            append(typed)
                            var start = 0
                            while (start < typed.length) {
                                val font = fallbacks.firstOrNull { (_, ranges) -> ranges.any { typed[start].code in it } }?.let { loadedFonts[it.first] }
                                var end = start + 1
                                while (end < typed.length && fallbacks.firstOrNull { (_, ranges) -> ranges.any { typed[end].code in it } }?.let { loadedFonts[it.first] } == font) end += 1
                                if (font != null) addStyle(SpanStyle(fontFamily = font), start, end)
                                start = end
                            }
                        },
                        OffsetMapping.Identity,
                    )
                },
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
        textStyle = scope.style(block),
        shape =
            if (scope.word(block, "shape") == "") TextFieldDefaults.shape
            else scope.shapeOf(scope.word(block, "shape")),
        colors =
            // bare: no box, no underline, the page itself is the field.
            if (scope.flag(block, "bare")) {
                TextFieldDefaults.colors(
                    focusedContainerColor = Color.Transparent,
                    unfocusedContainerColor = Color.Transparent,
                    disabledContainerColor = Color.Transparent,
                    focusedIndicatorColor = Color.Transparent,
                    unfocusedIndicatorColor = Color.Transparent,
                    disabledIndicatorColor = Color.Transparent,
                )
            } else if (scope.flag(block, "no_indicator")) {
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
