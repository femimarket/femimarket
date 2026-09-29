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

const val USER_LIST_ADDRESS_RECORD_STRIDE = 64

const val USER_LIST_ADDRESS_OP_NONE: UByte = 0u
const val USER_LIST_ADDRESS_OP_EQ: UByte = 1u
const val USER_LIST_ADDRESS_OP_GT: UByte = 2u
const val USER_LIST_ADDRESS_OP_GTE: UByte = 3u
const val USER_LIST_ADDRESS_OP_LT: UByte = 4u
const val USER_LIST_ADDRESS_OP_LTE: UByte = 5u
const val USER_LIST_ADDRESS_OP_STARTS_WITH: UByte = 6u
const val USER_LIST_ADDRESS_OP_CONTAINS: UByte = 7u

const val USER_LIST_ADDRESS_FIELD_ID: UInt = 0u
const val USER_LIST_ADDRESS_FIELD_USER_ID: UInt = 1u
const val USER_LIST_ADDRESS_FIELD_ADDRESS1: UInt = 2u
const val USER_LIST_ADDRESS_FIELD_ADDRESS2: UInt = 3u
const val USER_LIST_ADDRESS_FIELD_TOWN: UInt = 4u
const val USER_LIST_ADDRESS_FIELD_POSTCODE: UInt = 5u
const val USER_LIST_ADDRESS_FIELD_COUNTRY: UInt = 6u

@JvmInline
value class UserListAddressRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / USER_LIST_ADDRESS_RECORD_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * USER_LIST_ADDRESS_RECORD_STRIDE
    }

    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()

    fun kind(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_KIND).toUShort()

    fun headerPad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_HEADER_PAD

    fun userId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_USER_ID).toULong()

    fun address1(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_ADDRESS1, LEN_ADDRESS1)

    fun address2(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_ADDRESS2, LEN_ADDRESS2)

    fun town(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_TOWN, LEN_TOWN)

    fun postcode(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_POSTCODE, LEN_POSTCODE)

    fun country(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_COUNTRY, LEN_COUNTRY)

    fun write(
        index: Int = 0,
        baseOffset: Int = 0,
        id: ULong = id(index, baseOffset),
        kind: UShort = kind(index, baseOffset),
        userId: ULong = userId(index, baseOffset),
        address1: String = address1(index, baseOffset),
        address2: String = address2(index, baseOffset),
        town: String = town(index, baseOffset),
        postcode: String = postcode(index, baseOffset),
        country: String = country(index, baseOffset),
    ) {
        val offset = offsetOf(index, baseOffset)
        bytes.writeLongLe(offset + OFF_ID, id.toLong())
        bytes.writeShortLe(offset + OFF_KIND, kind.toShort())
        bytes.writeLongLe(offset + OFF_USER_ID, userId.toLong())
        bytes.writeText(offset + OFF_ADDRESS1, LEN_ADDRESS1, address1)
        bytes.writeText(offset + OFF_ADDRESS2, LEN_ADDRESS2, address2)
        bytes.writeText(offset + OFF_TOWN, LEN_TOWN, town)
        bytes.writeText(offset + OFF_POSTCODE, LEN_POSTCODE, postcode)
        bytes.writeText(offset + OFF_COUNTRY, LEN_COUNTRY, country)
    }
}
