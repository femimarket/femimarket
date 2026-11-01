package market.femi.ui

import kotlinx.serialization.ExperimentalSerializationApi
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.add
import kotlinx.serialization.json.boolean
import kotlinx.serialization.json.buildJsonArray
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.double
import kotlinx.serialization.json.int
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put
import kotlinx.serialization.json.putJsonArray
import kotlinx.serialization.json.putJsonObject

@OptIn(ExperimentalSerializationApi::class)
val AppJson = Json {
    encodeDefaults = true
    explicitNulls = false
    ignoreUnknownKeys = true
}

fun uiBody(element: JsonElement): List<UiNode> =
    element.jsonArray.map { item ->
        val entry = item.jsonObject
        when {
            entry.containsKey("block") -> {
                val block = entry.getValue("block").jsonObject
                UiBlock(
                    kind = block.getValue("kind").jsonPrimitive.content,
                    labels = block.getValue("labels").jsonArray.map { it.jsonPrimitive.content },
                    body = uiBody(block.getValue("body")),
                    line = block.getValue("line").jsonPrimitive.int,
                )
            }
            entry.containsKey("attr") -> {
                val attr = entry.getValue("attr").jsonObject
                UiAttr(
                    name = attr.getValue("name").jsonPrimitive.content,
                    expr = uiExpr(attr.getValue("expr")),
                    line = attr.getValue("line").jsonPrimitive.int,
                )
            }
            else -> error("a tree item is neither a block nor an attribute: $entry")
        }
    }

val EXPR_READERS: Map<String, (JsonElement) -> UiExpr> =
    mapOf(
        "str" to { inner -> UiStr(inner.jsonPrimitive.content) },
        "tpl" to
            { inner ->
                UiTpl(
                    inner.jsonArray.map { part ->
                        val piece = part.jsonObject
                        when {
                            piece.containsKey("lit") ->
                                UiStr(piece.getValue("lit").jsonPrimitive.content)
                            piece.containsKey("expr") -> uiExpr(piece.getValue("expr"))
                            else -> error("a template part is neither lit nor expr: $piece")
                        }
                    },
                )
            },
        "num" to { inner -> UiNum(inner.jsonPrimitive.double) },
        "bool" to { inner -> UiBool(inner.jsonPrimitive.boolean) },
        "null" to { inner -> UiNull },
        "list" to { inner -> UiList(inner.jsonArray.map { uiExpr(it) }) },
        "obj" to
            { inner ->
                UiObj(
                    inner.jsonArray.map { entry ->
                        entry.jsonObject.getValue("key").jsonPrimitive.content to
                            uiExpr(entry.jsonObject.getValue("expr"))
                    },
                )
            },
        "var" to { inner -> UiVar(inner.jsonPrimitive.content) },
        "get" to
            { inner ->
                UiGet(
                    uiExpr(inner.jsonObject.getValue("of")),
                    inner.jsonObject.getValue("key").jsonPrimitive.content,
                )
            },
        "index" to
            { inner ->
                UiIndex(
                    uiExpr(inner.jsonObject.getValue("of")),
                    uiExpr(inner.jsonObject.getValue("at")),
                )
            },
        "call" to
            { inner ->
                UiCall(
                    inner.jsonObject.getValue("name").jsonPrimitive.content,
                    inner.jsonObject.getValue("args").jsonArray.map { uiExpr(it) },
                )
            },
        "op" to
            { inner ->
                UiOp(
                    inner.jsonObject.getValue("op").jsonPrimitive.content,
                    uiExpr(inner.jsonObject.getValue("left")),
                    uiExpr(inner.jsonObject.getValue("right")),
                )
            },
        "not" to { inner -> UiNot(uiExpr(inner)) },
        "neg" to { inner -> UiNeg(uiExpr(inner)) },
        "cond" to
            { inner ->
                UiCond(
                    uiExpr(inner.jsonObject.getValue("if")),
                    uiExpr(inner.jsonObject.getValue("then")),
                    uiExpr(inner.jsonObject.getValue("else")),
                )
            },
    )

fun uiExpr(element: JsonElement): UiExpr {
    val expr = element.jsonObject
    val kind = expr.keys.single()
    val reader = EXPR_READERS[kind] ?: error("an expression of an unknown kind: $kind")
    return reader(expr.getValue(kind))
}

