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

// launch { name = "send" … }: the steps run in the background, one job per name for the whole app; while that job
// runs, another launch of the name does nothing, as WorkManager keeps existing unique work. A failure ends the job
// and goes into `error`, as a failed action's does.
suspend fun UiScope.stepLaunch(block: UiBlock) {
    val name = block.literal("name")
    val state = run.state
    if (state.jobs[name]?.isActive == true) return
    val scope = UiScope(run, locals)
    // With `steps`, the screen's steps block of that name runs instead of this block's own body.
    val body = if (block.attr("steps") == null) block.body else run.stepsNamed(block.literal("steps"))
    state.jobs[name] = state.scope.launch {
        try {
            scope.steps(body)
            // What the job set is kept on the device when it ends, as an event's steps are: a `local` state set
            // here is there after a restart even when nothing on the page is pressed again.
            run.keep()
        } catch (e: kotlinx.coroutines.CancellationException) {
            throw e
        } catch (e: RuntimeException) {
            state.logger.e(e) { "[launch $name] ${e.message}" }
            run.values["error"] = e.message ?: e.toString()
        } catch (e: kotlinx.io.IOException) {
            state.logger.e(e) { "[launch $name] ${e.message}" }
            run.values["error"] = e.message ?: e.toString()
        }
    }
}

// cancel { name = "send" }: the background job `launch` started under that name is stopped where it is, as a
// coroutine's Job is cancelled; with no such job running, nothing happens.
suspend fun UiScope.stepCancel(block: UiBlock) {
    run.state.jobs[block.literal("name")]?.cancel()
}

// while { when = … }: the body runs again while `when` holds, as Kotlin's while.
suspend fun UiScope.stepWhile(block: UiBlock) {
    while (truth(eval(block.required("when")))) steps(block.body)
}

// run { steps = "send" }: the screen's steps block of that name runs here, as a call of a function.
suspend fun UiScope.stepRun(block: UiBlock) {
    steps(run.stepsNamed(block.literal("steps")))
}

suspend fun UiScope.stepWait(block: UiBlock) {
    kotlinx.coroutines.delay(number(eval(block.required("millis"))).toLong())
}

suspend fun UiScope.stepSnackbar(block: UiBlock) {
    val message = text(eval(block.required("text")))
    // A new message replaces the one on screen: one at a time, and nothing else removes it before its time is up.
    run.snackbar.currentSnackbarData?.dismiss()
    run.state.scope.launch { run.snackbar.showSnackbar(message) }
}
