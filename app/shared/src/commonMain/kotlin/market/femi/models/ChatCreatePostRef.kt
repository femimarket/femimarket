package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_BODY_ID = 8
private const val OFF_PAD = 16

const val CHAT_CREATE_POST_STRIDE = 64

@JvmInline
value class ChatCreatePostRef(val bytes: ByteArray) {

    companion object {
        operator fun invoke(): ChatCreatePostRef = ChatCreatePostRef(ByteArray(CHAT_CREATE_POST_STRIDE))
    }

    val id: ULong get() = bytes.readLongLe(OFF_ID).toULong()

    val bodyId: ULong get() = bytes.readLongLe(OFF_BODY_ID).toULong()

    val pad: Int get() = OFF_PAD

    fun populate(bodyId: ULong) {
        bytes.writeLongLe(OFF_BODY_ID, bodyId.toLong())
    }
}
