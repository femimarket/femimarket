package market.femi.ui

import androidx.compose.runtime.Composable

fun UiScope.flag(block: UiBlock, name: String): Boolean =
    block.attr(name) != null && truth(eval(block.required(name)))

fun UiScope.word(block: UiBlock, name: String): String =
    if (block.attr(name) == null) "" else text(eval(block.required(name)))

fun UiScope.amount(block: UiBlock, name: String): Double =
    if (block.attr(name) == null) -1.0 else number(eval(block.required(name)))

fun UiScope.fire(block: UiBlock, kind: String) {
    val found = block.blocks(kind).singleOrNull()
    if (found != null) run.fire(found, locals)
}

fun UiScope.fireWith(block: UiBlock, kind: String, value: Any?) {
    val found = block.blocks(kind).singleOrNull()
    if (found != null) run.fire(found, locals + ("it" to value))
}

fun slot(block: UiBlock, name: String): List<UiNode> = block.blocks(name).flatMap { it.body }

fun optionalSlot(scope: UiScope, block: UiBlock, name: String): (@Composable () -> Unit)? =
    if (block.attr(name) == null && block.blocks(name).isEmpty()) null
    else {
        { UiSlot(scope, block, name) }
    }
