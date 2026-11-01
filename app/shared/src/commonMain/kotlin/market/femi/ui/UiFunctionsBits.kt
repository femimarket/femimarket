package market.femi.ui

import io.ktor.client.request.get
import kotlinx.datetime.number
import kotlinx.datetime.plus

fun UiScope.functionShr(args: List<Any?>): Any? =
    (number(args[0]).toLong() shr number(args[1]).toInt()).toDouble()

fun UiScope.functionShl(args: List<Any?>): Any? =
    (number(args[0]).toLong() shl number(args[1]).toInt()).toDouble()

fun UiScope.functionMasked(args: List<Any?>): Any? =
    (number(args[0]).toLong() and number(args[1]).toLong()).toDouble()

fun UiScope.functionBitOr(args: List<Any?>): Any? =
    (number(args[0]).toLong() or number(args[1]).toLong()).toDouble()

fun UiScope.functionBitXor(args: List<Any?>): Any? =
    (number(args[0]).toLong() xor number(args[1]).toLong()).toDouble()
