package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_PAD = 8

const val USER_GET_USER_STRIDE = 64

@JvmInline
value class UserGetUserRef(val bytes: ByteArray) {

    companion object {
        operator fun invoke(): UserGetUserRef = UserGetUserRef(ByteArray(USER_GET_USER_STRIDE))
    }

    val id: ULong get() = bytes.readLongLe(OFF_ID).toULong()

    val pad: Int get() = OFF_PAD

    fun populate(id: ULong) {
        bytes.writeLongLe(OFF_ID, id.toLong())
    }
}
