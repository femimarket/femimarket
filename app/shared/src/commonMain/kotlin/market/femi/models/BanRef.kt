package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_STAFF1_ID = 8
private const val OFF_STAFF2_ID = 16
private const val OFF_REASON = 24
private const val OFF_CREATED_BY = 56
private const val OFF_UPDATED_BY = 64
private const val OFF_CREATED_AT = 72
private const val OFF_UPDATED_AT = 80

private const val LEN_REASON = 32

const val BAN_RECORD_STRIDE = 88

@JvmInline
value class BanRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / BAN_RECORD_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * BAN_RECORD_STRIDE
    }

    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()

    fun staff1Id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_STAFF1_ID).toULong()

    fun staff2Id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_STAFF2_ID).toULong()

    fun reason(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_REASON, LEN_REASON)

    fun createdBy(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_CREATED_BY).toULong()

    fun updatedBy(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_UPDATED_BY).toULong()

    fun createdAt(index: Int = 0, baseOffset: Int = 0): Long = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_CREATED_AT)

    fun updatedAt(index: Int = 0, baseOffset: Int = 0): Long = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_UPDATED_AT)

    fun write(
        index: Int = 0,
        baseOffset: Int = 0,
        id: ULong = id(index, baseOffset),
        staff1Id: ULong = staff1Id(index, baseOffset),
        staff2Id: ULong = staff2Id(index, baseOffset),
        reason: String = reason(index, baseOffset),
        createdBy: ULong = createdBy(index, baseOffset),
        updatedBy: ULong = updatedBy(index, baseOffset),
        createdAt: Long = createdAt(index, baseOffset),
        updatedAt: Long = updatedAt(index, baseOffset),
    ) {
        val offset = offsetOf(index, baseOffset)
        bytes.writeLongLe(offset + OFF_ID, id.toLong())
        bytes.writeLongLe(offset + OFF_STAFF1_ID, staff1Id.toLong())
        bytes.writeLongLe(offset + OFF_STAFF2_ID, staff2Id.toLong())
        bytes.writeText(offset + OFF_REASON, LEN_REASON, reason)
        bytes.writeLongLe(offset + OFF_CREATED_BY, createdBy.toLong())
        bytes.writeLongLe(offset + OFF_UPDATED_BY, updatedBy.toLong())
        bytes.writeLongLe(offset + OFF_CREATED_AT, createdAt)
        bytes.writeLongLe(offset + OFF_UPDATED_AT, updatedAt)
    }
}
