package market.femi.ui

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.text.input.clearText
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.Clear
import androidx.compose.material.icons.filled.Search
import androidx.compose.material3.AppBarWithSearch
import androidx.compose.material3.ExpandedDockedSearchBar
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SearchBarDefaults
import androidx.compose.material3.SearchBarValue
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.rememberSearchBarState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.navigation3.ui.LocalNavAnimatedContentScope
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.text.style.TextOverflow
import kotlinx.coroutines.launch

val SLOTS =
    setOf(
        "arg",
        "record",
        "state",
        "load",
        "steps",
        "transition",
        "top_app_bar",
        "app_bar_with_search",
        "bottom_bar",
        "floating_action_button",
        "horizontal_floating_toolbar",
        "vertical_floating_toolbar",
        "snackbar_host",
        "below",
        "actions",
        "navigation",
        "leading",
        "trailing",
        "headline",
        "supporting",
        "overline",
        "content",
        "confirm",
        "dismiss",
        "background",
        "list",
        "detail",
        "else",
        "segmented_button",
        "toggle_button",
        "label",
        "engine",
        "colors",
        "typography",
        "results",
    )

@Composable
fun UiDraw(scope: UiScope, nodes: List<UiNode>) = UiDrawChildren(scope, nodes) { _, _ -> Modifier }

@Composable
fun UiDrawChildren(scope: UiScope, nodes: List<UiNode>, place: (UiScope, UiBlock) -> Modifier) {
    for (node in nodes) if (node is UiBlock)
        when (node.kind) {
            "if" ->
                if (scope.flag(node, "when"))
                    UiDrawChildren(
                        scope,
                        node.body.filterNot { it is UiBlock && it.kind == "else" },
                        place,
                    )
                else
                    for (otherwise in node.blocks("else")) UiDrawChildren(
                        scope,
                        otherwise.body,
                        place,
                    )
            "for" -> {
                val over = scope.rows(node, "over")
                val name = scope.word(node, "as")
                for (position in 0 until scope.size(over)) UiDrawChildren(
                    scope.with(name, scope.item(over, position)),
                    node.body,
                    place,
                )
            }
            else -> UiDrawBlock(scope, node, place(scope, node))
        }
}

