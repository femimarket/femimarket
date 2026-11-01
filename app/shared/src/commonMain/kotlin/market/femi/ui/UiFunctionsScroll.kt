package market.femi.ui

import io.ktor.client.request.get
import kotlinx.datetime.plus

fun UiScope.functionScrollOffset(args: List<Any?>): Any? =
    run.scroll(text(args.single())).value / run.density.toDouble()

fun UiScope.functionScrollMax(args: List<Any?>): Any? =
    run.scroll(text(args.single())).maxValue / run.density.toDouble()

fun UiScope.functionCanScrollForward(args: List<Any?>): Any? {
    val list = run.lists[text(args.single())]
    return list != null && list.canScrollForward
}

fun UiScope.functionVisibleKeys(args: List<Any?>): Any? {
    val list = run.lists[text(args.single())]
    return if (list == null) emptyList() else list.layoutInfo.visibleItemsInfo.map { it.key }
}
