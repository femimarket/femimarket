package market.femi.ui

import io.ktor.client.request.get
import kotlinx.datetime.number
import kotlinx.datetime.plus

fun UiScope.navigate(block: UiBlock) {
    val b = block.attr("b")
    val route =
        UiRoute(block.literal("screen"), long(block, "a"), if (b == null) "" else text(eval(b)))
    val replace = block.attr("replace")
    if (replace != null && truth(eval(replace)))
        run.state.nav.replaceTop(route)
    else run.state.nav.navigateTo(route)
}

fun UiScope.long(block: UiBlock, name: String): Long {
    val expr = block.attr(name)
    return if (expr == null) 0L else number(eval(expr)).toLong()
}

fun UiScope.setOnly(body: List<UiNode>): Boolean = body.all {
    it is UiAttr ||
        (it is UiBlock &&
            (it.kind == "set" ||
                it.kind == "scroll_to" ||
                ((it.kind == "if" || it.kind == "else" || it.kind == "for") && setOnly(it.body))))
}

fun UiScope.instance(nodes: List<UiNode>): List<UiNode> = buildList {
    for (node in nodes) if (node is UiBlock && !skippedInInstance(node)) addAll(instanceOf(node))
}

fun UiScope.literal(value: Any?): UiExpr =
    when (value) {
        null -> UiNull
        is String -> UiStr(value)
        is Boolean -> UiBool(value)
        is Double -> UiNum(value)
        is List<*> -> UiList(value.map { literal(it) })
        is Map<*, *> -> UiObj(value.entries.map { (key, item) -> text(key) to literal(item) })
        is Number,
        is ULong,
        is UInt,
        is UShort,
        is UByte -> UiNum(number(value))
        is ByteArray -> UiStr("${value.size} bytes")
        else -> UiNull
    }
