//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_ID = 0
//private const val OFF_KIND = 8
//private const val OFF_HEADER_PAD = 10
//private const val OFF_A_ID = 16
//private const val OFF_B_ID = 24
//private const val OFF_LINK_TYPE = 32
//private const val OFF_PAD = 33
//
//const val GRAPH_LIST_LINK_RECORD_STRIDE = 64
//
//const val GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ANNOTATION_MEANING: UByte = 0u
//const val GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ANNOTATION_GOAL: UByte = 1u
//const val GRAPH_LIST_LINK_LINK_TYPE_MUSIC_LIST_LYRICS: UByte = 2u
//const val GRAPH_LIST_LINK_LINK_TYPE_MUSIC_LIST_LINE: UByte = 3u
//const val GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_LYRICS: UByte = 4u
//const val GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_GENRE: UByte = 5u
//const val GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_SONG_COVER: UByte = 6u
//const val GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CLOCK_IN: UByte = 7u
//const val GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CLOCK_OUT: UByte = 8u
//const val GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CARE_PLAN: UByte = 9u
//const val GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CHAT_REPLY: UByte = 10u
//const val GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_CLOCK_IN: UByte = 11u
//const val GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_CLOCK_OUT: UByte = 12u
//const val GRAPH_LIST_LINK_LINK_TYPE_CHAT_LIST_POST_RECIPIENT: UByte = 13u
//const val GRAPH_LIST_LINK_LINK_TYPE_ASSET_CAN_READ: UByte = 14u
//const val GRAPH_LIST_LINK_LINK_TYPE_CHAT_POST_SHIFT: UByte = 15u
//const val GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ROTA_RULES: UByte = 16u
//const val GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ROTA_CARE_WORKER: UByte = 17u
//const val GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ROTA_SERVICE_USER: UByte = 18u
//const val GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_ROTA: UByte = 19u
//const val GRAPH_LIST_LINK_LINK_TYPE_GATEKEEP_ASSET_PUBLIC: UByte = 21u
//const val GRAPH_LIST_LINK_LINK_TYPE_GATEKEEP_ASSET_LOGGED_IN: UByte = 22u
//const val GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ROTA_TRAVEL: UByte = 23u
//
//const val GRAPH_LIST_LINK_OP_NONE: UByte = 0u
//const val GRAPH_LIST_LINK_OP_EQ: UByte = 1u
//const val GRAPH_LIST_LINK_OP_GT: UByte = 2u
//const val GRAPH_LIST_LINK_OP_GTE: UByte = 3u
//const val GRAPH_LIST_LINK_OP_LT: UByte = 4u
//const val GRAPH_LIST_LINK_OP_LTE: UByte = 5u
//
//const val GRAPH_LIST_LINK_FIELD_ID: UInt = 0u
//const val GRAPH_LIST_LINK_FIELD_A_ID: UInt = 1u
//const val GRAPH_LIST_LINK_FIELD_B_ID: UInt = 2u
//const val GRAPH_LIST_LINK_FIELD_LINK_TYPE: UInt = 3u
//
//@JvmInline
//value class GraphListLinkRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / GRAPH_LIST_LINK_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * GRAPH_LIST_LINK_RECORD_STRIDE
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
//    fun linkType(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_LINK_TYPE].toUByte()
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
//        linkType: UByte = linkType(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_ID, id.toLong())
//        bytes.writeShortLe(offset + OFF_KIND, kind.toShort())
//        bytes.writeLongLe(offset + OFF_A_ID, aId.toLong())
//        bytes.writeLongLe(offset + OFF_B_ID, bId.toLong())
//        bytes[offset + OFF_LINK_TYPE] = linkType.toByte()
//    }
//}
//
//fun graphListLinkLinkTypeLabel(linkType: UByte): String = when (linkType) {
//    GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ANNOTATION_MEANING -> "GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ANNOTATION_MEANING"
//    GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ANNOTATION_GOAL -> "GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ANNOTATION_GOAL"
//    GRAPH_LIST_LINK_LINK_TYPE_MUSIC_LIST_LYRICS -> "GRAPH_LIST_LINK_LINK_TYPE_MUSIC_LIST_LYRICS"
//    GRAPH_LIST_LINK_LINK_TYPE_MUSIC_LIST_LINE -> "GRAPH_LIST_LINK_LINK_TYPE_MUSIC_LIST_LINE"
//    GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_LYRICS -> "GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_LYRICS"
//    GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_GENRE -> "GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_GENRE"
//    GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_SONG_COVER -> "GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_SONG_COVER"
//    GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CLOCK_IN -> "GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CLOCK_IN"
//    GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CLOCK_OUT -> "GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CLOCK_OUT"
//    GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CARE_PLAN -> "GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CARE_PLAN"
//    GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CHAT_REPLY -> "GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CHAT_REPLY"
//    GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_CLOCK_IN -> "GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_CLOCK_IN"
//    GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_CLOCK_OUT -> "GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_CLOCK_OUT"
//    GRAPH_LIST_LINK_LINK_TYPE_CHAT_LIST_POST_RECIPIENT -> "GRAPH_LIST_LINK_LINK_TYPE_CHAT_LIST_POST_RECIPIENT"
//    GRAPH_LIST_LINK_LINK_TYPE_ASSET_CAN_READ -> "GRAPH_LIST_LINK_LINK_TYPE_ASSET_CAN_READ"
//    GRAPH_LIST_LINK_LINK_TYPE_CHAT_POST_SHIFT -> "GRAPH_LIST_LINK_LINK_TYPE_CHAT_POST_SHIFT"
//    GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ROTA_RULES -> "GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ROTA_RULES"
//    GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ROTA_CARE_WORKER -> "GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ROTA_CARE_WORKER"
//    GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ROTA_SERVICE_USER -> "GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ROTA_SERVICE_USER"
//    GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_ROTA -> "GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_ROTA"
//    GRAPH_LIST_LINK_LINK_TYPE_GATEKEEP_ASSET_PUBLIC -> "GRAPH_LIST_LINK_LINK_TYPE_GATEKEEP_ASSET_PUBLIC"
//    GRAPH_LIST_LINK_LINK_TYPE_GATEKEEP_ASSET_LOGGED_IN -> "GRAPH_LIST_LINK_LINK_TYPE_GATEKEEP_ASSET_LOGGED_IN"
//    GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ROTA_TRAVEL -> "GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ROTA_TRAVEL"
//    else -> error("GraphListLink.link_type $linkType")
//}
//