@file:OptIn(
    ExperimentalMaterial3Api::class,
    ExperimentalMaterial3ExpressiveApi::class,
    ExperimentalMaterial3AdaptiveApi::class,
    ExperimentalLayoutApi::class,
    ExperimentalFoundationApi::class,
)

package market.femi.ui

import androidx.compose.ui.unit.IntOffset
import androidx.compose.animation.togetherWith
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.MutableTransitionState
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.text.input.clearText
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.Clear
import androidx.compose.material.icons.filled.Search
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.ExpandedDockedSearchBarWithGap
import androidx.compose.material3.ExpandedFullScreenSearchBar
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.material3.SearchBar
import androidx.compose.material3.SearchBarDefaults
import androidx.compose.material3.SearchBarState
import androidx.compose.material3.SearchBarValue
import androidx.compose.material3.Text
import androidx.compose.material3.adaptive.ExperimentalMaterial3AdaptiveApi
import androidx.compose.material3.rememberSearchBarState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import kotlinx.coroutines.launch

@Composable
fun DrawDialog(scope: UiScope, block: UiBlock) {
    if (scope.flag(block, "visible")) {
        Dialog(
            onDismissRequest = { scope.fire(block, "on_dismiss") },
            properties = DialogProperties(usePlatformDefaultWidth = false),
        ) {
            UiDraw(scope, block.body)
        }
    }
}

@Composable
fun DrawAlertDialog(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    if (scope.flag(block, "visible")) {
        AlertDialog(
            onDismissRequest = { scope.fire(block, "on_dismiss") },
            title =
                if (block.attr("title") == null) null
                else {
                    { Text(scope.shown(block, "title")) }
                },
            text =
                if (block.attr("text") == null && block.blocks("content").isEmpty()) null
                else {
                    { UiSlot(scope, block, "text", "content") }
                },
            confirmButton = { UiDraw(scope, slot(block, "confirm")) },
            dismissButton =
                if (block.blocks("dismiss").isEmpty()) null
                else {
                    { UiDraw(scope, slot(block, "dismiss")) }
                },
            modifier = scope.modifier(block, modifier),
        )
    }
}

@Composable
fun DrawBottomSheet(scope: UiScope, block: UiBlock) {
    // expanded = true opens the sheet at its full height, never half way.
    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = scope.flag(block, "expanded"))
    if (scope.flag(block, "visible")) {
        ModalBottomSheet(onDismissRequest = { scope.fire(block, "on_dismiss") }, sheetState = sheetState) {
            UiDraw(scope, block.body)
        }
    }
}

// animated_content { key, as, enter, exit, animate }: when key changes, the children drawn for the old key leave with exit
// while the ones for the new key come in with enter. enter and exit are lists of slide_up, slide_down, fade and scale.
@Composable
fun DrawAnimatedContent(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    val name = scope.word(block, "as")
    val offsets = scope.motion<IntOffset>(block) ?: tween()
    val floats = scope.motion<Float>(block) ?: tween()
    val enters = scope.words(block, "enter")
    val exits = scope.words(block, "exit")
    AnimatedContent(
        targetState = scope.given(block, "key"),
        transitionSpec = {
            enters.fold(EnterTransition.None) { all, word ->
                all + when (word) {
                    "slide_up" -> slideInVertically(offsets) { it }
                    "slide_down" -> slideInVertically(offsets) { -it }
                    "fade" -> fadeIn(floats)
                    "scale" -> scaleIn(floats)
                    // A word that is none of the four is no move, and the page's `error` says so.
                    else -> {
                        scope.run.values["error"] = "animated_content enters with slide_up, slide_down, fade or scale, not $word"
                        EnterTransition.None
                    }
                }
            } togetherWith
                exits.fold(ExitTransition.None) { all, word ->
                    all + when (word) {
                        "slide_up" -> slideOutVertically(offsets) { -it }
                        "slide_down" -> slideOutVertically(offsets) { it }
                        "fade" -> fadeOut(floats)
                        "scale" -> scaleOut(floats)
                        else -> {
                            scope.run.values["error"] = "animated_content exits with slide_up, slide_down, fade or scale, not $word"
                            ExitTransition.None
                        }
                    }
                }
        },
        modifier = scope.modifier(block, modifier),
    ) { shown ->
        UiDraw(scope.with(name, shown), block.body)
    }
}

@Composable
fun DrawAnimatedVisibility(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    val visible = scope.flag(block, "visible")
    val enter =
        when (scope.word(block, "enter")) {
            "pop" ->
                fadeIn(tween(220)) +
                    scaleIn(
                        spring(dampingRatio = Spring.DampingRatioMediumBouncy),
                        initialScale = 0.85f,
                    )
            "scale" -> scaleIn(spring(dampingRatio = Spring.DampingRatioMediumBouncy)) + fadeIn()
            "expand" -> expandVertically() + fadeIn()
            else -> fadeIn() + expandVertically()
        }
    val exit =
        when (scope.word(block, "enter")) {
            "scale" -> scaleOut() + fadeOut()
            "expand" -> shrinkVertically() + fadeOut()
            else -> fadeOut() + shrinkVertically()
        }
    if (block.attr("appear") == null) {
        AnimatedVisibility(
            visible = visible,
            enter = enter,
            exit = exit,
            modifier = scope.modifier(block, modifier),
        ) {
            UiDraw(scope, block.body)
        }
    } else {
        val state = remember {
            MutableTransitionState(!scope.flag(block, "appear"))
        }
            .apply { targetState = visible }
        AnimatedVisibility(
            visibleState = state,
            enter = enter,
            exit = exit,
            modifier = scope.modifier(block, modifier),
        ) {
            UiDraw(scope, block.body)
        }
    }
}

