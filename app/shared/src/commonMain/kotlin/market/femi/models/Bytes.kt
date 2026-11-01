//package market.femi.models
//
//inline fun ByteArray.readLongLe(offset: Int): Long =
//    (this[offset].toLong() and 0xFF) or
//        ((this[offset + 1].toLong() and 0xFF) shl 8) or
//        ((this[offset + 2].toLong() and 0xFF) shl 16) or
//        ((this[offset + 3].toLong() and 0xFF) shl 24) or
//        ((this[offset + 4].toLong() and 0xFF) shl 32) or
//        ((this[offset + 5].toLong() and 0xFF) shl 40) or
//        ((this[offset + 6].toLong() and 0xFF) shl 48) or
//        ((this[offset + 7].toLong() and 0xFF) shl 56)
//
//inline fun ByteArray.writeLongLe(offset: Int, value: Long) {
//    this[offset] = value.toByte()
//    this[offset + 1] = (value ushr 8).toByte()
//    this[offset + 2] = (value ushr 16).toByte()
//    this[offset + 3] = (value ushr 24).toByte()
//    this[offset + 4] = (value ushr 32).toByte()
//    this[offset + 5] = (value ushr 40).toByte()
//    this[offset + 6] = (value ushr 48).toByte()
//    this[offset + 7] = (value ushr 56).toByte()
//}
//
//inline fun ByteArray.readIntLe(offset: Int): Int =
//    (this[offset].toInt() and 0xFF) or
//        ((this[offset + 1].toInt() and 0xFF) shl 8) or
//        ((this[offset + 2].toInt() and 0xFF) shl 16) or
//        ((this[offset + 3].toInt() and 0xFF) shl 24)
//
//inline fun ByteArray.writeIntLe(offset: Int, value: Int) {
//    this[offset] = value.toByte()
//    this[offset + 1] = (value ushr 8).toByte()
//    this[offset + 2] = (value ushr 16).toByte()
//    this[offset + 3] = (value ushr 24).toByte()
//}
//
//inline fun ByteArray.readShortLe(offset: Int): Short =
//    ((this[offset].toInt() and 0xFF) or
//        ((this[offset + 1].toInt() and 0xFF) shl 8)).toShort()
//
//inline fun ByteArray.writeShortLe(offset: Int, value: Short) {
//    this[offset] = value.toByte()
//    this[offset + 1] = (value.toInt() ushr 8).toByte()
//}
//
//inline fun ByteArray.text(offset: Int, length: Int): String {
//    var end = offset
//    val max = offset + length
//    while (end < max && this[end] != 0.toByte()) {
//        end++
//    }
//    return decodeToString(offset, end)
//}
//
//inline fun ByteArray.textOrNull(offset: Int, length: Int): String? =
//    if (this[offset] == 0.toByte()) null else text(offset, length)
//
//fun utf8Length(value: String): Int {
//    var total = 0
//    var index = 0
//    while (index < value.length) {
//        val code = value[index].code
//        when {
//            code < 0x80 -> total += 1
//            code < 0x800 -> total += 2
//            code in 0xD800..0xDBFF && index + 1 < value.length && value[index + 1].code in 0xDC00..0xDFFF -> {
//                total += 4
//                index++
//            }
//            else -> total += 3
//        }
//        index++
//    }
//    return total
//}
//
//fun ByteArray.writeText(offset: Int, length: Int, value: String?) {
//    val encodedLength = if (value == null) 0 else utf8Length(value)
//    require(encodedLength <= length) { "$value is longer than $length bytes" }
//    var target = offset
//    var index = 0
//    while (value != null && index < value.length) {
//        val code = value[index].code
//        when {
//            code < 0x80 -> {
//                this[target] = code.toByte()
//                target += 1
//            }
//            code < 0x800 -> {
//                this[target] = (0xC0 or (code shr 6)).toByte()
//                this[target + 1] = (0x80 or (code and 0x3F)).toByte()
//                target += 2
//            }
//            code in 0xD800..0xDBFF && index + 1 < value.length && value[index + 1].code in 0xDC00..0xDFFF -> {
//                val point = 0x10000 + ((code - 0xD800) shl 10) + (value[index + 1].code - 0xDC00)
//                this[target] = (0xF0 or (point shr 18)).toByte()
//                this[target + 1] = (0x80 or ((point shr 12) and 0x3F)).toByte()
//                this[target + 2] = (0x80 or ((point shr 6) and 0x3F)).toByte()
//                this[target + 3] = (0x80 or (point and 0x3F)).toByte()
//                target += 4
//                index++
//            }
//            else -> {
//                this[target] = (0xE0 or (code shr 12)).toByte()
//                this[target + 1] = (0x80 or ((code shr 6) and 0x3F)).toByte()
//                this[target + 2] = (0x80 or (code and 0x3F)).toByte()
//                target += 3
//            }
//        }
//        index++
//    }
//    while (target < offset + length) {
//        this[target] = 0
//        target++
//    }
//}
//