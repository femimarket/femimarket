package market.femi.ui

import androidx.compose.ui.input.key.isShiftPressed
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.type
import androidx.compose.runtime.MutableState

/** An expression made once, per run, into a Kotlin function: its functions and operators are found when it is made,
 *  and its names and record fields on their first use, not on every one. */
typealias UiCompiled = (UiScope) -> Any?

fun UiRun.compiled(expr: UiExpr): UiCompiled = compiledExprs.getOrPut(expr) { compile(expr) }

fun UiRun.compile(expr: UiExpr): UiCompiled =
    when (expr) {
        is UiStr,
        is UiTpl,
        is UiNum,
        is UiBool,
        UiNull -> compileLiteral(expr)
        is UiList,
        is UiObj -> compileCollection(expr)
        is UiVar -> compileName(expr.name)
        is UiGet -> compileGet(expr)
        is UiIndex -> compileIndex(expr)
        is UiCall -> compileCall(expr)
        is UiOp -> compileOp(expr)
        is UiNot,
        is UiNeg,
        is UiCond -> compileLogic(expr)
    }

fun UiRun.compileLiteral(expr: UiExpr): UiCompiled {
    if (expr is UiTpl) {
        val parts = expr.parts.map { compile(it) }
        return { scope -> buildString { for (part in parts) append(text(part(scope))) } }
    }
    val value =
        when (expr) {
            is UiStr -> expr.value
            is UiNum -> expr.value
            is UiBool -> expr.value
            else -> null
        }
    return { value }
}

fun UiRun.compileCollection(expr: UiExpr): UiCompiled {
    if (expr is UiList) {
        val items = expr.items.map { compile(it) }
        return { scope -> items.map { it(scope) } }
    }
    if (expr !is UiObj) error("not a collection: $expr")
    val entries = expr.entries.map { (key, value) -> key to compile(value) }
    return { scope ->
        LinkedHashMap<String, Any?>().also { map ->
            for ((key, value) in entries) map[key] = value(scope)
        }
    }
}

// In a plain run, the name's slot, found once per run; outside one, a local of a `for` or an event first, then the
// screen's value, whose state is kept once found.
fun compileName(name: String): UiCompiled {
    var state: MutableState<Any?>? = null
    var plainOf: UiPlain? = null
    var slot: UiSlot? = null
    return { scope ->
        val plain = scope.plain
        if (plain != null) {
            if (plain !== plainOf) {
                slot = plain.slot(name)
                plainOf = plain
            }
            plain.read(name, slot!!)
        } else if (scope.locals.containsKey(name)) scope.locals[name]
        else {
            val found = state ?: scope.run.values.state(name) ?: error("no value named $name")
            state = found
            found.value
        }
    }
}

// A field of a server row is found in its record once, then read straight from the row's bytes.
fun UiRun.compileGet(expr: UiGet): UiCompiled {
    val of = compile(expr.of)
    val key = expr.key
    var record: UiRecord? = null
    var field: UiField? = null
    return { scope ->
        val value = of(scope)
        if (value is UiRecordRow) {
            if (value.rows.record !== record) {
                field = value.rows.record.fields[key] ?: error("${value.rows.record.name} has no field $key")
                record = value.rows.record
            }
            value.read(field!!)
        } else scope.get(value, key)
    }
}

fun UiRun.compileIndex(expr: UiIndex): UiCompiled {
    val of = compile(expr.of)
    val at = compile(expr.at)
    return { scope -> scope.index(of(scope), at(scope)) }
}

// A function's arguments are built into one list; floor, max and min of numbers, try_emit, last_scrolled_backward and
// the readings of a key event skip the list, as operators do.
fun UiRun.compileCall(expr: UiCall): UiCompiled {
    val function = FUNCTIONS[expr.name]
    val args = expr.args.map { compile(it) }.toTypedArray()
    return when {
        function == null -> { _ -> error("no function named ${expr.name}") }
        args.size == 1 && expr.name == "floor" -> { scope -> kotlin.math.floor(number(args[0](scope))) }
        args.size == 2 && expr.name == "max" -> { scope -> maxOf(number(args[0](scope)), number(args[1](scope))) }
        args.size == 2 && expr.name == "min" -> { scope -> minOf(number(args[0](scope)), number(args[1](scope))) }
        args.size == 2 && expr.name == "try_emit" -> { scope -> @Suppress("UNCHECKED_CAST") (args[0](scope) as kotlinx.coroutines.flow.MutableSharedFlow<Any?>).tryEmit(args[1](scope)) }
        args.size == 1 && expr.name == "last_scrolled_backward" -> { scope -> scroll(text(args[0](scope))).lastScrolledBackward }
        args.size == 1 && expr.name == "key" -> { scope -> when (androidx.compose.ui.input.key.KeyEvent(args[0](scope) as androidx.compose.ui.input.key.NativeKeyEvent).key) { androidx.compose.ui.input.key.Key.Enter -> "Enter"; androidx.compose.ui.input.key.Key.NumPadEnter -> "NumPadEnter"; else -> "" } }
        args.size == 1 && expr.name == "type" -> { scope -> when (androidx.compose.ui.input.key.KeyEvent(args[0](scope) as androidx.compose.ui.input.key.NativeKeyEvent).type) { androidx.compose.ui.input.key.KeyEventType.KeyDown -> "KeyDown"; androidx.compose.ui.input.key.KeyEventType.KeyUp -> "KeyUp"; else -> "Unknown" } }
        args.size == 1 && expr.name == "is_shift_pressed" -> { scope -> androidx.compose.ui.input.key.KeyEvent(args[0](scope) as androidx.compose.ui.input.key.NativeKeyEvent).isShiftPressed }
        else -> { scope ->
            val values = ArrayList<Any?>(args.size)
            for (arg in args) values.add(arg(scope))
            scope.function(values)
        }
    }
}

fun UiRun.compileOp(expr: UiOp): UiCompiled {
    val left = compile(expr.left)
    val right = compile(expr.right)
    val operator = OPERATORS[expr.op]
    return when {
        expr.op == "&&" -> { scope -> truth(left(scope)) && truth(right(scope)) }
        expr.op == "||" -> { scope -> truth(left(scope)) || truth(right(scope)) }
        operator == null -> { _ -> error("no operator ${expr.op}") }
        else -> { scope -> scope.operator(left(scope), right(scope)) }
    }
}

fun UiRun.compileLogic(expr: UiExpr): UiCompiled =
    when (expr) {
        is UiNot -> compile(expr.of).let { of -> { scope -> !truth(of(scope)) } }
        is UiNeg -> compile(expr.of).let { of -> { scope -> -number(of(scope)) } }
        is UiCond -> {
            val test = compile(expr.test)
            val then = compile(expr.then)
            val orElse = compile(expr.orElse)
            val chosen: UiCompiled = { scope -> if (truth(test(scope))) then(scope) else orElse(scope) }
            chosen
        }
        else -> error("not a logic expression: $expr")
    }
