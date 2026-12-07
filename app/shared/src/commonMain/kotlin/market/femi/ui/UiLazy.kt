package market.femi.ui

import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier

fun uiLazyListScope(receiver: LazyListScope, scope: UiScope, nodes: List<UiNode>) {
    for (node in nodes) if (node is UiBlock)
        when (node.kind) {
            "sticky_header" -> lazyStickyHeader(receiver, scope, node)
            "if" -> lazyIf(receiver, scope, node)
            "for" -> lazyFor(receiver, scope, node)
            else -> lazyItem(receiver, scope, node)
        }
}

@OptIn(ExperimentalFoundationApi::class)
fun lazyStickyHeader(receiver: LazyListScope, scope: UiScope, node: UiBlock) {
    receiver.stickyHeader(
        key =
            if (node.attr("key") == null) null
            else scope.word(node, "key").ifEmpty { null },
    ) {
        UiDraw(scope, node.body)
    }
}

fun lazyIf(receiver: LazyListScope, scope: UiScope, node: UiBlock) {
    if (scope.flag(node, "when"))
        uiLazyListScope(receiver, scope, node.body.filterNot { it is UiBlock && it.kind == "else" })
    else for (otherwise in node.blocks("else")) uiLazyListScope(receiver, scope, otherwise.body)
}

fun lazyFor(receiver: LazyListScope, scope: UiScope, node: UiBlock) {
    val over = scope.rows(node, "over")
    val name = scope.word(node, "as")
    for (position in 0 until scope.size(over)) uiLazyListScope(
        receiver,
        scope.with(name, scope.item(over, position)),
        node.body,
    )
}

fun lazyItem(receiver: LazyListScope, scope: UiScope, node: UiBlock) {
    if (SLOTS.contains(node.kind) || node.kind.startsWith("on_")) return
    val keyExpr = node.attr("key")
    val key: Any? = if (keyExpr == null) null else scope.word(node, "key").ifEmpty { null }
    val animated =
        node.attr("animate_item") != null && scope.flag(node, "animate_item")
    receiver.item(key = key) {
        UiDrawBlock(scope, node, if (animated) Modifier.animateItem() else Modifier)
    }
}
