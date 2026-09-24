package market.femi.models

private const val OFF_ID = 0
private const val OFF_KIND = 8
private const val OFF_STAFF_ID = 16
private const val OFF_B_ID = 24
private const val OFF_B_KIND = 32
private const val OFF_REASON = 33
private const val OFF_CREATED_BY = 72
private const val OFF_UPDATED_BY = 80
private const val OFF_CREATED_AT = 88
private const val OFF_UPDATED_AT = 96

private const val LEN_REASON = 32

const val CARE_LIST_WHITELIST_RECORD_STRIDE = 104

const val CARE_LIST_WHITELIST_B_KIND_SHIFT: UByte = 0u
const val CARE_LIST_WHITELIST_B_KIND_STAFF: UByte = 1u

@JvmInline
value class CareListWhitelistRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / CARE_LIST_WHITELIST_RECORD_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * CARE_LIST_WHITELIST_RECORD_STRIDE
    }

    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()

    fun kind(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_KIND].toUByte()

    fun staffId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_STAFF_ID).toULong()

    fun bId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_B_ID).toULong()

    fun bKind(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_B_KIND].toUByte()

    fun reason(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_REASON, LEN_REASON)

    fun createdBy(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_CREATED_BY).toULong()

    fun updatedBy(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_UPDATED_BY).toULong()

    fun createdAt(index: Int = 0, baseOffset: Int = 0): Long = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_CREATED_AT)

    fun updatedAt(index: Int = 0, baseOffset: Int = 0): Long = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_UPDATED_AT)

    fun write(
        index: Int = 0,
        baseOffset: Int = 0,
        id: ULong = id(index, baseOffset),
        staffId: ULong = staffId(index, baseOffset),
        bId: ULong = bId(index, baseOffset),
        bKind: UByte = bKind(index, baseOffset),
        reason: String = reason(index, baseOffset),
        createdBy: ULong = createdBy(index, baseOffset),
        updatedBy: ULong = updatedBy(index, baseOffset),
        createdAt: Long = createdAt(index, baseOffset),
        updatedAt: Long = updatedAt(index, baseOffset),
    ) {
        val offset = offsetOf(index, baseOffset)
        bytes.writeLongLe(offset + OFF_ID, id.toLong())
        bytes.writeLongLe(offset + OFF_STAFF_ID, staffId.toLong())
        bytes.writeLongLe(offset + OFF_B_ID, bId.toLong())
        bytes[offset + OFF_B_KIND] = bKind.toByte()
        bytes.writeText(offset + OFF_REASON, LEN_REASON, reason)
        bytes.writeLongLe(offset + OFF_CREATED_BY, createdBy.toLong())
        bytes.writeLongLe(offset + OFF_UPDATED_BY, updatedBy.toLong())
        bytes.writeLongLe(offset + OFF_CREATED_AT, createdAt)
        bytes.writeLongLe(offset + OFF_UPDATED_AT, updatedAt)
    }
}
