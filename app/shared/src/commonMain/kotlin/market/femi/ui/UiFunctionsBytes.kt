package market.femi.ui

import io.ktor.client.request.get
import kotlinx.datetime.number
import kotlinx.datetime.plus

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
