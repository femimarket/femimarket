package market.femi.ui

import io.ktor.client.request.get
import kotlin.time.Instant
import kotlinx.datetime.LocalDate
import kotlinx.datetime.TimeZone
import kotlinx.datetime.number
import kotlinx.datetime.plus
import kotlinx.datetime.toLocalDateTime

fun UiScope.get(of: Any?, key: String): Any? =
    when (of) {
        is UiRecordRow -> of.read(key)
        is Map<*, *> -> if (of.containsKey(key)) of[key] else error("no key named $key")
        null -> error("$key of nothing")
        else -> error("$key of something that is not an object")
    }

fun UiScope.index(of: Any?, at: Any?): Any? =
    when (of) {
        is UiRows -> of.row(number(at).toInt())
        is List<*> -> of[number(at).toInt()]
        is Map<*, *> -> get(of, text(at))
        null -> error("an index into nothing")
        else -> error("an index into something that is neither a list nor an object")
    }

fun UiScope.size(of: Any?): Int =
    when (of) {
        is UiRows -> of.count
        is List<*> -> of.size
        is String -> of.length
        is Map<*, *> -> of.size
        null -> error("the size of nothing")
        else -> error("the size of something that is not a list, text or object")
    }

fun UiScope.item(of: Any?, position: Int): Any? =
    when (of) {
        is UiRows -> of.row(position)
        is List<*> -> of[position]
        null -> error("an item of nothing")
        else -> error("an item of something that is not a list")
    }

fun UiScope.list(of: Any?): List<Any?> =
    when (of) {
        is List<*> -> of
        null -> error("a list of nothing")
        else -> error("a list function takes a list")
    }

fun UiScope.map(of: Any?): LinkedHashMap<String, Any?> =
    when (of) {
        is UiRecordRow ->
            LinkedHashMap<String, Any?>().also { copy ->
                for ((key, field) in of.rows.record.fields) copy[key] = of.read(field)
            }
        is Map<*, *> ->
            LinkedHashMap<String, Any?>().also { copy ->
                for ((key, value) in of) copy[text(key)] = value
            }
        null -> error("an object of nothing")
        else -> error("not an object: $of")
    }

fun UiScope.positionOf(of: Any?, wanted: Any?): Int {
    var found = -1
    for (position in 0 until size(of)) {
        if (same(item(of, position), wanted)) {
            found = position
            break
        }
    }
    return found
}

fun UiScope.compare(left: Any?, right: Any?): Int =
    when {
        left is String || right is String -> text(left).compareTo(text(right))
        else -> number(left).compareTo(number(right))
    }

fun UiScope.millisDate(value: Any?): LocalDate =
    Instant.fromEpochMilliseconds(number(value).toLong()).toLocalDateTime(TimeZone.UTC).date
