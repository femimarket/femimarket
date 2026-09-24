package market.femi.models

private const val OFF_ID = 0
private const val OFF_KIND = 8
private const val OFF_POST_ID = 16
private const val OFF_USER_ID = 24
private const val OFF_BODY = 32
private const val OFF_CREATED_AT = 1152
private const val OFF_UPDATED_AT = 1160

private const val LEN_BODY = 1120

const val CHAT_LIST_REPLY_RECORD_STRIDE = 1168

@JvmInline
value class ChatListReplyRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / CHAT_LIST_REPLY_RECORD_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * CHAT_LIST_REPLY_RECORD_STRIDE
    }

    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()

    fun kind(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_KIND].toUByte()

    fun postId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_POST_ID).toULong()

    fun userId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_USER_ID).toULong()

    fun body(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_BODY, LEN_BODY)

    fun createdAt(index: Int = 0, baseOffset: Int = 0): Long = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_CREATED_AT)

    fun updatedAt(index: Int = 0, baseOffset: Int = 0): Long = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_UPDATED_AT)

    fun write(
        index: Int = 0,
        baseOffset: Int = 0,
        id: ULong = id(index, baseOffset),
        postId: ULong = postId(index, baseOffset),
        userId: ULong = userId(index, baseOffset),
        body: String = body(index, baseOffset),
        createdAt: Long = createdAt(index, baseOffset),
        updatedAt: Long = updatedAt(index, baseOffset),
    ) {
        val offset = offsetOf(index, baseOffset)
        bytes.writeLongLe(offset + OFF_ID, id.toLong())
        bytes.writeLongLe(offset + OFF_POST_ID, postId.toLong())
        bytes.writeLongLe(offset + OFF_USER_ID, userId.toLong())
        bytes.writeText(offset + OFF_BODY, LEN_BODY, body)
        bytes.writeLongLe(offset + OFF_CREATED_AT, createdAt)
        bytes.writeLongLe(offset + OFF_UPDATED_AT, updatedAt)
    }
}
