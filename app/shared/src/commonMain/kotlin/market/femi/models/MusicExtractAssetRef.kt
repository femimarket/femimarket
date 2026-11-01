//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_ASSET_ID = 0
//private const val OFF_EXTRACT_TYPE = 8
//private const val OFF_PAD = 9
//
//const val MUSIC_EXTRACT_ASSET_RECORD_STRIDE = 64
//
//const val MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_IMAGE: UByte = 0u
//const val MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_GENRE: UByte = 1u
//const val MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_LYRICS: UByte = 2u
//
//const val MUSIC_EXTRACT_ASSET_HEADER_SYLT: UByte = 0x1u
//const val MUSIC_EXTRACT_ASSET_HEADER_USLT: UByte = 0x2u
//
//const val MUSIC_EXTRACT_ASSET_SEPARATOR_LINE: UByte = 0x1Du
//const val MUSIC_EXTRACT_ASSET_SEPARATOR_WORD: UByte = 0x1Eu
//const val MUSIC_EXTRACT_ASSET_SEPARATOR_PART: UByte = 0x1Fu
//
//const val MUSIC_EXTRACT_ASSET_LAST_END_MS: UInt = 5000u
//
//@JvmInline
//value class MusicExtractAssetRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / MUSIC_EXTRACT_ASSET_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * MUSIC_EXTRACT_ASSET_RECORD_STRIDE
//    }
//
//    fun assetId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ASSET_ID).toULong()
//
//    fun extractType(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_EXTRACT_TYPE].toUByte()
//
//    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        assetId: ULong = assetId(index, baseOffset),
//        extractType: UByte = extractType(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_ASSET_ID, assetId.toLong())
//        bytes[offset + OFF_EXTRACT_TYPE] = extractType.toByte()
//    }
//}
//
//fun musicExtractAssetExtractTypeLabel(extractType: UByte): String = when (extractType) {
//    MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_IMAGE -> "MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_IMAGE"
//    MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_GENRE -> "MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_GENRE"
//    MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_LYRICS -> "MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_LYRICS"
//    else -> error("MusicExtractAssetDto.extract_type $extractType")
//}
//