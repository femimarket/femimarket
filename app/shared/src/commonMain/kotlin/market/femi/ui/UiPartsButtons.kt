@file:OptIn(
    ExperimentalMaterial3Api::class,
    ExperimentalMaterial3ExpressiveApi::class,
    ExperimentalMaterial3AdaptiveApi::class,
    ExperimentalLayoutApi::class,
    ExperimentalFoundationApi::class,
)

package market.femi.ui

import androidx.compose.ui.graphics.Color
import androidx.compose.material3.SuggestionChipDefaults
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ButtonGroupDefaults
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.ExtendedFloatingActionButton
import androidx.compose.material3.FilledIconButton
import androidx.compose.material3.FilledIconToggleButton
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FloatingActionButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.OutlinedIconButton
import androidx.compose.material3.InputChip
import androidx.compose.material3.LocalMinimumInteractiveComponentSize
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.IconToggleButton
import androidx.compose.material3.OutlinedToggleButton
import androidx.compose.material3.ToggleButton
import androidx.compose.material3.ToggleButtonDefaults
import androidx.compose.material3.SuggestionChip
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.adaptive.ExperimentalMaterial3AdaptiveApi
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

@Composable
fun DrawButton(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    Button(
        onClick = { scope.fire(block, "on_click") },
        enabled = block.attr("enabled") == null || scope.flag(block, "enabled"),
        modifier = scope.modifier(block, modifier),
    ) {
        if (scope.flag(block, "spinner")) {
            CircularProgressIndicator(modifier = Modifier.size(20.dp), strokeWidth = 2.dp)
        } else {
            if (scope.word(block, "icon") != "")
                Icon(iconOf(scope.word(block, "icon")), contentDescription = null)
            Text(text(scope.eval(block.required("label"))))
        }
    }
}

@Composable
fun DrawTextButton(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    TextButton(
        onClick = { scope.fire(block, "on_click") },
        enabled = block.attr("enabled") == null || scope.flag(block, "enabled"),
        modifier = scope.modifier(block, modifier),
    ) {
        if (scope.flag(block, "spinner")) {
            CircularProgressIndicator(modifier = Modifier.size(20.dp), strokeWidth = 2.dp)
        } else {
            if (scope.word(block, "icon") != "")
                Icon(iconOf(scope.word(block, "icon")), contentDescription = null)
            Text(
                text(scope.eval(block.required("label"))),
                style =
                    if (scope.word(block, "style") == "")
                        androidx.compose.material3.LocalTextStyle.current
                    else scope.style(block),
            )
        }
    }
}

@Composable
fun DrawOutlinedButton(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    OutlinedButton(
        onClick = { scope.fire(block, "on_click") },
        enabled = block.attr("enabled") == null || scope.flag(block, "enabled"),
        modifier = scope.modifier(block, modifier),
    ) {
        if (scope.word(block, "icon") != "")
            Icon(iconOf(scope.word(block, "icon")), contentDescription = null)
        Text(text(scope.eval(block.required("label"))))
    }
}

