//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_ID = 0
//private const val OFF_KIND = 8
//private const val OFF_HEADER_PAD = 10
//private const val OFF_A_ID = 16
//private const val OFF_B_ID = 24
//private const val OFF_PAD = 32
//
//const val MUSIC_LIST_ASSET_LINK_RECORD_STRIDE = 64
//
//const val MUSIC_LIST_ASSET_LINK_OP_NONE: UByte = 0u
//const val MUSIC_LIST_ASSET_LINK_OP_EQ: UByte = 1u
//const val MUSIC_LIST_ASSET_LINK_OP_GT: UByte = 2u
//const val MUSIC_LIST_ASSET_LINK_OP_GTE: UByte = 3u
//const val MUSIC_LIST_ASSET_LINK_OP_LT: UByte = 4u
//const val MUSIC_LIST_ASSET_LINK_OP_LTE: UByte = 5u
//
//const val MUSIC_LIST_ASSET_LINK_FIELD_ID: UInt = 0u
//const val MUSIC_LIST_ASSET_LINK_FIELD_A_ID: UInt = 1u
//const val MUSIC_LIST_ASSET_LINK_FIELD_B_ID: UInt = 2u
//
//@JvmInline
//value class MusicListAssetLinkRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / MUSIC_LIST_ASSET_LINK_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * MUSIC_LIST_ASSET_LINK_RECORD_STRIDE
//    }
//
//    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()
//
//    fun kind(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_KIND).toUShort()
//
//    fun headerPad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_HEADER_PAD
//
//    fun aId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_A_ID).toULong()
//
//    fun bId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_B_ID).toULong()
//
//    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        id: ULong = id(index, baseOffset),
//        kind: UShort = kind(index, baseOffset),
//        aId: ULong = aId(index, baseOffset),
//        bId: ULong = bId(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_ID, id.toLong())
//        bytes.writeShortLe(offset + OFF_KIND, kind.toShort())
//        bytes.writeLongLe(offset + OFF_A_ID, aId.toLong())
//        bytes.writeLongLe(offset + OFF_B_ID, bId.toLong())
//    }
//}
//