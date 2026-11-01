package market.femi.ui

import io.ktor.client.request.get
import io.ktor.http.encodeURLParameter
import kotlinx.datetime.number
import kotlinx.datetime.plus

fun UiScope.functionNumber(args: List<Any?>): Any? =
    when (val value = args.single()) {
        is String -> value.toDoubleOrNull()
        null -> null
        else -> number(value)
    }

fun UiScope.functionDigits(args: List<Any?>): Any? = text(args.single()).filter { it.isDigit() }

fun UiScope.functionStr(args: List<Any?>): Any? = text(args.single())

fun UiScope.functionLen(args: List<Any?>): Any? = text(args.single()).length.toDouble()

fun UiScope.functionUpper(args: List<Any?>): Any? = text(args.single()).uppercase()

fun UiScope.functionLower(args: List<Any?>): Any? = text(args.single()).lowercase()

fun UiScope.functionTrim(args: List<Any?>): Any? = text(args.single()).trim()

fun UiScope.functionUrlEncode(args: List<Any?>): Any? = text(args.single()).encodeURLParameter()

fun UiScope.functionBlank(args: List<Any?>): Any? = text(args.single()).isBlank()

fun UiScope.functionCapitalize(args: List<Any?>): Any? =
    text(args.single()).replaceFirstChar { it.uppercase() }
