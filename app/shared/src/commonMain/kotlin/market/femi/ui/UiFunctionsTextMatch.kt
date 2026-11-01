package market.femi.ui

import io.ktor.client.request.get
import kotlinx.datetime.number
import kotlinx.datetime.plus

fun UiScope.functionContains(args: List<Any?>): Any? =
    when (val of = args[0]) {
        is String -> of.contains(text(args[1]))
        null -> error("contains of nothing")
        else -> positionOf(of, args[1]) != -1
    }

fun UiScope.functionStartsWith(args: List<Any?>): Any? = text(args[0]).startsWith(text(args[1]))

fun UiScope.functionEndsWith(args: List<Any?>): Any? = text(args[0]).endsWith(text(args[1]))

fun UiScope.functionReplace(args: List<Any?>): Any? =
    text(args[0]).replace(text(args[1]), text(args[2]))

fun UiScope.functionSubstr(args: List<Any?>): Any? =
    text(args[0]).substring(number(args[1]).toInt(), number(args[2]).toInt())
