package market.femi.models

private const val OFF_ID = 0
private const val OFF_USER_ID = 8
private const val OFF_BODY = 16
private const val OFF_CREATED_AT = 1136
private const val OFF_UPDATED_AT = 1144

private const val LEN_BODY = 1120

const val CHAT_LIST_USER_POST_RECORD_STRIDE = 1152

@JvmInline
value class ChatListUserPostRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / CHAT_LIST_USER_POST_RECORD_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * CHAT_LIST_USER_POST_RECORD_STRIDE
    }

    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()

    fun userId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_USER_ID).toULong()

    fun body(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_BODY, LEN_BODY)

    fun createdAt(index: Int = 0, baseOffset: Int = 0): Long = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_CREATED_AT)

    fun updatedAt(index: Int = 0, baseOffset: Int = 0): Long = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_UPDATED_AT)

    fun write(
        index: Int = 0,
        baseOffset: Int = 0,
        id: ULong = id(index, baseOffset),
        userId: ULong = userId(index, baseOffset),
        body: String = body(index, baseOffset),
        createdAt: Long = createdAt(index, baseOffset),
        updatedAt: Long = updatedAt(index, baseOffset),
    ) {
        val offset = offsetOf(index, baseOffset)
        bytes.writeLongLe(offset + OFF_ID, id.toLong())
        bytes.writeLongLe(offset + OFF_USER_ID, userId.toLong())
        bytes.writeText(offset + OFF_BODY, LEN_BODY, body)
        bytes.writeLongLe(offset + OFF_CREATED_AT, createdAt)
        bytes.writeLongLe(offset + OFF_UPDATED_AT, updatedAt)
    }
}
