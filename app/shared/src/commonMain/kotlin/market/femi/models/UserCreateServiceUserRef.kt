package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_FIRST_NAME = 0
private const val OFF_LAST_NAME = 16

private const val LEN_FIRST_NAME = 16
private const val LEN_LAST_NAME = 16

const val USER_CREATE_SERVICE_USER_STRIDE = 32

@JvmInline
value class UserCreateServiceUserRef(val bytes: ByteArray) {

    companion object {
        operator fun invoke(): UserCreateServiceUserRef = UserCreateServiceUserRef(ByteArray(USER_CREATE_SERVICE_USER_STRIDE))
    }

    val firstName: String get() = bytes.text(OFF_FIRST_NAME, LEN_FIRST_NAME)

    val lastName: String get() = bytes.text(OFF_LAST_NAME, LEN_LAST_NAME)

    fun populate(firstName: String, lastName: String) {
        bytes.writeText(OFF_FIRST_NAME, LEN_FIRST_NAME, firstName)
        bytes.writeText(OFF_LAST_NAME, LEN_LAST_NAME, lastName)
    }
}
