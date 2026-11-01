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
            if (node.attr("key") == null) "line:${node.line}"
            else text(scope.eval(node.required("key"))),
    ) {
        UiDraw(scope, node.body)
    }
}

fun lazyIf(receiver: LazyListScope, scope: UiScope, node: UiBlock) {
    if (truth(scope.eval(node.required("when"))))
        uiLazyListScope(receiver, scope, node.body.filterNot { it is UiBlock && it.kind == "else" })
    else for (otherwise in node.blocks("else")) uiLazyListScope(receiver, scope, otherwise.body)
}

fun lazyFor(receiver: LazyListScope, scope: UiScope, node: UiBlock) {
    val over = scope.eval(node.required("over"))
    val name = node.literal("as")
    for (position in 0 until scope.size(over)) uiLazyListScope(
        receiver,
        scope.with(name, scope.item(over, position)),
        node.body,
    )
}

fun lazyItem(receiver: LazyListScope, scope: UiScope, node: UiBlock) {
    if (SLOTS.contains(node.kind) || node.kind.startsWith("on_")) return
    val keyExpr = node.attr("key")
    val key: Any = if (keyExpr == null) "line:${node.line}" else text(scope.eval(keyExpr))
    val animated =
        node.attr("animate_item") != null && truth(scope.eval(node.required("animate_item")))
    receiver.item(key = key) {
        UiDrawBlock(scope, node, if (animated) Modifier.animateItem() else Modifier)
    }
}
