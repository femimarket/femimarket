package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_DATE_OF_BIRTH = 8
private const val OFF_REASON = 12

private const val LEN_REASON = 32

const val USER_UPDATE_DATE_OF_BIRTH_STRIDE = 48

@JvmInline
value class UserUpdateDateOfBirthRef(val bytes: ByteArray) {

    companion object {
        operator fun invoke(): UserUpdateDateOfBirthRef = UserUpdateDateOfBirthRef(ByteArray(USER_UPDATE_DATE_OF_BIRTH_STRIDE))
    }

    val id: ULong get() = bytes.readLongLe(OFF_ID).toULong()

    val dateOfBirth: Int get() = bytes.readIntLe(OFF_DATE_OF_BIRTH)

    val reason: String get() = bytes.text(OFF_REASON, LEN_REASON)

    fun populate(id: ULong, dateOfBirth: Int, reason: String) {
        bytes.writeLongLe(OFF_ID, id.toLong())
        bytes.writeIntLe(OFF_DATE_OF_BIRTH, dateOfBirth)
        bytes.writeText(OFF_REASON, LEN_REASON, reason)
    }
}