fun uiJson(nodes: List<UiNode>): JsonArray = buildJsonArray {
    for (node in nodes) add(
        when (node) {
            is UiBlock ->
                buildJsonObject {
                    putJsonObject("block") {
                        put("kind", node.kind)
                        putJsonArray("labels") { node.labels.forEach { add(it) } }
                        put("line", node.line)
                        put("body", uiJson(node.body))
                    }
                }
            is UiAttr ->
                buildJsonObject {
                    putJsonObject("attr") {
                        put("name", node.name)
                        put("line", node.line)
                        put("expr", uiJsonExpr(node.expr))
                    }
                }
        },
    )
}

fun uiJsonExpr(expr: UiExpr): JsonObject =
    when (expr) {
        is UiStr,
        is UiTpl,
        is UiNum,
        is UiBool,
        UiNull -> jsonLiteral(expr)
        is UiList,
        is UiObj -> jsonCollection(expr)
        is UiVar,
        is UiGet,
        is UiIndex,
        is UiCall -> jsonAccess(expr)
        is UiOp,
        is UiNot,
        is UiNeg,
        is UiCond -> jsonLogic(expr)
    }

fun jsonLiteral(expr: UiExpr): JsonObject =
    when (expr) {
        is UiStr -> buildJsonObject { put("str", expr.value) }
        is UiTpl ->
            buildJsonObject {
                putJsonArray("tpl") {
                    for (part in expr.parts) add(
                        if (part is UiStr) buildJsonObject { put("lit", part.value) }
                        else buildJsonObject { put("expr", uiJsonExpr(part)) },
                    )
                }
            }
        is UiNum -> buildJsonObject { put("num", expr.value) }
        is UiBool -> buildJsonObject { put("bool", expr.value) }
        UiNull -> buildJsonObject { put("null", JsonNull) }
        else -> error("not a literal expression: $expr")
    }

fun jsonCollection(expr: UiExpr): JsonObject =
    when (expr) {
        is UiList ->
            buildJsonObject { putJsonArray("list") { expr.items.forEach { add(uiJsonExpr(it)) } } }
        is UiObj ->
            buildJsonObject {
                putJsonArray("obj") {
                    expr.entries.forEach { (key, value) ->
                        add(
                            buildJsonObject {
                                put("key", key)
                                put("expr", uiJsonExpr(value))
                            },
                        )
                    }
                }
            }
        else -> error("not a collection expression: $expr")
    }

fun jsonAccess(expr: UiExpr): JsonObject =
    when (expr) {
        is UiVar -> buildJsonObject { put("var", expr.name) }
        is UiGet ->
            buildJsonObject {
                putJsonObject("get") {
                    put("of", uiJsonExpr(expr.of))
                    put("key", expr.key)
                }
            }
        is UiIndex ->
            buildJsonObject {
                putJsonObject("index") {
                    put("of", uiJsonExpr(expr.of))
                    put("at", uiJsonExpr(expr.at))
                }
            }
        is UiCall ->
            buildJsonObject {
                putJsonObject("call") {
                    put("name", expr.name)
                    putJsonArray("args") { expr.args.forEach { add(uiJsonExpr(it)) } }
                }
            }
        else -> error("not a access expression: $expr")
    }

fun jsonLogic(expr: UiExpr): JsonObject =
    when (expr) {
        is UiOp ->
            buildJsonObject {
                putJsonObject("op") {
                    put("op", expr.op)
                    put("left", uiJsonExpr(expr.left))
                    put("right", uiJsonExpr(expr.right))
                }
            }
        is UiNot -> buildJsonObject { put("not", uiJsonExpr(expr.of)) }
        is UiNeg -> buildJsonObject { put("neg", uiJsonExpr(expr.of)) }
        is UiCond ->
            buildJsonObject {
                putJsonObject("cond") {
                    put("if", uiJsonExpr(expr.test))
                    put("then", uiJsonExpr(expr.then))
                    put("else", uiJsonExpr(expr.orElse))
                }
            }
        else -> error("not a logic expression: $expr")
    }

fun uiPrimitive(value: Any?): JsonElement =
    when (value) {
        null -> JsonNull
        is String -> JsonPrimitive(value)
        is Boolean -> JsonPrimitive(value)
        is Double -> JsonPrimitive(value)
        else -> error("not a json primitive: $value")
    }