val PARTS: Map<String, @Composable (UiScope, UiBlock, Modifier) -> Unit> =
    mapOf(
        "effect" to { scope, block, _ -> DrawEffect(scope, block) },
        "screen" to { scope, block, _ -> DrawScreen(scope, block) },
        "scaffold" to { scope, block, modifier -> DrawScaffold(scope, block, modifier) },
        "column" to { scope, block, modifier -> DrawColumn(scope, block, modifier) },
        "row" to { scope, block, modifier -> DrawRow(scope, block, modifier) },
        "flow_row" to { scope, block, modifier -> DrawFlowRow(scope, block, modifier) },
        "box" to { scope, block, modifier -> DrawBox(scope, block, modifier) },
        "surface" to { scope, block, modifier -> DrawSurface(scope, block, modifier) },
        "spacer" to { scope, block, modifier -> DrawSpacer(scope, block, modifier) },
        "divider" to { scope, block, modifier -> DrawDivider(scope, block, modifier) },
        "text" to { scope, block, modifier -> DrawText(scope, block, modifier) },
        "markdown" to { scope, block, modifier -> DrawMarkdown(scope, block, modifier) },
        "text_field" to { scope, block, modifier -> DrawTextField(scope, block, modifier) },
        "icon" to { scope, block, modifier -> DrawIcon(scope, block, modifier) },
        "badge" to { scope, block, modifier -> DrawBadge(scope, block, modifier) },
        "progress" to { scope, block, modifier -> DrawProgress(scope, block, modifier) },
        "bars" to { scope, block, modifier -> DrawBars(scope, block, modifier) },
        "arc" to { scope, block, modifier -> DrawArc(scope, block, modifier) },
        "spinner" to { scope, block, modifier -> DrawSpinner(scope, block, modifier) },
        "image" to { scope, block, modifier -> DrawImage(scope, block, modifier) },
        "video" to { scope, block, modifier -> DrawVideo(scope, block, modifier) },
        "video_engine" to { scope, block, modifier -> DrawVideoEngine(scope, block, modifier) },
        "carousel" to { scope, block, modifier -> DrawCarousel(scope, block, modifier) },
        "embed" to { scope, block, _ -> DrawEmbed(scope, block) },
        "button" to { scope, block, modifier -> DrawButton(scope, block, modifier) },
        "text_button" to { scope, block, modifier -> DrawTextButton(scope, block, modifier) },
        "outlined_button" to
            { scope, block, modifier ->
                DrawOutlinedButton(scope, block, modifier)
            },
        "icon_button" to { scope, block, modifier -> DrawIconButton(scope, block, modifier) },
        "button_group" to { scope, block, modifier -> DrawButtonGroup(scope, block, modifier) },
        "fab" to { scope, block, modifier -> DrawFab(scope, block, modifier) },
        "extended_fab" to { scope, block, modifier -> DrawExtendedFab(scope, block, modifier) },
        "assist_chip" to { scope, block, modifier -> DrawAssistChip(scope, block, modifier) },
        "filter_chip" to { scope, block, modifier -> DrawFilterChip(scope, block, modifier) },
        "input_chip" to { scope, block, modifier -> DrawInputChip(scope, block, modifier) },
        "suggestion_chip" to
            { scope, block, modifier ->
                DrawSuggestionChip(scope, block, modifier)
            },
        "time_picker" to { scope, block, modifier -> DrawTimePicker(scope, block, modifier) },
        "time_mode_toggle" to
            { scope, block, modifier ->
                DrawTimeModeToggle(scope, block, modifier)
            },
        "time_picker_dialog" to { scope, block, _ -> DrawTimePickerDialog(scope, block) },
        "date_picker" to { scope, block, modifier -> DrawDatePicker(scope, block, modifier) },
        "date_picker_dialog" to { scope, block, _ -> DrawDatePickerDialog(scope, block) },
        "slider" to { scope, block, modifier -> DrawSlider(scope, block, modifier) },
        "vertical_slider" to
            { scope, block, modifier ->
                DrawVerticalSlider(scope, block, modifier)
            },
        "switch" to { scope, block, modifier -> DrawSwitch(scope, block, modifier) },
        "radio_button" to { scope, block, modifier -> DrawRadioButton(scope, block, modifier) },
        "checkbox" to { scope, block, modifier -> DrawCheckbox(scope, block, modifier) },
        "segmented_row" to { scope, block, modifier -> DrawSegmentedRow(scope, block, modifier) },
        "dropdown" to { scope, block, modifier -> DrawDropdown(scope, block, modifier) },
        "menu" to { scope, block, modifier -> DrawMenu(scope, block, modifier) },
        "item" to { scope, block, modifier -> DrawItem(scope, block, modifier) },
        "list_item" to { scope, block, modifier -> DrawListItem(scope, block, modifier) },
        "segmented_list_item" to
            { scope, block, modifier ->
                DrawSegmentedListItem(scope, block, modifier)
            },
        "lazy_column" to { scope, block, modifier -> DrawLazyColumn(scope, block, modifier) },
        "list_detail" to { scope, block, modifier -> DrawListDetail(scope, block, modifier) },
        "swipe_row" to { scope, block, modifier -> DrawSwipeRow(scope, block, modifier) },
        "outlined_card" to { scope, block, modifier -> DrawOutlinedCard(scope, block, modifier) },
        "dialog" to { scope, block, _ -> DrawDialog(scope, block) },
        "alert_dialog" to { scope, block, modifier -> DrawAlertDialog(scope, block, modifier) },
        "bottom_sheet" to { scope, block, _ -> DrawBottomSheet(scope, block) },
        "animated_content" to { scope, block, modifier -> DrawAnimatedContent(scope, block, modifier) },
        "animated_visibility" to
            { scope, block, modifier ->
                DrawAnimatedVisibility(scope, block, modifier)
            },
        "expanded_search" to { scope, block, _ -> DrawExpandedSearch(scope, block) },
        "search_bar" to { scope, block, modifier -> DrawSearchBar(scope, block, modifier) },
        "constraints" to { scope, block, modifier -> DrawConstraints(scope, block, modifier) },
        "measure" to { scope, block, _ -> DrawMeasure(scope, block) },
    )

@Composable
fun UiDrawBlock(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    if (SLOTS.contains(block.kind) || block.kind.startsWith("on_")) return
    val draw = PARTS[block.kind]
    // A word the reader has no part for is said in its place.
    if (draw == null) Text("no part named ${block.kind} at line ${block.line}") else draw(scope, block, modifier)
}

@Composable
fun UiEffect(scope: UiScope, block: UiBlock) {
    val keys = if (block.attr("keys") == null) emptyList<Any?>() else scope.rows(block, "keys")
    LaunchedEffect(keys) { scope.run.perform(block, scope.locals) }
}

@Composable
internal fun UiSlot(scope: UiScope, block: UiBlock, name: String, blockName: String = name) {
    if (block.attr(name) != null) Text(scope.shown(block, name))
    else UiDraw(scope, block.blocks(blockName).flatMap { it.body })
}

