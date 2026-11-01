//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_ID = 0
//private const val OFF_KIND = 8
//private const val OFF_HEADER_PAD = 10
//private const val OFF_USER_ID = 16
//private const val OFF_SCREEN_ID = 24
//private const val OFF_ARG_A = 32
//private const val OFF_ASSET_ID = 40
//private const val OFF_PAD = 48
//
//const val UI_LIST_INSTANCE_RECORD_STRIDE = 64
//
//const val UI_LIST_INSTANCE_OP_NONE: UByte = 0u
//const val UI_LIST_INSTANCE_OP_EQ: UByte = 1u
//const val UI_LIST_INSTANCE_OP_GT: UByte = 2u
//const val UI_LIST_INSTANCE_OP_GTE: UByte = 3u
//const val UI_LIST_INSTANCE_OP_LT: UByte = 4u
//const val UI_LIST_INSTANCE_OP_LTE: UByte = 5u
//
//const val UI_LIST_INSTANCE_FIELD_ID: UInt = 0u
//const val UI_LIST_INSTANCE_FIELD_USER_ID: UInt = 1u
//const val UI_LIST_INSTANCE_FIELD_SCREEN_ID: UInt = 2u
//const val UI_LIST_INSTANCE_FIELD_ARG_A: UInt = 3u
//const val UI_LIST_INSTANCE_FIELD_ASSET_ID: UInt = 4u
//
//@JvmInline
//value class UiListInstanceRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / UI_LIST_INSTANCE_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * UI_LIST_INSTANCE_RECORD_STRIDE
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
//    fun screenId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_SCREEN_ID).toULong()
//
//    fun argA(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ARG_A).toULong()
//
//    fun assetId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ASSET_ID).toULong()
//
//    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        id: ULong = id(index, baseOffset),
//        kind: UShort = kind(index, baseOffset),
//        userId: ULong = userId(index, baseOffset),
//        screenId: ULong = screenId(index, baseOffset),
//        argA: ULong = argA(index, baseOffset),
//        assetId: ULong = assetId(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_ID, id.toLong())
//        bytes.writeShortLe(offset + OFF_KIND, kind.toShort())
//        bytes.writeLongLe(offset + OFF_USER_ID, userId.toLong())
//        bytes.writeLongLe(offset + OFF_SCREEN_ID, screenId.toLong())
//        bytes.writeLongLe(offset + OFF_ARG_A, argA.toLong())
//        bytes.writeLongLe(offset + OFF_ASSET_ID, assetId.toLong())
//    }
//}
//