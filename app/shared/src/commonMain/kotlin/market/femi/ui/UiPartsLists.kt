@file:OptIn(
    ExperimentalMaterial3Api::class,
    ExperimentalMaterial3ExpressiveApi::class,
    ExperimentalMaterial3AdaptiveApi::class,
    ExperimentalLayoutApi::class,
    ExperimentalFoundationApi::class,
)

package market.femi.ui

import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.ExposedDropdownMenuBox
import androidx.compose.material3.ExposedDropdownMenuDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.ListItem
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MenuAnchorType
import androidx.compose.material3.OutlinedCard
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SegmentedListItem
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.SwipeToDismissBox
import androidx.compose.material3.SwipeToDismissBoxValue
import androidx.compose.material3.Text
import androidx.compose.material3.adaptive.ExperimentalMaterial3AdaptiveApi
import androidx.compose.material3.adaptive.layout.AnimatedPane
import androidx.compose.material3.adaptive.layout.ListDetailPaneScaffold
import androidx.compose.material3.adaptive.navigation.rememberListDetailPaneScaffoldNavigator
import androidx.compose.material3.rememberSwipeToDismissBoxState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.DpOffset
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch

@Composable
fun DrawSegmentedRow(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    val buttons = block.blocks("segmented_button")
    SingleChoiceSegmentedButtonRow(modifier = scope.modifier(block, modifier)) {
        for ((position, button) in buttons.withIndex()) {
            val click = button.blocks("on_click").singleOrNull()
            SegmentedButton(
                selected = truth(scope.eval(button.required("selected"))),
                onClick = { if (click != null) scope.run.fire(click, scope.locals) },
                shape =
                    SegmentedButtonDefaults.itemShape(
                        index = position,
                        count = buttons.size,
                    ),
                enabled =
                    button.attr("enabled") == null || truth(scope.eval(button.required("enabled"))),
                // The row's border_color, active_container_color, inactive_container_color, active_content_color and
                // inactive_content_color, each else Material's own.
                colors =
                    SegmentedButtonDefaults.colors(
                        activeBorderColor = scope.colorAttr(block, "border_color", SegmentedButtonDefaults.colors().activeBorderColor),
                        inactiveBorderColor = scope.colorAttr(block, "border_color", SegmentedButtonDefaults.colors().inactiveBorderColor),
                        activeContainerColor = scope.colorAttr(block, "active_container_color", SegmentedButtonDefaults.colors().activeContainerColor),
                        inactiveContainerColor = scope.colorAttr(block, "inactive_container_color", SegmentedButtonDefaults.colors().inactiveContainerColor),
                        activeContentColor = scope.colorAttr(block, "active_content_color", SegmentedButtonDefaults.colors().activeContentColor),
                        inactiveContentColor = scope.colorAttr(block, "inactive_content_color", SegmentedButtonDefaults.colors().inactiveContentColor),
                    ),
                label = { Text(text(scope.eval(button.required("label")))) },
            )
        }
    }
}

@Composable
fun DrawDropdown(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    val expanded = scope.flag(block, "expanded")
    ExposedDropdownMenuBox(
        expanded = expanded,
        onExpandedChange = { opened -> scope.fireWith(block, "on_expand", opened) },
    ) {
        OutlinedTextField(
            value = text(scope.eval(block.required("value"))),
            onValueChange = {},
            readOnly = true,
            label =
                if (block.attr("label") == null) null
                else {
                    { Text(scope.word(block, "label")) }
                },
            placeholder =
                if (block.attr("placeholder") == null) null
                else {
                    { Text(scope.word(block, "placeholder")) }
                },
            supportingText =
                if (block.attr("supporting") == null) null
                else {
                    { Text(scope.word(block, "supporting")) }
                },
            leadingIcon =
                if (block.attr("icon") == null) null
                else {
                    { Icon(iconOf(scope.word(block, "icon")), contentDescription = null) }
                },
            singleLine = scope.flag(block, "single_line"),
            modifier =
                Modifier.menuAnchor(MenuAnchorType.PrimaryNotEditable)
                    .then(scope.modifier(block, modifier)),
            trailingIcon = {
                ExposedDropdownMenuDefaults.TrailingIcon(expanded = expanded)
            },
        )
        ExposedDropdownMenu(
            expanded = expanded,
            onDismissRequest = { scope.fireWith(block, "on_expand", false) },
        ) {
            UiDraw(scope, block.body)
        }
    }
}

