package market.femi.ui

import io.ktor.client.request.get
import kotlinx.datetime.number
import kotlinx.datetime.plus

fun UiScope.functionSize(args: List<Any?>): Any? = size(args.single()).toDouble()

fun UiScope.functionEmpty(args: List<Any?>): Any? = size(args.single()) == 0

fun UiScope.functionFindMasked(args: List<Any?>): Any? {
    val rows = args[0]
    val field = text(args[1])
    val mask = number(args[2]).toLong()
    val wanted = number(args[3]).toLong()
    var found = -1
    for (position in 0 until size(rows)) {
        if ((number(get(item(rows, position), field)).toLong() and mask) == wanted) {
            found = position
            break
        }
    }
    if (found == -1) error("no row whose $field masked by $mask is $wanted")
    return found.toDouble()
}

fun UiScope.functionFind(args: List<Any?>): Any? {
    val rows = args[0]
    val field = text(args[1])
    var found = -1
    for (position in 0 until size(rows)) {
        if (same(get(item(rows, position), field), args[2])) {
            found = position
            break
        }
    }
    return found.toDouble()
}

fun UiScope.functionCountWhere(args: List<Any?>): Any? {
    val rows = args[0]
    val field = text(args[1])
    var found = 0
    for (position in 0 until size(rows)) if (same(get(item(rows, position), field), args[2]))
        found += 1
    return found.toDouble()
}

fun UiScope.functionSum(args: List<Any?>): Any? {
    val rows = args[0]
    val field = text(args[1])
    var total = 0.0
    for (position in 0 until size(rows)) total += number(get(item(rows, position), field))
    return total
}
