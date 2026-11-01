@file:OptIn(
    ExperimentalMaterial3Api::class,
    ExperimentalMaterial3ExpressiveApi::class,
    ExperimentalMaterial3AdaptiveApi::class,
    ExperimentalLayoutApi::class,
    ExperimentalFoundationApi::class,
)

package market.femi.ui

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
        snackbarHost = { SnackbarHost(scope.run.snackbar) },
        containerColor = scope.colorAttr(block, "color", MaterialTheme.colorScheme.background),
    ) { padding ->
        Box(modifier = Modifier.padding(padding).consumeWindowInsets(padding)) {
            UiDrawChildren(scope, block.body) { s, b -> s.boxPlace(b, this) }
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
        contentAlignment = alignmentOf(scope.word(block, "content_align")),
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