@Composable
fun DrawIconButton(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    // checked = expr makes it Material's icon toggle button: the tap fires on_click, the page's state sets checked.
    // With filled, Material's filled toggle: a checked one is filled with the primary colour.
    if (block.attr("checked") != null && scope.flag(block, "filled")) {
        val checked = scope.flag(block, "checked")
        FilledIconToggleButton(
            checked = checked,
            onCheckedChange = { scope.fire(block, "on_click") },
            enabled = block.attr("enabled") == null || scope.flag(block, "enabled"),
            modifier = scope.modifier(block, modifier),
            shapes = IconButtonDefaults.toggleableShapes(),
        ) {
            Icon(
                iconOf(scope.word(block, if (checked && block.attr("checked_icon") != null) "checked_icon" else "icon")),
                contentDescription =
                    if (block.attr("description") == null) null
                    else scope.word(block, "description"),
            )
        }
    } else if (block.attr("checked") != null) {
        val checked = scope.flag(block, "checked")
        IconToggleButton(
            checked = checked,
            onCheckedChange = { scope.fire(block, "on_click") },
            enabled = block.attr("enabled") == null || scope.flag(block, "enabled"),
            modifier = scope.modifier(block, modifier),
            shapes = IconButtonDefaults.toggleableShapes(),
        ) {
            Icon(
                iconOf(scope.word(block, if (checked && block.attr("checked_icon") != null) "checked_icon" else "icon")),
                contentDescription =
                    if (block.attr("description") == null) null
                    else scope.word(block, "description"),
            )
        }
    } else if (scope.flag(block, "filled")) {
        FilledIconButton(
            onClick = { scope.fire(block, "on_click") },
            enabled = block.attr("enabled") == null || scope.flag(block, "enabled"),
            modifier = scope.modifier(block, modifier),
            shapes = IconButtonDefaults.shapes(),
        ) {
            Icon(
                iconOf(scope.word(block, "icon")),
                contentDescription =
                    if (block.attr("description") == null) null
                    else scope.word(block, "description"),
            )
        }
    } else if (scope.flag(block, "outlined")) {
        OutlinedIconButton(
            onClick = { scope.fire(block, "on_click") },
            enabled = block.attr("enabled") == null || scope.flag(block, "enabled"),
            modifier = scope.modifier(block, modifier),
            shapes = IconButtonDefaults.shapes(),
        ) {
            Icon(
                iconOf(scope.word(block, "icon")),
                contentDescription =
                    if (block.attr("description") == null) null
                    else scope.word(block, "description"),
            )
        }
    } else {
        IconButton(
            onClick = { scope.fire(block, "on_click") },
            enabled = block.attr("enabled") == null || scope.flag(block, "enabled"),
            modifier = scope.modifier(block, modifier),
        ) {
            Icon(
                iconOf(scope.word(block, "icon")),
                contentDescription =
                    if (block.attr("description") == null) null
                    else scope.word(block, "description"),
            )
        }
    }
}

// A row of toggle_buttons and buttons; connected = true joins them with Material's connected shapes.
@Composable
fun DrawButtonGroup(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    val buttons = block.body.filterIsInstance<UiBlock>().filter { it.kind in setOf("toggle_button", "button") }
    val connected = scope.flag(block, "connected")
    Row(
        modifier = scope.modifier(block, modifier),
        horizontalArrangement =
            if (connected) Arrangement.spacedBy(ButtonGroupDefaults.ConnectedSpaceBetween)
            else ButtonGroupDefaults.HorizontalArrangement,
    ) {
        for ((position, button) in buttons.withIndex()) {
            val shapes =
                when {
                    !connected -> ToggleButtonDefaults.shapes()
                    position == 0 -> ButtonGroupDefaults.connectedLeadingButtonShapes()
                    position == buttons.size - 1 -> ButtonGroupDefaults.connectedTrailingButtonShapes()
                    else -> ButtonGroupDefaults.connectedMiddleButtonShapes()
                }
            val place = scope.modifier(button, scope.rowPlace(button, this))
            val enabled = button.attr("enabled") == null || scope.flag(button, "enabled")
            val content: @Composable androidx.compose.foundation.layout.RowScope.() -> Unit = {
                if (scope.word(button, "icon") != "")
                    Icon(
                        iconOf(scope.word(button, "icon")),
                        contentDescription =
                            if (button.attr("description") == null) null
                            else scope.word(button, "description"),
                    )
                if (scope.word(button, "icon") != "" && button.attr("label") != null)
                    androidx.compose.foundation.layout.Spacer(Modifier.size(ButtonDefaults.IconSpacing))
                if (button.attr("label") != null) Text(text(scope.eval(button.required("label"))))
            }
            if (button.kind == "button")
                Button(
                    onClick = { scope.fire(button, "on_click") },
                    enabled = enabled,
                    shape = shapes.shape,
                    modifier = place,
                    content = content,
                )
            else if (scope.flag(button, "outlined"))
                OutlinedToggleButton(
                    checked = scope.flag(button, "checked"),
                    onCheckedChange = { scope.fire(button, "on_click") },
                    enabled = enabled,
                    shapes = shapes,
                    modifier = place,
                    content = content,
                )
            else
                ToggleButton(
                    checked = scope.flag(button, "checked"),
                    onCheckedChange = { scope.fire(button, "on_click") },
                    enabled = enabled,
                    shapes = shapes,
                    modifier = place,
                    content = content,
                )
        }
    }
}

