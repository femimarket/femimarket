@file:OptIn(
    ExperimentalMaterial3Api::class,
    ExperimentalMaterial3ExpressiveApi::class,
    ExperimentalMaterial3AdaptiveApi::class,
    ExperimentalLayoutApi::class,
    ExperimentalFoundationApi::class,
)

package market.femi.ui

import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.HorizontalDivider
import androidx.window.core.layout.WindowSizeClass
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.offset
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.material3.HorizontalFloatingToolbar
import androidx.compose.material3.VerticalFloatingToolbar
import androidx.compose.material3.FloatingToolbarExitDirection
import androidx.compose.material3.FloatingToolbarDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.Surface
import androidx.compose.material3.adaptive.ExperimentalMaterial3AdaptiveApi
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.unit.dp

@Composable
fun DrawEffect(scope: UiScope, block: UiBlock) {
    UiEffect(scope, block)
}

@Composable
fun DrawScreen(scope: UiScope, block: UiBlock) {
    UiDraw(scope, block.body)
}

@Composable
fun DrawScaffold(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    // horizontal_floating_toolbar and vertical_floating_toolbar are Material's two floating toolbars, each drawn as
    // the page wrote it: `when` leaves it out while false, expanded is the component's own, align and the offsets
    // place it in the scaffold's content box, and scroll_behavior = "exit_always" with exit_direction is
    // FloatingToolbarDefaults.exitAlwaysScrollBehavior, tied to the content's scrolling as Compose ties it.
    val horizontal = block.blocks("horizontal_floating_toolbar").filter { it.attr("when") == null || scope.flag(it, "when") }
    val vertical = block.blocks("vertical_floating_toolbar").filter { it.attr("when") == null || scope.flag(it, "when") }
    val behaviors =
        (horizontal + vertical).map { bar ->
            if (bar.attr("scroll_behavior") == null) null
            else
                when (scope.word(bar, "scroll_behavior")) {
                    "exit_always" ->
                        FloatingToolbarDefaults.exitAlwaysScrollBehavior(
                            exitDirection =
                                when (scope.word(bar, "exit_direction")) {
                                    "bottom" -> FloatingToolbarExitDirection.Bottom
                                    "end" -> FloatingToolbarExitDirection.End
                                    "top" -> FloatingToolbarExitDirection.Top
                                    "start" -> FloatingToolbarExitDirection.Start
                                    // A direction that is none of the four is the bottom, and the page's `error` says so.
                                    else -> {
                                        scope.run.values["error"] = "exit_direction is bottom, end, top or start"
                                        FloatingToolbarExitDirection.Bottom
                                    }
                                }
                        )
                    // A scroll_behavior that is not the one word is none, and the page's `error` says so.
                    else -> {
                        scope.run.values["error"] = "scroll_behavior is exit_always"
                        null
                    }
                }
        }
    // snackbar_host: where the page's messages show, with the modifiers the page gives it.
    val snackbarHost = block.blocks("snackbar_host").singleOrNull()
    Scaffold(
        modifier = scope.modifier(block, modifier),
        topBar = {
            for (bar in block.blocks("top_app_bar")) UiTopBar(scope, bar)
            for (bar in block.blocks("app_bar_with_search")) UiAppBarWithSearch(scope, bar)
        },
        bottomBar = { for (bar in block.blocks("bottom_bar")) UiDraw(scope, bar.body) },
        floatingActionButton = {
            for (fab in block.blocks("floating_action_button")) UiDraw(scope, fab.body)
        },
        snackbarHost = {
            SnackbarHost(scope.run.snackbar, modifier = if (snackbarHost == null) Modifier else scope.modifier(snackbarHost))
        },
        containerColor = scope.colorAttr(block, "color", MaterialTheme.colorScheme.background),
    ) { padding ->
        // The box fills the space the scaffold gives, so the toolbar stands at the screen's bottom edge from the
        // first frame, not at the bottom of whatever content has loaded so far.
        Box(
            modifier =
                Modifier.fillMaxSize()
                    .padding(padding)
                    .consumeWindowInsets(padding)
                    .then(behaviors.fold(Modifier as Modifier) { all, behavior -> if (behavior == null) all else all.nestedScroll(behavior) })
        ) {
            UiDrawChildren(scope, block.body) { s, b -> s.boxPlace(b, this) }
            for ((index, bar) in horizontal.withIndex())
                HorizontalFloatingToolbar(
                    expanded = scope.flag(bar, "expanded"),
                    modifier = scope.modifier(bar, scope.boxPlace(bar, this)),
                    scrollBehavior = behaviors[index],
                ) {
                    UiDrawChildren(scope, bar.body) { s, b -> s.rowPlace(b, this) }
                }
            for ((index, bar) in vertical.withIndex())
                VerticalFloatingToolbar(
                    expanded = scope.flag(bar, "expanded"),
                    modifier = scope.modifier(bar, scope.boxPlace(bar, this)),
                    scrollBehavior = behaviors[horizontal.size + index],
                ) {
                    UiDrawChildren(scope, bar.body) { s, b -> s.columnPlace(b, this) }
                }
        }
    }
}