@Composable
fun DrawMenu(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    DropdownMenu(
        expanded = scope.flag(block, "expanded"),
        onDismissRequest = { scope.fire(block, "on_dismiss") },
        // anchor_x and anchor_y move where the menu opens from its parent's bottom-left corner, in dp; either may be negative.
        offset =
            DpOffset(
                if (block.attr("anchor_x") == null) 0.dp else number(scope.eval(block.required("anchor_x"))).dp,
                if (block.attr("anchor_y") == null) 0.dp else number(scope.eval(block.required("anchor_y"))).dp,
            ),
        modifier = scope.modifier(block, modifier),
    ) {
        UiDraw(scope, block.body)
    }
}

@Composable
fun DrawItem(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    DropdownMenuItem(
        text = { Text(text(scope.eval(block.required("label")))) },
        onClick = { scope.fire(block, "on_click") },
        leadingIcon =
            if (block.attr("icon") == null) null
            else {
                { Icon(iconOf(scope.word(block, "icon")), contentDescription = null) }
            },
        trailingIcon =
            if (block.attr("trailing_icon") == null) null
            else {
                { Icon(iconOf(scope.word(block, "trailing_icon")), contentDescription = null) }
            },
        modifier = scope.modifier(block, modifier),
    )
}

@Composable
fun DrawListItem(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    ListItem(
        headlineContent = { UiSlot(scope, block, "headline") },
        modifier = scope.modifier(block, modifier, clicks = true),
        overlineContent =
            if (block.attr("overline") == null && block.blocks("overline").isEmpty()) null
            else {
                { UiSlot(scope, block, "overline") }
            },
        supportingContent =
            if (block.attr("supporting") == null && block.blocks("supporting").isEmpty()) null
            else {
                { UiSlot(scope, block, "supporting") }
            },
        leadingContent =
            if (block.blocks("leading").isEmpty()) null
            else {
                { UiDraw(scope, slot(block, "leading")) }
            },
        trailingContent =
            if (block.attr("trailing") == null && block.blocks("trailing").isEmpty()) null
            else {
                { UiSlot(scope, block, "trailing") }
            },
        colors =
            ListItemDefaults.colors(
                containerColor = scope.colorAttr(block, "color", ListItemDefaults.containerColor),
            ),
        tonalElevation =
            if (scope.amount(block, "tonal") >= 0.0) scope.amount(block, "tonal").dp
            else ListItemDefaults.Elevation,
    )
}

@Composable
fun DrawSegmentedListItem(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    val shapes =
        ListItemDefaults.segmentedShapes(
            index = scope.amount(block, "index").toInt(),
            count = scope.amount(block, "count").toInt(),
        )
    val colors =
        if (block.attr("color") == null) ListItemDefaults.segmentedColors()
        else
            ListItemDefaults.segmentedColors(
                containerColor = scope.colorOf(scope.word(block, "color")),
            )
    val overline = optionalSlot(scope, block, "overline")
    val supporting = optionalSlot(scope, block, "supporting")
    val leading: (@Composable () -> Unit)? =
        if (block.blocks("leading").isEmpty()) null
        else {
            { UiDraw(scope, slot(block, "leading")) }
        }
    val trailing = optionalSlot(scope, block, "trailing")
    if (block.attr("checked") != null) {
        SegmentedListItem(
            checked = scope.flag(block, "checked"),
            onCheckedChange = { scope.fireWith(block, "on_change", it) },
            shapes = shapes,
            colors = colors,
            enabled = block.attr("enabled") == null || scope.flag(block, "enabled"),
            modifier = scope.modifier(block, modifier),
            overlineContent = overline,
            supportingContent = supporting,
            leadingContent = leading,
            trailingContent = trailing,
        ) {
            UiSlot(scope, block, "headline")
        }
    } else {
        SegmentedListItem(
            onClick = { scope.fire(block, "on_click") },
            shapes = shapes,
            colors = colors,
            enabled = block.attr("enabled") == null || scope.flag(block, "enabled"),
            modifier = scope.modifier(block, modifier),
            overlineContent = overline,
            supportingContent = supporting,
            leadingContent = leading,
            trailingContent = trailing,
        ) {
            UiSlot(scope, block, "headline")
        }
    }
}

