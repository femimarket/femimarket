package market.femi.ui

/** A record a page declares: its size in bytes and each field's place, so an answer is read where it sits. */
class UiRecord(val name: String, val size: Int, val fields: Map<String, UiField>)

/** One field of a record: `at` bytes from the row's start, `size` bytes long, text or a little-endian number. */
class UiField(val at: Int, val size: Int, val text: Boolean, val slot: Int)

/** An answer read as rows of a record: its bytes as they came. */
class UiRows(val bytes: ByteArray, val record: UiRecord) {
    val count: Int
        get() = bytes.size / record.size

    // Each field's value once a row has read it, so a redraw shows it again without decoding the bytes again.
    val values = arrayOfNulls<Any?>(count * record.fields.size)
}

/** One row of an answer: the answer and the row's place in it. */
class UiRecordRow(val rows: UiRows, val position: Int)

// `record "song" { size = 4416  name = text(64, 128) }`: every field a text(at, size) or number(at, size) of plain
// numbers, inside the size.
fun uiRecord(block: UiBlock): UiRecord {
    val size = block.required("size")
    if (size !is UiNum) error("record ${block.label} has a size that is not a plain number")
    val fields = HashMap<String, UiField>()
    for (node in block.body) if (node is UiAttr && node.name != "size") {
        val call = node.expr
        if (call !is UiCall || call.name !in setOf("text", "number") || call.args.size != 2)
            error("${node.name} of record ${block.label} is not text(at, size) or number(at, size)")
        val at = call.args[0]
        val length = call.args[1]
        if (at !is UiNum || length !is UiNum) error("${node.name} of record ${block.label} has a place that is not plain numbers")
        if (at.value + length.value > size.value)
            error("${node.name} of record ${block.label} ends at ${at.value + length.value}, past its size ${size.value}")
        if (call.name == "number" && length.value > 8) error("${node.name} of record ${block.label} is a number over 8 bytes")
        fields[node.name] = UiField(at.value.toInt(), length.value.toInt(), call.name == "text", fields.size)
    }
    return UiRecord(block.label, size.value.toInt(), fields)
}

fun UiRows.row(position: Int): UiRecordRow {
    if (position < 0 || position >= count) error("row $position of $count ${record.name} rows")
    return UiRecordRow(this, position)
}

// A text field ends at its first zero byte; a number is little-endian.
fun UiRecordRow.read(name: String): Any? {
    val record = rows.record
    val field = record.fields[name] ?: error("${record.name} has no field $name")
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
        } else {
            val number = number(value).toLong()
            for (index in 0 until field.size) bytes[field.at + index] = (number shr (BITS_PER_BYTE * index)).toByte()
        }
    }
    return bytes
}
