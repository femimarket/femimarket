package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_KIND = 8
private const val OFF_HEADER_PAD = 10
private const val OFF_USER_ID = 16
private const val OFF_ADDRESS1 = 24
private const val OFF_ADDRESS2 = 36
private const val OFF_TOWN = 46
private const val OFF_POSTCODE = 54
private const val OFF_COUNTRY = 62

private const val LEN_ADDRESS1 = 12
private const val LEN_ADDRESS2 = 10
private const val LEN_TOWN = 8
private const val LEN_POSTCODE = 8
private const val LEN_COUNTRY = 2

const val USER_LIST_ADDRESS_STRIDE = 64

@JvmInline
value class UserListAddressRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / USER_LIST_ADDRESS_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * USER_LIST_ADDRESS_STRIDE
    }

    fun id(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_ID)).toULong()

    fun kind(index: Int = 0): UShort = bytes.readShortLe(offsetOf(index, OFF_KIND)).toUShort()

    fun headerPad(index: Int = 0): Int = offsetOf(index, OFF_HEADER_PAD)

    fun userId(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_USER_ID)).toULong()

    fun address1(index: Int = 0): String = bytes.text(offsetOf(index, OFF_ADDRESS1), LEN_ADDRESS1)

    fun address2(index: Int = 0): String = bytes.text(offsetOf(index, OFF_ADDRESS2), LEN_ADDRESS2)

    fun town(index: Int = 0): String = bytes.text(offsetOf(index, OFF_TOWN), LEN_TOWN)

    fun postcode(index: Int = 0): String = bytes.text(offsetOf(index, OFF_POSTCODE), LEN_POSTCODE)

    fun country(index: Int = 0): String = bytes.text(offsetOf(index, OFF_COUNTRY), LEN_COUNTRY)

    fun write(
        index: Int = 0,
        id: ULong = id(index),
        kind: UShort = kind(index),
        userId: ULong = userId(index),
        address1: String = address1(index),
        address2: String = address2(index),
        town: String = town(index),
        postcode: String = postcode(index),
        country: String = country(index),
    ) {
        bytes.writeLongLe(offsetOf(index, OFF_ID), id.toLong())
        bytes.writeShortLe(offsetOf(index, OFF_KIND), kind.toShort())
        bytes.writeLongLe(offsetOf(index, OFF_USER_ID), userId.toLong())
        bytes.writeText(offsetOf(index, OFF_ADDRESS1), LEN_ADDRESS1, address1)
        bytes.writeText(offsetOf(index, OFF_ADDRESS2), LEN_ADDRESS2, address2)
        bytes.writeText(offsetOf(index, OFF_TOWN), LEN_TOWN, town)
        bytes.writeText(offsetOf(index, OFF_POSTCODE), LEN_POSTCODE, postcode)
        bytes.writeText(offsetOf(index, OFF_COUNTRY), LEN_COUNTRY, country)
    }
}
