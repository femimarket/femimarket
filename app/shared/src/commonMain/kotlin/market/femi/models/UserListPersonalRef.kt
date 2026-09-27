package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_KIND = 8
private const val OFF_HEADER_PAD = 10
private const val OFF_USER_ID = 16
private const val OFF_DATE_OF_BIRTH = 24
private const val OFF_GENDER = 26
private const val OFF_FIRST_NAME = 27
private const val OFF_LAST_NAME = 39
private const val OFF_PAD = 51

private const val LEN_FIRST_NAME = 12
private const val LEN_LAST_NAME = 12

const val USER_LIST_PERSONAL_STRIDE = 64

const val USER_LIST_PERSONAL_GENDER_FEMALE: UByte = 0u
const val USER_LIST_PERSONAL_GENDER_MALE: UByte = 1u

const val USER_LIST_PERSONAL_DATE_OF_BIRTH_YEAR_FROM: Int = 1900
const val USER_LIST_PERSONAL_SHIFT_DATE_OF_BIRTH_MONTH: Int = 5
const val USER_LIST_PERSONAL_SHIFT_DATE_OF_BIRTH_YEAR: Int = 9
const val USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_DAY: UShort = 0x1Fu
const val USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_MONTH: UShort = 0x1E0u
const val USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_YEAR: UShort = 0xFE00u

@JvmInline
value class UserListPersonalRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / USER_LIST_PERSONAL_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * USER_LIST_PERSONAL_STRIDE
    }

    fun id(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_ID)).toULong()

    fun kind(index: Int = 0): UShort = bytes.readShortLe(offsetOf(index, OFF_KIND)).toUShort()

    fun headerPad(index: Int = 0): Int = offsetOf(index, OFF_HEADER_PAD)

    fun userId(index: Int = 0): ULong = bytes.readLongLe(offsetOf(index, OFF_USER_ID)).toULong()

    fun dateOfBirth(index: Int = 0): UShort = bytes.readShortLe(offsetOf(index, OFF_DATE_OF_BIRTH)).toUShort()

    fun gender(index: Int = 0): UByte = bytes[offsetOf(index, OFF_GENDER)].toUByte()

    fun firstName(index: Int = 0): String = bytes.text(offsetOf(index, OFF_FIRST_NAME), LEN_FIRST_NAME)

    fun lastName(index: Int = 0): String = bytes.text(offsetOf(index, OFF_LAST_NAME), LEN_LAST_NAME)

    fun pad(index: Int = 0): Int = offsetOf(index, OFF_PAD)

    fun write(
        index: Int = 0,
        id: ULong = id(index),
        kind: UShort = kind(index),
        userId: ULong = userId(index),
        dateOfBirth: UShort = dateOfBirth(index),
        gender: UByte = gender(index),
        firstName: String = firstName(index),
        lastName: String = lastName(index),
    ) {
        bytes.writeLongLe(offsetOf(index, OFF_ID), id.toLong())
        bytes.writeShortLe(offsetOf(index, OFF_KIND), kind.toShort())
        bytes.writeLongLe(offsetOf(index, OFF_USER_ID), userId.toLong())
        bytes.writeShortLe(offsetOf(index, OFF_DATE_OF_BIRTH), dateOfBirth.toShort())
        bytes[offsetOf(index, OFF_GENDER)] = gender.toByte()
        bytes.writeText(offsetOf(index, OFF_FIRST_NAME), LEN_FIRST_NAME, firstName)
        bytes.writeText(offsetOf(index, OFF_LAST_NAME), LEN_LAST_NAME, lastName)
    }
}
