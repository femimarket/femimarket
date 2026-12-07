package market.femi.ui

import androidx.compose.runtime.Composable
import org.jetbrains.compose.resources.PluralStringResource
import org.jetbrains.compose.resources.StringResource
import org.jetbrains.compose.resources.pluralStringResource
import org.jetbrains.compose.resources.stringResource

// How a part reads a value: through these functions, and no other way. What cannot be worked out while a part is
// drawn (a function given what it cannot take, a value of the wrong kind, an attribute that is not there) must not end
// the app, and Compose cannot catch what a part throws. So each of these catches it where the value is worked out: the
// failure's words are logged and kept in the page's `error` value, where a failed step's are kept (UiRun.fire), cut at
// 300 letters so a page that draws `error` itself comes to rest; and the part goes on with the value as not given, as
// a server-driven UI falls back when an expression cannot be calculated (DivKit). No part holds a catch of its own.

// A flag: not given, or failed, is false.
fun UiScope.flag(block: UiBlock, name: String): Boolean =
    if (block.attr(name) == null) false
    else
        try {
            truth(eval(block.required(name)))
        } catch (e: RuntimeException) {
            run.state.logger.e(e) { "[UiDraw] ${e.message}" }
            run.values["error"] = (e.message ?: e.toString()).take(300)
            false
        }

// A word the reader acts on (a name, a choice): not given, or failed, is "".
fun UiScope.word(block: UiBlock, name: String): String =
    if (block.attr(name) == null) ""
    else
        try {
            text(eval(block.required(name)))
        } catch (e: RuntimeException) {
            run.state.logger.e(e) { "[UiDraw] ${e.message}" }
            run.values["error"] = (e.message ?: e.toString()).take(300)
            ""
        }

// An amount: not given, or failed, is -1.
fun UiScope.amount(block: UiBlock, name: String): Double =
    if (block.attr(name) == null) -1.0
    else
        try {
            number(eval(block.required(name)))
        } catch (e: RuntimeException) {
            run.state.logger.e(e) { "[UiDraw] ${e.message}" }
            run.values["error"] = (e.message ?: e.toString()).take(300)
            -1.0
        }

// A text a person reads. One that fails, or is not there, shows the failure's words in its place. One of the app's
// own texts, named by string() or plural(), is asked from Compose resources here, where it is drawn, in the device's
// language: the text as it is, with its values put in, or in the form the language has for the count.
@Composable
fun UiScope.shown(block: UiBlock, name: String): String {
    val value =
        try {
            val made = eval(block.required(name))
            if (made is StringResource || made is Array<*>) made else text(made)
        } catch (e: RuntimeException) {
            run.state.logger.e(e) { "[UiDraw] ${e.message}" }
            run.values["error"] = (e.message ?: e.toString()).take(300)
            (e.message ?: e.toString()).take(300)
        }
    return when {
        value is StringResource -> stringResource(value)
        value is Array<*> && value[0] is StringResource -> stringResource(value[0] as StringResource, *Array<Any>(value.size - 1) { value[it + 1]!! })
        value is Array<*> -> pluralStringResource(value[0] as PluralStringResource, value[1] as Int, *Array<Any>(value.size - 2) { value[it + 2]!! })
        else -> value as String
    }
}

// A value of any kind, as it is: not given, or failed, is null.
fun UiScope.given(block: UiBlock, name: String): Any? =
    if (block.attr(name) == null) null
    else
        try {
            eval(block.required(name))
        } catch (e: RuntimeException) {
            run.state.logger.e(e) { "[UiDraw] ${e.message}" }
            run.values["error"] = (e.message ?: e.toString()).take(300)
            null
        }

// What a `for` goes over: a list or a table's rows, which `size` and `item` take. One that fails, or is neither, is
// no rows.
fun UiScope.rows(block: UiBlock, name: String): Any =
    try {
        val over = eval(block.required(name))
        if (over is UiRows || over is List<*>) over else error("${block.kind} at line ${block.line}: $name is neither a list nor a table's rows")
    } catch (e: RuntimeException) {
        run.state.logger.e(e) { "[UiDraw] ${e.message}" }
        run.values["error"] = (e.message ?: e.toString()).take(300)
        emptyList<Any?>()
    }

// A list of words, or one word alone as a list of one: not given, or failed, is none.
fun UiScope.words(block: UiBlock, name: String): List<String> =
    if (block.attr(name) == null) emptyList()
    else
        try {
            val value = eval(block.required(name))
            if (value is List<*>) value.map { text(it) } else listOf(text(value))
        } catch (e: RuntimeException) {
            run.state.logger.e(e) { "[UiDraw] ${e.message}" }
            run.values["error"] = (e.message ?: e.toString()).take(300)
            emptyList()
        }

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