@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
@Composable
internal fun UiTopBar(scope: UiScope, bar: UiBlock) {
    val subtitle = bar.attr("subtitle")
    val title =
        @Composable {
            Text(
                scope.shown(bar, "title"),
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    val navigation =
        @Composable {
            // navigation { } holds the parts drawn at the bar's start, where back sits: TopAppBar's navigationIcon.
            for (navigation in bar.blocks("navigation")) UiDraw(scope, navigation.body)
            if (bar.attr("back") != null && scope.flag(bar, "back")) {
                // back_shared_bounds = key is Compose's Modifier.sharedBounds with that key on the back button, as
                // shared_bounds is on any part: two pages' back buttons with one key are one button, which stays in
                // its place while the pages change.
                val sharedScope = LocalSharedTransition.current
                IconButton(
                    onClick = { scope.run.state.nav.goBack() },
                    modifier =
                        if (bar.attr("back_shared_bounds") == null || sharedScope == null) Modifier
                        else with(sharedScope) { Modifier.sharedBounds(rememberSharedContentState(scope.word(bar, "back_shared_bounds")), LocalNavAnimatedContentScope.current) },
                ) {
                    Icon(
                        if (bar.attr("back_icon") == null) Icons.AutoMirrored.Filled.ArrowBack
                        else scope.icon(bar, "back_icon"),
                        contentDescription =
                            if (bar.attr("back_description") == null) "Back"
                            else scope.shown(bar, "back_description"),
                    )
                }
            }
        }
    val actions = bar.blocks("actions").flatMap { it.body }
    val colors =
        if (
            bar.attr("tone") != null &&
                scope.word(bar, "tone") == "primary_container"
        ) {
            TopAppBarDefaults.topAppBarColors(
                containerColor = MaterialTheme.colorScheme.primaryContainer,
                titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
                subtitleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
            )
        } else {
            TopAppBarDefaults.topAppBarColors()
        }
    Column {
        if (subtitle == null) {
            TopAppBar(
                title = title,
                navigationIcon = navigation,
                actions = { UiDrawChildren(scope, actions) { s, b -> s.rowPlace(b, this) } },
                colors = colors,
            )
        } else {
            TopAppBar(
                title = title,
                subtitle = { Text(scope.shown(bar, "subtitle"), maxLines = 1, overflow = TextOverflow.Ellipsis) },
                navigationIcon = navigation,
                actions = { UiDrawChildren(scope, actions) { s, b -> s.rowPlace(b, this) } },
                colors = colors,
            )
        }
        for (below in bar.blocks("below")) UiDraw(scope, below.body)
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun UiAppBarWithSearch(scope: UiScope, bar: UiBlock) {
    val searchBarState = rememberSearchBarState()
    val textFieldState = rememberTextFieldState()
    val coroutine = rememberCoroutineScope()
    val into = scope.word(bar, "into")
    val expanded = scope.word(bar, "expanded")
    val typed = textFieldState.text.toString()
    val open = (scope.run.values[expanded] == true)
    LaunchedEffect(typed) {
        if (scope.run.values[into] != typed.trim()) scope.run.values[into] = typed.trim()
    }
    LaunchedEffect(searchBarState.currentValue) {
        scope.run.values[expanded] = searchBarState.currentValue == SearchBarValue.Expanded
    }
    LaunchedEffect(open) { if (!open) searchBarState.animateToCollapsed() }
    val inputField =
        @Composable {
            SearchBarDefaults.InputField(
                textFieldState = textFieldState,
                searchBarState = searchBarState,
                onSearch = { coroutine.launch { searchBarState.animateToCollapsed() } },
                placeholder = { Text(scope.shown(bar, "placeholder")) },
                leadingIcon = {
                    if (searchBarState.currentValue == SearchBarValue.Expanded) {
                        IconButton(
                            onClick = { coroutine.launch { searchBarState.animateToCollapsed() } },
                        ) {
                            Icon(
                                Icons.AutoMirrored.Filled.ArrowBack,
                                contentDescription = "Close search",
                            )
                        }
                    } else {
                        Icon(Icons.Filled.Search, contentDescription = null)
                    }
                },
                trailingIcon = {
                    if (typed.isNotEmpty()) {
                        IconButton(onClick = { textFieldState.clearText() }) {
                            Icon(Icons.Filled.Clear, contentDescription = "Clear search")
                        }
                    }
                },
            )
        }
    AppBarWithSearch(state = searchBarState, inputField = inputField)
    ExpandedDockedSearchBar(state = searchBarState, inputField = inputField) {
        UiDraw(scope, bar.blocks("results").flatMap { it.body })
    }
}
