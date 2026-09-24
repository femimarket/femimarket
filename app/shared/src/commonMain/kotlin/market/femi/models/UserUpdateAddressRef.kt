package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_ADDRESS_LINE1 = 8
private const val OFF_ADDRESS_LINE2 = 40
private const val OFF_TOWN = 72
private const val OFF_POSTCODE = 80
private const val OFF_COUNTRY = 88
private const val OFF_REASON = 90

private const val LEN_ADDRESS_LINE1 = 32
private const val LEN_ADDRESS_LINE2 = 32
private const val LEN_TOWN = 8
private const val LEN_POSTCODE = 8
private const val LEN_COUNTRY = 2
private const val LEN_REASON = 32

const val USER_UPDATE_ADDRESS_STRIDE = 128

@JvmInline
value class UserUpdateAddressRef(val bytes: ByteArray) {

    companion object {
        operator fun invoke(): UserUpdateAddressRef = UserUpdateAddressRef(ByteArray(USER_UPDATE_ADDRESS_STRIDE))
    }

    val id: ULong get() = bytes.readLongLe(OFF_ID).toULong()

    val addressLine1: String? get() = bytes.textOrNull(OFF_ADDRESS_LINE1, LEN_ADDRESS_LINE1)

    val addressLine2: String? get() = bytes.textOrNull(OFF_ADDRESS_LINE2, LEN_ADDRESS_LINE2)

    val town: String? get() = bytes.textOrNull(OFF_TOWN, LEN_TOWN)

    val postcode: String? get() = bytes.textOrNull(OFF_POSTCODE, LEN_POSTCODE)

    val country: String? get() = bytes.textOrNull(OFF_COUNTRY, LEN_COUNTRY)

    val reason: String get() = bytes.text(OFF_REASON, LEN_REASON)

    fun populate(
        id: ULong,
        addressLine1: String?,
        addressLine2: String?,
        town: String?,
        postcode: String?,
        country: String?,
        reason: String,
    ) {
        bytes.writeLongLe(OFF_ID, id.toLong())
        bytes.writeText(OFF_ADDRESS_LINE1, LEN_ADDRESS_LINE1, addressLine1)
        bytes.writeText(OFF_ADDRESS_LINE2, LEN_ADDRESS_LINE2, addressLine2)
        bytes.writeText(OFF_TOWN, LEN_TOWN, town)
        bytes.writeText(OFF_POSTCODE, LEN_POSTCODE, postcode)
        bytes.writeText(OFF_COUNTRY, LEN_COUNTRY, country)
        bytes.writeText(OFF_REASON, LEN_REASON, reason)
    }
}
