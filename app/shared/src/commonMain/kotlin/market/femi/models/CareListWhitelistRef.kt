//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_ID = 0
//private const val OFF_KIND = 8
//private const val OFF_HEADER_PAD = 10
//private const val OFF_STAFF_ID = 16
//private const val OFF_B_ID = 24
//private const val OFF_B_KIND = 32
//private const val OFF_PAD = 33
//
//const val CARE_LIST_WHITELIST_RECORD_STRIDE = 64
//
//const val CARE_LIST_WHITELIST_B_KIND_SHIFT: UByte = 0u
//const val CARE_LIST_WHITELIST_B_KIND_STAFF: UByte = 1u
//
//const val CARE_LIST_WHITELIST_OP_NONE: UByte = 0u
//const val CARE_LIST_WHITELIST_OP_EQ: UByte = 1u
//const val CARE_LIST_WHITELIST_OP_GT: UByte = 2u
//const val CARE_LIST_WHITELIST_OP_GTE: UByte = 3u
//const val CARE_LIST_WHITELIST_OP_LT: UByte = 4u
//const val CARE_LIST_WHITELIST_OP_LTE: UByte = 5u
//
//const val CARE_LIST_WHITELIST_FIELD_ID: UInt = 0u
//const val CARE_LIST_WHITELIST_FIELD_STAFF_ID: UInt = 1u
//const val CARE_LIST_WHITELIST_FIELD_B_ID: UInt = 2u
//const val CARE_LIST_WHITELIST_FIELD_B_KIND: UInt = 3u
//
//@JvmInline
//value class CareListWhitelistRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / CARE_LIST_WHITELIST_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * CARE_LIST_WHITELIST_RECORD_STRIDE
//    }
//
//    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()
//
//    fun kind(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_KIND).toUShort()
//
//    fun headerPad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_HEADER_PAD
//
//    fun staffId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_STAFF_ID).toULong()
//
//    fun bId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_B_ID).toULong()
//
//    fun bKind(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_B_KIND].toUByte()
//
//    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        id: ULong = id(index, baseOffset),
//        kind: UShort = kind(index, baseOffset),
//        staffId: ULong = staffId(index, baseOffset),
//        bId: ULong = bId(index, baseOffset),
//        bKind: UByte = bKind(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_ID, id.toLong())
//        bytes.writeShortLe(offset + OFF_KIND, kind.toShort())
//        bytes.writeLongLe(offset + OFF_STAFF_ID, staffId.toLong())
//        bytes.writeLongLe(offset + OFF_B_ID, bId.toLong())
//        bytes[offset + OFF_B_KIND] = bKind.toByte()
//    }
//}
//
//fun careListWhitelistBKindLabel(bKind: UByte): String = when (bKind) {
//    CARE_LIST_WHITELIST_B_KIND_SHIFT -> "CARE_LIST_WHITELIST_B_KIND_SHIFT"
//    CARE_LIST_WHITELIST_B_KIND_STAFF -> "CARE_LIST_WHITELIST_B_KIND_STAFF"
//    else -> error("CareListWhitelist.b_kind $bKind")
//}
//