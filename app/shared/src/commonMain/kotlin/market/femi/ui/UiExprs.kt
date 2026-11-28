package market.femi.ui

import io.ktor.client.request.get
import kotlinx.datetime.number
import kotlinx.datetime.plus

val OPERATORS: Map<String, UiScope.(Any?, Any?) -> Any?> =
    mapOf(
        "==" to { left, right -> same(left, right) },
        "!=" to { left, right -> !same(left, right) },
        "<" to { left, right -> number(left) < number(right) },
        ">" to { left, right -> number(left) > number(right) },
        "<=" to { left, right -> number(left) <= number(right) },
        ">=" to { left, right -> number(left) >= number(right) },
        "+" to { left, right -> plus(left, right) },
        "-" to { left, right -> number(left) - number(right) },
        "*" to { left, right -> number(left) * number(right) },
        "/" to { left, right -> number(left) / number(right) },
        "%" to { left, right -> number(left) % number(right) },
    )

fun plus(left: Any?, right: Any?): Any =
    if (left is String || right is String) text(left) + text(right)
    else number(left) + number(right)
