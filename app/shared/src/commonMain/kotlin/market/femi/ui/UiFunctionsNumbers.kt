package market.femi.ui

import io.ktor.client.request.get
import kotlinx.datetime.number
import kotlinx.datetime.plus

fun UiScope.functionMax(args: List<Any?>): Any? = maxOf(number(args[0]), number(args[1]))

fun UiScope.functionMin(args: List<Any?>): Any? = minOf(number(args[0]), number(args[1]))

fun UiScope.functionAbs(args: List<Any?>): Any? = kotlin.math.abs(number(args.single()))

fun UiScope.functionRound(args: List<Any?>): Any? = kotlin.math.round(number(args.single()))

fun UiScope.functionFloor(args: List<Any?>): Any? = kotlin.math.floor(number(args.single()))

fun UiScope.functionRange(args: List<Any?>): Any? =
    (number(args[0]).toLong() until number(args[1]).toLong()).map { it.toDouble() }