@Composable
fun DrawColumn(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    Column(
        modifier = scope.modifier(block, modifier, clicks = true),
        verticalArrangement = scope.columnArrangement(block),
        horizontalAlignment =
            when (scope.word(block, "align")) {
                "center" -> Alignment.CenterHorizontally
                "end" -> Alignment.End
                else -> Alignment.Start
            },
    ) {
        UiDrawChildren(scope, block.body) { s, b -> s.columnPlace(b, this) }
    }
}

@Composable
fun DrawRow(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    Row(
        modifier = scope.modifier(block, modifier, clicks = true),
        horizontalArrangement = scope.rowArrangement(block),
        verticalAlignment =
            when (scope.word(block, "align")) {
                "center" -> Alignment.CenterVertically
                "bottom" -> Alignment.Bottom
                else -> Alignment.Top
            },
    ) {
        UiDrawChildren(scope, block.body) { s, b -> s.rowPlace(b, this) }
    }
}

@Composable
fun DrawFlowRow(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    FlowRow(
        modifier = scope.modifier(block, modifier, clicks = true),
        horizontalArrangement =
            if (scope.amount(block, "spaced_by") >= 0.0)
                Arrangement.spacedBy(scope.amount(block, "spaced_by").dp)
            else Arrangement.Start,
        verticalArrangement =
            if (scope.amount(block, "vertical_spaced_by") >= 0.0)
                Arrangement.spacedBy(scope.amount(block, "vertical_spaced_by").dp)
            else Arrangement.Top,
        itemVerticalAlignment =
            if (scope.word(block, "item_align") == "bottom") Alignment.Bottom else Alignment.Top,
        maxItemsInEachRow =
            if (scope.amount(block, "max_items") >= 0.0) scope.amount(block, "max_items").toInt()
            else Int.MAX_VALUE,
    ) {
        UiDrawChildren(scope, block.body) { s, b -> s.rowPlace(b, this) }
    }
}

@Composable
fun DrawBox(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    Box(
        modifier = scope.modifier(block, modifier, clicks = true),
        contentAlignment = scope.alignment(block, "content_align"),
    ) {
        UiDrawChildren(scope, block.body) { s, b -> s.boxPlace(b, this) }
    }
}

@Composable
fun DrawSurface(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    Surface(
        modifier = scope.modifier(block, modifier, clicks = true),
        shape =
            if (scope.word(block, "shape") == "") RoundedCornerShape(0.dp)
            else scope.shapeOf(scope.word(block, "shape")),
        color = scope.colorAttr(block, "color", MaterialTheme.colorScheme.surface),
        contentColor =
            if (block.attr("content_color") == null) MaterialTheme.colorScheme.onSurface
            else scope.colorOf(scope.word(block, "content_color")),
        tonalElevation =
            if (scope.amount(block, "tonal") >= 0.0) scope.amount(block, "tonal").dp else 0.dp,
        shadowElevation =
            if (scope.amount(block, "shadow") >= 0.0) scope.amount(block, "shadow").dp else 0.dp,
    ) {
        UiDraw(scope, block.body)
    }
}

@Composable
fun DrawSpacer(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    Spacer(modifier = scope.modifier(block, modifier))
}

@Composable
fun DrawDivider(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    HorizontalDivider(modifier = scope.modifier(block, modifier))
}

// An arc: part of the circle that fills the block, from `start` degrees through `sweep` degrees, clockwise with 0 at
// three o'clock as Compose's drawArc has them, a line `stroke` dp wide with round ends, in `color`.
@Composable
fun DrawArc(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    val color = scope.colorAttr(block, "color", MaterialTheme.colorScheme.primary)
    val start = scope.amount(block, "start").toFloat()
    val sweep = scope.amount(block, "sweep").toFloat()
    val stroke = scope.amount(block, "stroke").toFloat()
    Canvas(modifier = scope.modifier(block, modifier)) {
        val width = stroke.dp.toPx()
        drawArc(color, start, sweep, false, Offset(width / 2, width / 2), Size(size.width - width, size.height - width), style = Stroke(width, cap = StrokeCap.Round))
    }
}

// Bars from bytes: one vertical bar per byte of `values`, 0 to 255 as none to the block's whole height, drawn in
// `color`, the bars sharing the block's width. A sound's loudness over time, or any run of levels.
@Composable
fun DrawBars(scope: UiScope, block: UiBlock, modifier: Modifier = Modifier) {
    val values = scope.given(block, "values") as? ByteArray ?: ByteArray(0)
    val color = scope.colorAttr(block, "color", MaterialTheme.colorScheme.primary)
    Canvas(modifier = scope.modifier(block, modifier)) {
        if (values.isEmpty()) return@Canvas
        val step = size.width / values.size
        val middle = size.height / 2
        for (index in values.indices) {
            val half = (values[index].toInt() and 0xFF) / 255f * middle
            val x = index * step + step / 2
            drawLine(color, Offset(x, middle - half), Offset(x, middle + half), strokeWidth = maxOf(1f, step * 0.7f))
        }
    }
}
