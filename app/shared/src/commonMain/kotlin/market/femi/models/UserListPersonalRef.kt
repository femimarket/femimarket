//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_ID = 0
//private const val OFF_KIND = 8
//private const val OFF_HEADER_PAD = 10
//private const val OFF_USER_ID = 16
//private const val OFF_DATE_OF_BIRTH = 24
//private const val OFF_GENDER = 26
//private const val OFF_FIRST_NAME = 27
//private const val OFF_LAST_NAME = 39
//private const val OFF_PAD = 51
//
//private const val LEN_FIRST_NAME = 12
//private const val LEN_LAST_NAME = 12
//
//const val USER_LIST_PERSONAL_RECORD_STRIDE = 64
//
//const val USER_LIST_PERSONAL_GENDER_FEMALE: UByte = 0u
//const val USER_LIST_PERSONAL_GENDER_MALE: UByte = 1u
//
//const val USER_LIST_PERSONAL_DATE_OF_BIRTH_YEAR_FROM: UShort = 1900u
//
//const val USER_LIST_PERSONAL_SHIFT_DATE_OF_BIRTH_MONTH: UShort = 5u
//const val USER_LIST_PERSONAL_SHIFT_DATE_OF_BIRTH_YEAR: UShort = 9u
//
//const val USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_DAY: UShort = 0x1Fu
//const val USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_MONTH: UShort = 0x1E0u
//const val USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_YEAR: UShort = 0xFE00u
//
//const val USER_LIST_PERSONAL_OP_NONE: UByte = 0u
//const val USER_LIST_PERSONAL_OP_EQ: UByte = 1u
//const val USER_LIST_PERSONAL_OP_GT: UByte = 2u
//const val USER_LIST_PERSONAL_OP_GTE: UByte = 3u
//const val USER_LIST_PERSONAL_OP_LT: UByte = 4u
//const val USER_LIST_PERSONAL_OP_LTE: UByte = 5u
//const val USER_LIST_PERSONAL_OP_STARTS_WITH: UByte = 6u
//const val USER_LIST_PERSONAL_OP_CONTAINS: UByte = 7u
//
//const val USER_LIST_PERSONAL_FIELD_ID: UInt = 0u
//const val USER_LIST_PERSONAL_FIELD_USER_ID: UInt = 1u
//const val USER_LIST_PERSONAL_FIELD_DATE_OF_BIRTH: UInt = 2u
//const val USER_LIST_PERSONAL_FIELD_GENDER: UInt = 3u
//const val USER_LIST_PERSONAL_FIELD_FIRST_NAME: UInt = 4u
//const val USER_LIST_PERSONAL_FIELD_LAST_NAME: UInt = 5u
//
//@JvmInline
//value class UserListPersonalRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / USER_LIST_PERSONAL_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * USER_LIST_PERSONAL_RECORD_STRIDE
//    }
//
//    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()
//
//    fun kind(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_KIND).toUShort()
//
//    fun headerPad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_HEADER_PAD
//
//    fun userId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_USER_ID).toULong()
//
//    fun dateOfBirth(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_DATE_OF_BIRTH).toUShort()
//
//    fun gender(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_GENDER].toUByte()
//
//    fun firstName(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_FIRST_NAME, LEN_FIRST_NAME)
//
//    fun lastName(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_LAST_NAME, LEN_LAST_NAME)
//
//    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        id: ULong = id(index, baseOffset),
//        kind: UShort = kind(index, baseOffset),
//        userId: ULong = userId(index, baseOffset),
//        dateOfBirth: UShort = dateOfBirth(index, baseOffset),
//        gender: UByte = gender(index, baseOffset),
//        firstName: String = firstName(index, baseOffset),
//        lastName: String = lastName(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_ID, id.toLong())
//        bytes.writeShortLe(offset + OFF_KIND, kind.toShort())
//        bytes.writeLongLe(offset + OFF_USER_ID, userId.toLong())
//        bytes.writeShortLe(offset + OFF_DATE_OF_BIRTH, dateOfBirth.toShort())
//        bytes[offset + OFF_GENDER] = gender.toByte()
//        bytes.writeText(offset + OFF_FIRST_NAME, LEN_FIRST_NAME, firstName)
//        bytes.writeText(offset + OFF_LAST_NAME, LEN_LAST_NAME, lastName)
//    }
//}
//
//fun userListPersonalGenderLabel(gender: UByte): String = when (gender) {
//    USER_LIST_PERSONAL_GENDER_FEMALE -> "USER_LIST_PERSONAL_GENDER_FEMALE"
//    USER_LIST_PERSONAL_GENDER_MALE -> "USER_LIST_PERSONAL_GENDER_MALE"
//    else -> error("UserListPersonal.gender $gender")
//}
//