@Composable
fun DrawLazyColumn(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    val named = block.attr("name")
    val listState =
        if (named == null) rememberLazyListState()
        else {
            val name = text(scope.eval(named))
            remember(name) { scope.run.lists.getOrPut(name) { LazyListState() } }
        }
    LazyColumn(
        state = listState,
        modifier = scope.modifier(block, modifier),
        contentPadding =
            PaddingValues(
                start =
                    if (scope.amount(block, "padding_start") >= 0.0)
                        scope.amount(block, "padding_start").dp
                    else 0.dp,
                end =
                    if (scope.amount(block, "padding_end") >= 0.0)
                        scope.amount(block, "padding_end").dp
                    else 0.dp,
                top =
                    if (scope.amount(block, "padding_top") >= 0.0)
                        scope.amount(block, "padding_top").dp
                    else 0.dp,
                bottom =
                    if (scope.amount(block, "padding_bottom") >= 0.0)
                        scope.amount(block, "padding_bottom").dp
                    else 0.dp,
            ),
        verticalArrangement =
            if (scope.word(block, "spaced_by") == "segmented")
                Arrangement.spacedBy(ListItemDefaults.SegmentedGap)
            else if (scope.amount(block, "spaced_by") >= 0.0)
                Arrangement.spacedBy(scope.amount(block, "spaced_by").dp)
            else Arrangement.Top,
    ) {
        uiLazyListScope(this, scope, block.body)
    }
}

@Composable
fun DrawListDetail(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    val navigator = rememberListDetailPaneScaffoldNavigator<Long>()
    val wide = navigator.scaffoldDirective.maxHorizontalPartitions > 1
    val into = block.attr("into")
    if (into != null) {
        val key = text(scope.eval(into))
        SideEffect { if (scope.run.values[key] != wide) scope.run.values[key] = wide }
    }
    ListDetailPaneScaffold(
        directive = navigator.scaffoldDirective,
        value = navigator.scaffoldValue,
        modifier = scope.modifier(block, modifier),
        listPane = { AnimatedPane { UiDraw(scope, slot(block, "list")) } },
        detailPane = { AnimatedPane { UiDraw(scope, slot(block, "detail")) } },
    )
}

@Composable
fun DrawSwipeRow(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    val swipe = rememberSwipeToDismissBoxState()
    val coroutine = rememberCoroutineScope()
    SwipeToDismissBox(
        state = swipe,
        modifier = scope.modifier(block, modifier),
        onDismiss = { direction ->
            if (direction == SwipeToDismissBoxValue.StartToEnd) scope.fire(block, "on_start_to_end")
            else scope.fire(block, "on_end_to_start")
            coroutine.launch { swipe.reset() }
        },
        backgroundContent = {
            UiDraw(
                scope.with(
                    "start_to_end",
                    swipe.dismissDirection == SwipeToDismissBoxValue.StartToEnd,
                ),
                slot(block, "background"),
            )
        },
    ) {
        UiDraw(scope, block.body)
    }
}

@Composable
fun DrawOutlinedCard(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    OutlinedCard(modifier = scope.modifier(block, modifier)) {
        UiDrawChildren(scope, block.body) { s, b -> s.columnPlace(b, this) }
    }
}
