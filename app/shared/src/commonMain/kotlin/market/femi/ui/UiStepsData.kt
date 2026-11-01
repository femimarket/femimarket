package market.femi.ui

import io.ktor.client.request.get
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.launch
import kotlinx.datetime.number
import kotlinx.datetime.plus

suspend fun UiScope.stepSet(block: UiBlock) {
    run.values[block.literal("name")] = eval(block.required("value"))
}

suspend fun UiScope.stepCall(block: UiBlock) {
    val name = block.literal("name")
    val args = LinkedHashMap<String, Any?>()
    for (node in block.body) if (node is UiAttr && node.name !in STEP_OWN_ATTRIBUTES)
        args[node.name] = eval(node.expr)
    val builtIn = CALLS[name]
    if (builtIn == null) error("no call named $name")
    val result = builtIn(block, args)
    val into = block.attr("into")
    if (into != null) run.values[text(eval(into))] = result
}

suspend fun UiScope.stepIf(block: UiBlock) {
    if (truth(eval(block.required("when")))) steps(block.body)
    else for (otherwise in block.blocks("else")) steps(otherwise.body)
}

suspend fun UiScope.stepFor(block: UiBlock) {
    val over = eval(block.required("over"))
    val name = block.literal("as")
    if (block.attr("parallel") != null && truth(eval(block.required("parallel")))) {
        coroutineScope {
            for (position in 0 until size(over)) launch {
                with(name, item(over, position)).steps(block.body)
            }
        }
    } else {
        for (position in 0 until size(over)) with(name, item(over, position)).steps(block.body)
    }
}

suspend fun UiScope.stepWait(block: UiBlock) {
    kotlinx.coroutines.delay(number(eval(block.required("millis"))).toLong())
}

suspend fun UiScope.stepSnackbar(block: UiBlock) {
    val message = text(eval(block.required("text")))
    run.state.scope.launch { run.snackbar.showSnackbar(message) }
}
