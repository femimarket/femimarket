package market.femi.ui

sealed interface UiNode {
    val line: Int
}

class UiBlock(
    val kind: String,
    val labels: List<String>,
    val body: List<UiNode>,
    override val line: Int,
) : UiNode {
    val label: String
        get() = if (labels.isEmpty()) error("$kind at line $line has no label") else labels[0]

    fun attr(name: String): UiExpr? {
        for (node in body) if (node is UiAttr && node.name == name) return node.expr
        return null
    }

    fun required(name: String): UiExpr {
        val expr = attr(name)
        if (expr == null) error("$kind at line $line has no $name")
        return expr
    }

    fun literal(name: String): String {
        val expr = required(name)
        if (expr !is UiStr) error("$name of $kind at line $line is not plain text")
        return expr.value
    }

    fun blocks(kind: String): List<UiBlock> =
        body.filter { it is UiBlock && it.kind == kind }.map { it as UiBlock }
}

class UiAttr(val name: String, val expr: UiExpr, override val line: Int) : UiNode

sealed interface UiExpr

class UiStr(val value: String) : UiExpr

class UiTpl(val parts: List<UiExpr>) : UiExpr

class UiNum(val value: Double) : UiExpr

class UiBool(val value: Boolean) : UiExpr

object UiNull : UiExpr

class UiList(val items: List<UiExpr>) : UiExpr

class UiObj(val entries: List<Pair<String, UiExpr>>) : UiExpr

class UiVar(val name: String) : UiExpr

class UiGet(val of: UiExpr, val key: String) : UiExpr

class UiIndex(val of: UiExpr, val at: UiExpr) : UiExpr

class UiCall(val name: String, val args: List<UiExpr>) : UiExpr

class UiOp(val op: String, val left: UiExpr, val right: UiExpr) : UiExpr

class UiNot(val of: UiExpr) : UiExpr

class UiNeg(val of: UiExpr) : UiExpr

class UiCond(val test: UiExpr, val then: UiExpr, val orElse: UiExpr) : UiExpr
