package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_FIRST_NAME = 0
private const val OFF_REASON = 16

private const val LEN_FIRST_NAME = 16
private const val LEN_REASON = 32

const val USER_CREATE_COMPANY_STRIDE = 48

@JvmInline
value class UserCreateCompanyRef(val bytes: ByteArray) {

    companion object {
        operator fun invoke(): UserCreateCompanyRef = UserCreateCompanyRef(ByteArray(USER_CREATE_COMPANY_STRIDE))
    }

    val firstName: String get() = bytes.text(OFF_FIRST_NAME, LEN_FIRST_NAME)

    val reason: String get() = bytes.text(OFF_REASON, LEN_REASON)

    fun populate(firstName: String, reason: String) {
        bytes.writeText(OFF_FIRST_NAME, LEN_FIRST_NAME, firstName)
        bytes.writeText(OFF_REASON, LEN_REASON, reason)
    }
}
