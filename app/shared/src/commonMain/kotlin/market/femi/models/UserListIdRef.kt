//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_ID = 0
//private const val OFF_KIND = 8
//private const val OFF_HEADER_PAD = 10
//private const val OFF_USER_TYPE = 16
//private const val OFF_PASSWORD = 17
//private const val OFF_PASSWORD_PAD = 49
//private const val OFF_ASSET_ID = 56
//
//private const val LEN_PASSWORD = 32
//
//const val USER_LIST_ID_RECORD_STRIDE = 64
//
//const val USER_LIST_ID_USER_TYPE_SERVICE_USER: UByte = 0u
//const val USER_LIST_ID_USER_TYPE_STAFF: UByte = 1u
//const val USER_LIST_ID_USER_TYPE_CANDIDATE: UByte = 2u
//const val USER_LIST_ID_USER_TYPE_MANAGEMENT: UByte = 3u
//const val USER_LIST_ID_USER_TYPE_COMPANY: UByte = 4u
//const val USER_LIST_ID_USER_TYPE_BOT: UByte = 5u
//
//const val USER_LIST_ID_MASK_USER_TYPE_SERVICE_USER: UByte = 0x1u
//const val USER_LIST_ID_MASK_USER_TYPE_STAFF: UByte = 0x2u
//const val USER_LIST_ID_MASK_USER_TYPE_CANDIDATE: UByte = 0x4u
//const val USER_LIST_ID_MASK_USER_TYPE_MANAGEMENT: UByte = 0x8u
//const val USER_LIST_ID_MASK_USER_TYPE_COMPANY: UByte = 0x10u
//const val USER_LIST_ID_MASK_USER_TYPE_BOT: UByte = 0x20u
//
//const val USER_LIST_ID_OP_NONE: UByte = 0u
//const val USER_LIST_ID_OP_EQ: UByte = 1u
//const val USER_LIST_ID_OP_GT: UByte = 2u
//const val USER_LIST_ID_OP_GTE: UByte = 3u
//const val USER_LIST_ID_OP_LT: UByte = 4u
//const val USER_LIST_ID_OP_LTE: UByte = 5u
//
//const val USER_LIST_ID_FIELD_ID: UInt = 0u
//const val USER_LIST_ID_FIELD_USER_TYPE: UInt = 1u
//const val USER_LIST_ID_FIELD_PASSWORD: UInt = 2u
//const val USER_LIST_ID_FIELD_ASSET_ID: UInt = 3u
//
//@JvmInline
//value class UserListIdRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / USER_LIST_ID_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * USER_LIST_ID_RECORD_STRIDE
//    }
//
//    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()
//
//    fun kind(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_KIND).toUShort()
//
//    fun headerPad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_HEADER_PAD
//
//    fun userType(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_USER_TYPE].toUByte()
//
//    fun password(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_PASSWORD, LEN_PASSWORD)
//
//    fun passwordPad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PASSWORD_PAD
//
//    fun assetId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ASSET_ID).toULong()
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        id: ULong = id(index, baseOffset),
//        kind: UShort = kind(index, baseOffset),
//        userType: UByte = userType(index, baseOffset),
//        password: String = password(index, baseOffset),
//        assetId: ULong = assetId(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_ID, id.toLong())
//        bytes.writeShortLe(offset + OFF_KIND, kind.toShort())
//        bytes[offset + OFF_USER_TYPE] = userType.toByte()
//        bytes.writeText(offset + OFF_PASSWORD, LEN_PASSWORD, password)
//        bytes.writeLongLe(offset + OFF_ASSET_ID, assetId.toLong())
//    }
//}
//
//fun userListIdUserTypeLabel(userType: UByte): String = when (userType) {
//    USER_LIST_ID_USER_TYPE_SERVICE_USER -> "USER_LIST_ID_USER_TYPE_SERVICE_USER"
//    USER_LIST_ID_USER_TYPE_STAFF -> "USER_LIST_ID_USER_TYPE_STAFF"
//    USER_LIST_ID_USER_TYPE_CANDIDATE -> "USER_LIST_ID_USER_TYPE_CANDIDATE"
//    USER_LIST_ID_USER_TYPE_MANAGEMENT -> "USER_LIST_ID_USER_TYPE_MANAGEMENT"
//    USER_LIST_ID_USER_TYPE_COMPANY -> "USER_LIST_ID_USER_TYPE_COMPANY"
//    USER_LIST_ID_USER_TYPE_BOT -> "USER_LIST_ID_USER_TYPE_BOT"
//    else -> error("UserListId.user_type $userType")
//}
//