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

fun UiScope.evalLiteral(expr: UiExpr): Any? =
    when (expr) {
        is UiStr -> expr.value
        is UiTpl -> buildString { for (part in expr.parts) append(text(eval(part))) }
        is UiNum -> expr.value
        is UiBool -> expr.value
        else -> null
    }

fun UiScope.evalCollection(expr: UiExpr): Any? =
    when (expr) {
        is UiList -> expr.items.map { eval(it) }
        is UiObj ->
            LinkedHashMap<String, Any?>().also { map ->
                for ((key, value) in expr.entries) map[key] = eval(value)
            }
        else -> error("not a collection: $expr")
    }

fun UiScope.evalOp(expr: UiOp): Any? =
    when (expr.op) {
        "&&" -> truth(eval(expr.left)) && truth(eval(expr.right))
        "||" -> truth(eval(expr.left)) || truth(eval(expr.right))
        else -> op(expr.op, eval(expr.left), eval(expr.right))
    }

fun UiScope.evalLogic(expr: UiExpr): Any? =
    when (expr) {
        is UiNot -> !truth(eval(expr.of))
        is UiNeg -> -number(eval(expr.of))
        is UiCond -> if (truth(eval(expr.test))) eval(expr.then) else eval(expr.orElse)
        else -> error("not a logic expression: $expr")
    }
