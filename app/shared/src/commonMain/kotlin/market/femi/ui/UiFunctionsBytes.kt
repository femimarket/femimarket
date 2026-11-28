package market.femi.ui

import kotlin.io.encoding.Base64
import io.ktor.client.request.get
import kotlinx.datetime.number
import kotlinx.datetime.plus

fun UiScope.functionBase64(args: List<Any?>): Any? = Base64.encode(args.single() as ByteArray)

fun UiScope.functionFromBase64(args: List<Any?>): Any? = Base64.decode(text(args.single()))

fun UiScope.functionBytesLen(args: List<Any?>): Any? = (args.single() as ByteArray).size.toDouble()

fun UiScope.functionBytesNumber(args: List<Any?>): Any? {
    val bytes = args[0] as ByteArray
    val from = number(args[1]).toInt()
    return (0 until number(args[2]).toInt())
        .fold(0L) { total, index ->
            total or ((bytes[from + index].toLong() and BYTE_MASK) shl (BITS_PER_BYTE * index))
        }
        .toDouble()
}

fun UiScope.functionBytesText(args: List<Any?>): Any? =
    (args[0] as ByteArray).decodeToString(
        number(args[1]).toInt(),
        number(args[2]).toInt(),
    )

fun UiScope.functionBytesNew(args: List<Any?>): Any? = ByteArray(number(args.single()).toInt())

fun UiScope.functionBytesPutNumber(args: List<Any?>): Any? {
    val bytes = (args[0] as ByteArray).copyOf()
    val from = number(args[1]).toInt()
    val value = number(args[3]).toLong()
    for (index in 0 until number(args[2]).toInt()) bytes[from + index] =
        (value shr (BITS_PER_BYTE * index)).toByte()
    return bytes
}

fun UiScope.functionBytesPutText(args: List<Any?>): Any? {
    val bytes = (args[0] as ByteArray).copyOf()
    val from = number(args[1]).toInt()
    val encoded = text(args[2]).encodeToByteArray()
    encoded.copyInto(bytes, from, 0, minOf(encoded.size, bytes.size - from))
    return bytes
}

// bytes_join(list): the byte arrays of a list one after another.
fun UiScope.functionBytesJoin(args: List<Any?>): Any? {
    val parts = list(args.single())
    val joined = ByteArray(parts.sumOf { (it as ByteArray).size })
    var at = 0
    for (part in parts) {
        (part as ByteArray).copyInto(joined, at)
        at += part.size
    }
    return joined
}

// bytes_slice(bytes, from, count): that part of the bytes, or of rows' bytes.
fun UiScope.functionBytesSlice(args: List<Any?>): Any? {
    val all = bytes(args[0])
    val from = number(args[1]).toInt()
    return all.copyOfRange(from, from + number(args[2]).toInt())
}

// rows_put(rows, position, field, value) or rows_put(rows, position, { field = value, … }): the rows' bytes with
// those fields of that row changed; a number little-endian in the field's bytes, text zero padded and cut to the
// field's size, a uuid as its 16 bytes.
@OptIn(kotlin.uuid.ExperimentalUuidApi::class)
fun UiScope.functionRowsPut(args: List<Any?>): Any? {
    val rows = args[0] as? UiRows ?: error("rows_put takes rows")
    val position = number(args[1]).toInt()
    if (position < 0 || position >= rows.count) error("row $position of ${rows.count} ${rows.record.name} rows")
    val values: Map<*, *> = if (args.size == 3) args[2] as? Map<*, *> ?: error("rows_put takes a field and a value, or an object of them") else mapOf(text(args[2]) to args[3])
    val changed = rows.bytes.copyOf()
    for ((name, value) in values) {
        val field = rows.record.fields[text(name)] ?: error("${rows.record.name} has no field ${text(name)}")
        val from = position * rows.record.size + field.at
        if (field.text) {
            changed.fill(0, from, from + field.size)
            val encoded = text(value).encodeToByteArray()
            encoded.copyInto(changed, from, 0, minOf(encoded.size, field.size))
        } else if (field.uuid) {
            kotlin.uuid.Uuid.parse(text(value)).toByteArray().copyInto(changed, from)
        } else {
            val number = number(value).toLong()
            for (index in 0 until field.size) changed[from + index] = (number shr (BITS_PER_BYTE * index)).toByte()
        }
    }
    return changed
}

// rows_without(rows, field, value): the bytes of the rows whose field is not that value.
fun UiScope.functionRowsWithout(args: List<Any?>): Any? {
    val rows = args[0] as? UiRows ?: error("rows_without takes rows")
    val field = text(args[1])
    val kept = ArrayList<Int>()
    for (position in 0 until rows.count) if (!same(rows.row(position).read(field), args[2])) kept.add(position)
    val size = rows.record.size
    val out = ByteArray(kept.size * size)
    for ((index, position) in kept.withIndex()) rows.bytes.copyInto(out, index * size, position * size, (position + 1) * size)
    return out
}
