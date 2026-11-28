package market.femi.ui

import io.ktor.client.request.get
import kotlinx.datetime.number
import kotlinx.datetime.plus

fun UiScope.functionAppend(args: List<Any?>): Any? {
    val old = list(args[0])
    if (old is UiAppended && old.size == old.items.size) {
        old.items.add(args[1])
        return UiAppended(old.items, old.size + 1)
    }
    val items = ArrayList(old)
    items.add(args[1])
    return UiAppended(items, items.size)
}

fun UiScope.functionRemove(args: List<Any?>): Any? {
    val position = positionOf(args[0], args[1])
    return if (position == -1) list(args[0])
    else list(args[0]).filterIndexed { index, _ -> index != position }
}

fun UiScope.functionRemoveAt(args: List<Any?>): Any? =
    list(args[0]).filterIndexed { index, _ -> index != number(args[1]).toInt() }

fun UiScope.functionSetAt(args: List<Any?>): Any? =
    list(args[0]).mapIndexed { index, value ->
        if (index == number(args[1]).toInt()) args[2] else value
    }

fun UiScope.functionFirst(args: List<Any?>): Any? = item(args.single(), 0)

fun UiScope.functionLast(args: List<Any?>): Any? = item(args.single(), size(args.single()) - 1)

fun UiScope.functionSlice(args: List<Any?>): Any? =
    list(args[0]).subList(number(args[1]).toInt(), number(args[2]).toInt())

fun UiScope.functionIndexOf(args: List<Any?>): Any? = positionOf(args[0], args[1]).toDouble()

fun UiScope.functionSortBy(args: List<Any?>): Any? =
    list(args[0]).sortedWith { left, right ->
        compare(get(left, text(args[1])), get(right, text(args[1])))
    }

fun UiScope.functionReverse(args: List<Any?>): Any? = list(args.single()).reversed()
