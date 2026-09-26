package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_KIND = 8
private const val OFF_HEADER_PAD = 10
private const val OFF_TARGET_ID = 16
private const val OFF_ROOT_ID = 24
private const val OFF_CREATED_AT = 32
private const val OFF_TARGET_KIND = 36
private const val OFF_REASON = 38

private const val LEN_REASON = 26

const val HISTORY_LOG_STRIDE = 64

@JvmInline
value class HistoryLogRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / HISTORY_LOG_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * HISTORY_LOG_STRIDE
    }

    fun id(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_ID)).toULong()

    fun kind(index: Int = 0): UShort = bytes.readShortLe(offsetOf(index, OFF_KIND)).toUShort()

    fun headerPad(index: Int = 0): Int = offsetOf(index, OFF_HEADER_PAD)

    fun targetId(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_TARGET_ID)).toULong()

    fun rootId(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_ROOT_ID)).toULong()

    fun createdAt(index: Int = 0): UInt = bytes.readIntLe(offsetOf(index, OFF_CREATED_AT)).toUInt()

    fun targetKind(index: Int = 0): UShort = bytes.readShortLe(offsetOf(index, OFF_TARGET_KIND)).toUShort()

    fun reason(index: Int = 0): String = bytes.text(offsetOf(index, OFF_REASON), LEN_REASON)
}
