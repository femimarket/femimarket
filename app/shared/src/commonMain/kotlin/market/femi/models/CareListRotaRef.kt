package market.femi.models

private const val OFF_ID = 0
private const val OFF_KIND = 8
private const val OFF_PRESENCE_MASK = 16
private const val OFF_WALL_SECONDS = 24
private const val OFF_NOTE = 32
private const val OFF_USER_ID = 64
private const val OFF_CREATED_AT = 72

private const val LEN_NOTE = 32

private const val MASK_WALL_SECONDS: ULong = 0x1u

const val CARE_LIST_ROTA_RECORD_STRIDE = 80

@JvmInline
value class CareListRotaRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / CARE_LIST_ROTA_RECORD_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * CARE_LIST_ROTA_RECORD_STRIDE
    }

    private fun presenceMask(index: Int, baseOffset: Int): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_PRESENCE_MASK).toULong()

    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()

    fun kind(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_KIND].toUByte()

    fun wallSeconds(index: Int = 0, baseOffset: Int = 0): Double? =
        if ((presenceMask(index, baseOffset) and MASK_WALL_SECONDS) != 0UL) Double.fromBits(bytes.readLongLe(offsetOf(index, baseOffset) + OFF_WALL_SECONDS)) else null

    fun note(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_NOTE, LEN_NOTE)

    fun userId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_USER_ID).toULong()

    fun createdAt(index: Int = 0, baseOffset: Int = 0): Long = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_CREATED_AT)

    fun write(
        index: Int = 0,
        baseOffset: Int = 0,
        id: ULong = id(index, baseOffset),
        wallSeconds: Double? = wallSeconds(index, baseOffset),
        note: String = note(index, baseOffset),
        userId: ULong = userId(index, baseOffset),
        createdAt: Long = createdAt(index, baseOffset),
    ) {
        val offset = offsetOf(index, baseOffset)
        var newMask = 0UL
        if (wallSeconds != null) newMask = newMask or MASK_WALL_SECONDS
        bytes.writeLongLe(offset + OFF_ID, id.toLong())
        bytes.writeLongLe(offset + OFF_PRESENCE_MASK, newMask.toLong())
        bytes.writeLongLe(offset + OFF_WALL_SECONDS, (wallSeconds ?: 0.0).toRawBits())
        bytes.writeText(offset + OFF_NOTE, LEN_NOTE, note)
        bytes.writeLongLe(offset + OFF_USER_ID, userId.toLong())
        bytes.writeLongLe(offset + OFF_CREATED_AT, createdAt)
    }
}
