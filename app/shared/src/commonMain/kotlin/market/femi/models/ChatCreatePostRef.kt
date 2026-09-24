package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_BODY = 0

private const val LEN_BODY = 1120

const val CHAT_CREATE_POST_STRIDE = 1120

@JvmInline
value class ChatCreatePostRef(val bytes: ByteArray) {

    companion object {
        operator fun invoke(): ChatCreatePostRef = ChatCreatePostRef(ByteArray(CHAT_CREATE_POST_STRIDE))
    }

    val body: String get() = bytes.text(OFF_BODY, LEN_BODY)

    fun populate(body: String) {
        bytes.writeText(OFF_BODY, LEN_BODY, body)
    }
}
