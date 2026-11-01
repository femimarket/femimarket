package market.femi.ui

import io.ktor.client.request.get
import kotlinx.datetime.plus

val INSTANCE_SKIPPED = setOf("load", "effect", "measure")

fun skippedInInstance(node: UiBlock): Boolean =
    node.kind in INSTANCE_SKIPPED || node.kind.startsWith("on_")

fun UiScope.instanceOf(node: UiBlock): List<UiNode> =
    when (node.kind) {
        "arg" -> instanceValue(node, run.values[node.label])
        "state" ->
            if (isPlain(run.values[node.label])) instanceValue(node, run.values[node.label])
            else emptyList()
        "if" -> instanceIf(node)
        "for" -> instanceFor(node)
        else -> listOf(instanceBlock(node))
    }

fun isPlain(value: Any?): Boolean =
    when (value) {
        null,
        is String,
        is Boolean,
        is Number -> true
        is ULong,
        is UInt,
        is UShort,
        is UByte -> true
        else -> false
    }

fun UiScope.instanceValue(node: UiBlock, value: Any?): List<UiNode> =
    listOf(
        UiBlock(
            node.kind,
            node.labels,
            listOf(UiAttr("value", literal(value), node.line)),
            node.line,
        ),
    )

fun UiScope.instanceIf(node: UiBlock): List<UiNode> =
    if (truth(eval(node.required("when"))))
        instance(node.body.filterNot { it is UiBlock && it.kind == "else" })
    else node.blocks("else").flatMap { otherwise -> instance(otherwise.body) }

fun UiScope.instanceFor(node: UiBlock): List<UiNode> {
    val over = eval(node.required("over"))
    val name = node.literal("as")
    return (0 until size(over)).flatMap { position ->
        with(name, item(over, position)).instance(node.body)
    }
}

fun UiScope.instanceBlock(node: UiBlock): UiBlock =
    UiBlock(
        node.kind,
        node.labels,
        node.body
            .filter { child -> child is UiAttr && child.name != "when" }
            .map { child ->
                child as UiAttr
                UiAttr(child.name, literal(eval(child.expr)), child.line)
            } + instanceChildren(node),
        node.line,
    )

fun UiScope.instanceChildren(node: UiBlock): List<UiNode> {
    val box = run.boxes[node.line]
    return when (node.kind) {
        "swipe_row" -> with("start_to_end", false).instance(node.body)
        "constraints" ->
            with("max_width", if (box == null) 0.0 else box.first)
                .with("max_height", if (box == null) 0.0 else box.second)
                .instance(node.body)
        else -> instance(node.body)
    }
}
