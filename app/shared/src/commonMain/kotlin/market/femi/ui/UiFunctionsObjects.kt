package market.femi.ui

import io.ktor.client.request.get
import kotlinx.datetime.number
import kotlinx.datetime.plus

fun UiScope.functionObj(args: List<Any?>): Any? = map(args.single())

fun UiScope.functionGet(args: List<Any?>): Any? = get(args[0], text(args[1]))

fun UiScope.functionHas(args: List<Any?>): Any? =
    when (val of = args[0]) {
        is Map<*, *> -> of.containsKey(text(args[1]))
        null -> error("has of nothing")
        else -> error("not an object: $of")
    }

fun UiScope.functionPut(args: List<Any?>): Any? = map(args[0]).also { it[text(args[1])] = args[2] }

fun UiScope.functionMerge(args: List<Any?>): Any? = map(args[0]).also { it.putAll(map(args[1])) }

fun UiScope.functionPick(args: List<Any?>): Any? {
    val from = map(args[0])
    return LinkedHashMap<String, Any?>().also { picked ->
        for (key in list(args[1])) picked[text(key)] = get(from, text(key))
    }
}

fun UiScope.functionDiffers(args: List<Any?>): Any? {
    return size(args[0]) != size(args[1]) ||
        (0 until size(args[0])).any { position ->
            val left = item(args[0], position)
            val right = item(args[1], position)
            !same(left, right)
        }
}

fun UiScope.functionKeys(args: List<Any?>): Any? = map(args.single()).keys.toList()