@Composable
internal fun DrawExpandedSearch(scope: UiScope, block: UiBlock) {
    val searchBarState = rememberSearchBarState()
    val textFieldState = rememberTextFieldState()
    val coroutine = rememberCoroutineScope()
    val into = scope.word(block, "into")
    val expanded = scope.word(block, "expanded")
    val typed = textFieldState.text.toString()
    val open = (scope.run.values[expanded] == true)
    LaunchedEffect(typed) {
        if (scope.run.values[into] != typed.trim()) scope.run.values[into] = typed.trim()
    }
    LaunchedEffect(open) {
        if (open) searchBarState.animateToExpanded() else searchBarState.animateToCollapsed()
    }
    LaunchedEffect(searchBarState.currentValue) {
        if (
            searchBarState.currentValue == SearchBarValue.Collapsed &&
                (scope.run.values[expanded] == true)
        )
            scope.run.values[expanded] = false
    }
    ExpandedFullScreenSearchBar(
        state = searchBarState,
        inputField = {
            SearchBarDefaults.InputField(
                textFieldState = textFieldState,
                searchBarState = searchBarState,
                onSearch = {},
                placeholder = { Text(if (block.attr("placeholder") == null) "" else scope.shown(block, "placeholder")) },
                leadingIcon = {
                    IconButton(
                        onClick = {
                            coroutine.launch { searchBarState.animateToCollapsed() }
                        },
                    ) {
                        Icon(
                            Icons.AutoMirrored.Filled.ArrowBack,
                            contentDescription = "Close search",
                        )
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
        },
    ) {
        UiDraw(scope, block.blocks("results").flatMap { it.body })
    }
}

@Composable
fun SearchExpandedSync(scope: UiScope, block: UiBlock, searchBarState: SearchBarState) {
    val expanded = scope.word(block, "expanded")
    val open = (scope.run.values[expanded] == true)
    LaunchedEffect(searchBarState.currentValue) {
        scope.run.values[expanded] = searchBarState.currentValue == SearchBarValue.Expanded
    }
    LaunchedEffect(open) { if (!open) searchBarState.animateToCollapsed() }
}

@Composable
fun DrawSearchBar(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    val searchBarState = rememberSearchBarState()
    val textFieldState = rememberTextFieldState()
    val coroutine = rememberCoroutineScope()
    val into = scope.word(block, "into")
    val typed = textFieldState.text.toString()
    val results = block.blocks("results")
    LaunchedEffect(typed) {
        if (scope.run.values[into] != typed.trim()) scope.run.values[into] = typed.trim()
    }
    if (block.attr("expanded") != null) SearchExpandedSync(scope, block, searchBarState)
    val inputField =
        @Composable {
            SearchBarDefaults.InputField(
                modifier = Modifier.fillMaxWidth(),
                textFieldState = textFieldState,
                searchBarState = searchBarState,
                onSearch = {
                    if (results.isNotEmpty())
                        coroutine.launch { searchBarState.animateToCollapsed() }
                },
                placeholder = { Text(if (block.attr("placeholder") == null) "" else scope.shown(block, "placeholder")) },
                leadingIcon = {
                    Icon(
                        Icons.Filled.Search,
                        contentDescription =
                            if (block.attr("description") == null) null
                            else scope.shown(block, "description"),
                    )
                },
                trailingIcon = {
                    if (typed.isNotEmpty()) {
                        IconButton(onClick = { textFieldState.clearText() }) {
                            Icon(
                                Icons.Filled.Clear,
                                contentDescription =
                                    if (block.attr("clear_description") == null) "Clear search"
                                    else scope.word(block, "clear_description"),
                            )
                        }
                    }
                },
                shape = MaterialTheme.shapes.extraLarge,
            )
        }
    SearchBar(
        state = searchBarState,
        modifier = scope.modifier(block, modifier),
        inputField = inputField,
    )
    if (results.isNotEmpty())
        ExpandedDockedSearchBarWithGap(state = searchBarState, inputField = inputField) {
            UiDraw(scope, results.flatMap { it.body })
        }
}

@Composable
fun DrawConstraints(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    BoxWithConstraints(
        modifier = scope.modifier(block, modifier, clicks = true),
        contentAlignment = scope.alignment(block, "content_align"),
    ) {
        val width = maxWidth.value.toDouble()
        val height = maxHeight.value.toDouble()
        SideEffect {
            scope.run.boxes[block.line] = width to height
            val into = if (block.attr("into") == null) "" else scope.word(block, "into")
            if (into != "" && scope.run.values[into] != width) scope.run.values[into] = width
            val intoHeight = if (block.attr("into_height") == null) "" else scope.word(block, "into_height")
            if (intoHeight != "" && scope.run.values[intoHeight] != height) scope.run.values[intoHeight] = height
        }
        UiDrawChildren(
            scope.with("max_width", width).with("max_height", height),
            block.body,
        ) { s, b ->
            s.boxPlace(b, this)
        }
    }
}

@Composable
internal fun DrawMeasure(scope: UiScope, block: UiBlock) {
    val last = remember { arrayOfNulls<Any>(1) }
    Layout(content = { UiDrawChildren(scope, block.body) { _, _ -> Modifier } }) { measurables, _ ->
        val sizes = measurables.map { measurable ->
            val placeable = measurable.measure(Constraints())
            linkedMapOf<String, Any?>(
                "width" to placeable.width / density.toDouble(),
                "height" to placeable.height / density.toDouble(),
            )
        }
        if (sizes != last[0]) {
            last[0] = sizes
            scope.fireWith(block, "on_measure", sizes)
        }
        layout(0, 0) {}
    }
}
