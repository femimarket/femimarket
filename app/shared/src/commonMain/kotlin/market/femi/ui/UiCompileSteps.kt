package market.femi.ui

import androidx.compose.runtime.MutableState

/** A body that only sets values (set, if, else, for) made once, per run, into one Kotlin function that runs without
 *  a coroutine; null for any other body, which runs step by step as before. */
typealias UiCompiledSteps = (UiScope) -> Unit

fun UiRun.compiledSteps(body: List<UiNode>): UiCompiledSteps? {
    if (compiledBodies.containsKey(body)) return compiledBodies[body]
    val made = compileSteps(body)
    compiledBodies[body] = made
    return made
}

fun UiRun.compileSteps(body: List<UiNode>): UiCompiledSteps? {
    val steps = ArrayList<UiCompiledSteps>()
    for (node in body) if (node is UiBlock) steps.add(compileStep(node) ?: return null)
    val made = steps.toTypedArray()
    return { scope -> for (step in made) step(scope) }
}

// A step whose page text is wrong (no name, say) fails when it runs, as it did, not when its body is made.
fun UiRun.compileStep(block: UiBlock): UiCompiledSteps? =
    try {
        when (block.kind) {
            "set" -> compileSet(block)
            "if" -> compileIf(block)
            "else" -> { _ -> }
            "for" -> compileFor(block)
            else -> null
        }
    } catch (e: IllegalStateException) {
        { throw e }
    }

// In a plain run the set writes the name's slot, found once per run; outside one the value's state is kept once the
// name exists.
fun UiRun.compileSet(block: UiBlock): UiCompiledSteps {
    val name = block.literal("name")
    val value = compile(block.required("value"))
    var state: MutableState<Any?>? = null
    var plainOf: UiPlain? = null
    var slot: UiSlot? = null
    return { scope ->
        val result = value(scope)
        val plain = scope.plain
        val found = state
        if (plain != null) {
            if (plain !== plainOf) {
                slot = plain.slot(name)
                plainOf = plain
            }
            plain.write(name, slot!!, result)
        } else if (found != null) found.value = result
        else {
            values[name] = result
            state = values.state(name)
        }
    }
}

fun UiRun.compileIf(block: UiBlock): UiCompiledSteps? {
    val test = compile(block.required("when"))
    val then = compileSteps(block.body)
    val elses = block.blocks("else").map { compileSteps(it.body) }
    if (then == null || elses.any { it == null }) return null
    val otherwise = elses.filterNotNull()
    return { scope -> if (truth(test(scope))) then(scope) else for (other in otherwise) other(scope) }
}

// In a plain run the loop's local is a slot set on each pass and given back after the loop; outside one, one scope
// for the whole loop with its local set again on each pass.
fun UiRun.compileFor(block: UiBlock): UiCompiledSteps? {
    val over = compile(block.required("over"))
    val name = block.literal("as")
    val body = compileSteps(block.body) ?: return null
    return { scope ->
        val list = over(scope)
        val plain = scope.plain
        if (plain != null) {
            val slot = plain.slot(name)
            val keptKind = slot.kind
            val keptValue = slot.value
            slot.kind = SLOT_LOCAL
            for (position in 0 until scope.size(list)) {
                slot.value = scope.item(list, position)
                body(scope)
            }
            slot.kind = keptKind
            slot.value = keptValue
        } else {
            val locals = HashMap(scope.locals)
            val inner = UiScope(this, locals)
            for (position in 0 until scope.size(list)) {
                locals[name] = scope.item(list, position)
                body(inner)
            }
        }
    }
}
