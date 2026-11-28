@file:OptIn(kotlin.uuid.ExperimentalUuidApi::class)

package market.femi.ui

import kotlin.uuid.Uuid

/** A record a page declares: its size in bytes and each field's place, so an answer is read where it sits. */
class UiRecord(val name: String, val size: Int, val fields: Map<String, UiField>)

/** One field of a record: `at` bytes from the row's start, `size` bytes long: text, a UUID's 16 bytes or a little-endian number. */
class UiField(val at: Int, val size: Int, val text: Boolean, val uuid: Boolean, val slot: Int)

/** An answer read as rows of a record: its bytes as they came. */
class UiRows(val bytes: ByteArray, val record: UiRecord) {
    val count: Int
        get() = bytes.size / record.size

    // Each field's value once a row has read it, so a redraw shows it again without decoding the bytes again.
    val values = arrayOfNulls<Any?>(count * record.fields.size)

    // The row last asked for, so `rows[i].a`, `rows[i].b` in one step share it.
    var lastRow: UiRecordRow? = null
}

/** One row of an answer: the answer and the row's place in it. */
class UiRecordRow(val rows: UiRows, val position: Int)

// `record "song" { size = 4416  name = text(64, 128) }`: every field a text(at, size), a number(at, size) or a
// uuid(at) of plain numbers, inside the size. A uuid is its 16 bytes, as RFC 9562 lays them out.
fun uiRecord(block: UiBlock): UiRecord {
    val size = block.required("size")
    if (size !is UiNum) error("record ${block.label} has a size that is not a plain number")
    val fields = HashMap<String, UiField>()
    for (node in block.body) if (node is UiAttr && node.name != "size") {
        val call = node.expr
        if (call !is UiCall || call.name !in setOf("text", "number", "uuid") || call.args.size != (if (call.name == "uuid") 1 else 2))
            error("${node.name} of record ${block.label} is not text(at, size), number(at, size) or uuid(at)")
        val at = call.args[0]
        val length = if (call.name == "uuid") UiNum(Uuid.SIZE_BYTES.toDouble()) else call.args[1]
        if (at !is UiNum || length !is UiNum) error("${node.name} of record ${block.label} has a place that is not plain numbers")
        if (at.value + length.value > size.value)
            error("${node.name} of record ${block.label} ends at ${at.value + length.value}, past its size ${size.value}")
        if (call.name == "number" && length.value > 8) error("${node.name} of record ${block.label} is a number over 8 bytes")
        fields[node.name] = UiField(at.value.toInt(), length.value.toInt(), call.name == "text", call.name == "uuid", fields.size)
    }
    return UiRecord(block.label, size.value.toInt(), fields)
}

fun UiRows.row(position: Int): UiRecordRow {
    if (position < 0 || position >= count) error("row $position of $count ${record.name} rows")
    val last = lastRow
    if (last != null && last.position == position) return last
    val row = UiRecordRow(this, position)
    lastRow = row
    return row
}

// A text field ends at its first zero byte; a uuid reads as Kotlin's Uuid writes one; a number is little-endian.
fun UiRecordRow.read(name: String): Any? {
    val record = rows.record
    return read(record.fields[name] ?: error("${record.name} has no field $name"))
}

fun UiRecordRow.read(field: UiField): Any? {
    val record = rows.record
    val slot = position * record.fields.size + field.slot
    val kept = rows.values[slot]
    if (kept != null) return kept
    val bytes = rows.bytes
    val from = position * record.size + field.at
    val value: Any =
        if (field.text) {
            var end = from
            while (end < from + field.size && bytes[end] != 0.toByte()) end++
            bytes.decodeToString(from, end)
        } else if (field.uuid) {
            Uuid.fromByteArray(bytes.copyOfRange(from, from + field.size)).toString()
        } else {
            var number = 0L
            for (index in 0 until field.size) number = number or ((bytes[from + index].toLong() and BYTE_MASK) shl (BITS_PER_BYTE * index))
            number.toDouble()
        }
    rows.values[slot] = value
    return value
}

// record(name, { field = value, … }): one array of the record's size, each named field written into its place.
fun UiScope.functionRecord(args: List<Any?>): Any? {
    val record = run.records[text(args[0])] ?: error("no record named ${text(args[0])}")
    val values = args[1] as? Map<*, *> ?: error("record ${record.name} takes an object of its fields")
    val bytes = ByteArray(record.size)
    for ((key, value) in values) {
        val field = record.fields[text(key)] ?: error("${record.name} has no field ${text(key)}")
        if (field.text) {
            val encoded = text(value).encodeToByteArray()
            encoded.copyInto(bytes, field.at, 0, minOf(encoded.size, field.size))
        } else if (field.uuid) {
            Uuid.parse(text(value)).toByteArray().copyInto(bytes, field.at)
        } else {
            val number = number(value).toLong()
            for (index in 0 until field.size) bytes[field.at + index] = (number shr (BITS_PER_BYTE * index)).toByte()
        }
    }
    return bytes
}