@Composable
fun DrawFab(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    FloatingActionButton(
        onClick = { scope.fire(block, "on_click") },
        modifier = scope.modifier(block, modifier),
    ) {
        Icon(
            iconOf(scope.word(block, "icon")),
            contentDescription =
                if (block.attr("description") == null) null else scope.word(block, "description"),
        )
    }
}

@Composable
fun DrawExtendedFab(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    val label = text(scope.eval(block.required("label")))
    ExtendedFloatingActionButton(
        onClick = { scope.fire(block, "on_click") },
        icon = { Icon(iconOf(scope.word(block, "icon")), contentDescription = null) },
        text = { Text(label) },
        modifier = scope.modifier(block, modifier).semantics { contentDescription = label },
    )
}

@Composable
fun DrawAssistChip(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    AssistChip(
        onClick = { scope.fire(block, "on_click") },
        label = { Text(text(scope.eval(block.required("label")))) },
        leadingIcon =
            if (block.attr("icon") == null) null
            else {
                { Icon(iconOf(scope.word(block, "icon")), contentDescription = null) }
            },
        modifier = scope.modifier(block, modifier),
    )
}

@Composable
fun DrawFilterChip(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    FilterChip(
        selected = scope.flag(block, "selected"),
        onClick = { scope.fire(block, "on_click") },
        label = {
            if (block.attr("label") != null) Text(text(scope.eval(block.required("label"))))
            else Row { UiDraw(scope, block.blocks("label").flatMap { it.body }) }
        },
        trailingIcon =
            if (block.attr("icon") == null) null
            else {
                { Icon(iconOf(scope.word(block, "icon")), contentDescription = null) }
            },
        modifier = scope.modifier(block, modifier),
    )
}

@Composable
fun DrawInputChip(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    InputChip(
        selected = block.attr("selected") == null || scope.flag(block, "selected"),
        onClick = { scope.fire(block, "on_click") },
        label = {
            Text(
                text(scope.eval(block.required("label"))),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
                modifier =
                    if (scope.amount(block, "label_width_max") >= 0.0)
                        Modifier.widthIn(max = scope.amount(block, "label_width_max").dp)
                    else Modifier,
            )
        },
        trailingIcon =
            if (block.attr("icon") == null) null
            else {
                {
                    Icon(
                        iconOf(scope.word(block, "icon")),
                        contentDescription =
                            if (block.attr("description") == null) null
                            else scope.word(block, "description"),
                    )
                }
            },
        modifier = scope.modifier(block, modifier),
    )
}

@Composable
fun DrawSuggestionChip(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    CompositionLocalProvider(LocalMinimumInteractiveComponentSize provides Dp.Unspecified) {
        SuggestionChip(
            onClick = { scope.fire(block, "on_click") },
            border =
                if (block.attr("outline_width") == null) SuggestionChipDefaults.suggestionChipBorder(enabled = true)
                else if (scope.amount(block, "outline_width") == 0.0) null
                else BorderStroke(scope.amount(block, "outline_width").dp, scope.colorOf(scope.word(block, "outline_color"))),
            colors =
                SuggestionChipDefaults.suggestionChipColors(
                    containerColor = scope.colorAttr(block, "container_color", Color.Transparent),
                ),
            label = {
                Text(
                    text = text(scope.eval(block.required("label"))),
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            },
            modifier = scope.modifier(block, modifier),
        )
    }
}
