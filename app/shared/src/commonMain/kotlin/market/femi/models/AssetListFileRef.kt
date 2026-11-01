//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_ID = 0
//private const val OFF_KIND = 8
//private const val OFF_HEADER_PAD = 10
//private const val OFF_USER_ID = 16
//private const val OFF_ASSET_TYPE = 24
//private const val OFF_MIME = 25
//private const val OFF_PERMISSION = 26
//private const val OFF_PAD = 27
//
//const val ASSET_LIST_FILE_RECORD_STRIDE = 64
//
//const val ASSET_LIST_FILE_PERMISSION_OWNER: UByte = 0u
//const val ASSET_LIST_FILE_PERMISSION_STAFF: UByte = 1u
//const val ASSET_LIST_FILE_PERMISSION_PUBLIC: UByte = 2u
//const val ASSET_LIST_FILE_PERMISSION_PASSWORD: UByte = 3u
//
//const val ASSET_LIST_FILE_ASSET_TYPE_AUDIO: UByte = 0u
//const val ASSET_LIST_FILE_ASSET_TYPE_IMAGE: UByte = 1u
//const val ASSET_LIST_FILE_ASSET_TYPE_VIDEO: UByte = 2u
//const val ASSET_LIST_FILE_ASSET_TYPE_TEXT: UByte = 3u
//const val ASSET_LIST_FILE_ASSET_TYPE_APPLICATION: UByte = 4u
//
//const val ASSET_LIST_FILE_MIME_AUDIO_MP3: UByte = 0u
//const val ASSET_LIST_FILE_MIME_IMAGE_PNG: UByte = 1u
//const val ASSET_LIST_FILE_MIME_IMAGE_JPG: UByte = 2u
//const val ASSET_LIST_FILE_MIME_TEXT_PLAIN: UByte = 3u
//const val ASSET_LIST_FILE_MIME_APPLICATION_PDF: UByte = 4u
//const val ASSET_LIST_FILE_MIME_VIDEO_MP4: UByte = 5u
//const val ASSET_LIST_FILE_MIME_HCL: UByte = 6u
//const val ASSET_LIST_FILE_MIME_TEXT_HTML: UByte = 7u
//
//const val ASSET_LIST_FILE_OP_NONE: UByte = 0u
//const val ASSET_LIST_FILE_OP_EQ: UByte = 1u
//const val ASSET_LIST_FILE_OP_GT: UByte = 2u
//const val ASSET_LIST_FILE_OP_GTE: UByte = 3u
//const val ASSET_LIST_FILE_OP_LT: UByte = 4u
//const val ASSET_LIST_FILE_OP_LTE: UByte = 5u
//
//const val ASSET_LIST_FILE_FIELD_ID: UInt = 0u
//const val ASSET_LIST_FILE_FIELD_USER_ID: UInt = 1u
//const val ASSET_LIST_FILE_FIELD_ASSET_TYPE: UInt = 2u
//const val ASSET_LIST_FILE_FIELD_MIME: UInt = 3u
//const val ASSET_LIST_FILE_FIELD_PERMISSION: UInt = 4u
//
//@JvmInline
//value class AssetListFileRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / ASSET_LIST_FILE_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * ASSET_LIST_FILE_RECORD_STRIDE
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
//    fun assetType(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_ASSET_TYPE].toUByte()
//
//    fun mime(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_MIME].toUByte()
//
//    fun permission(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_PERMISSION].toUByte()
//
//    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        id: ULong = id(index, baseOffset),
//        kind: UShort = kind(index, baseOffset),
//        userId: ULong = userId(index, baseOffset),
//        assetType: UByte = assetType(index, baseOffset),
//        mime: UByte = mime(index, baseOffset),
//        permission: UByte = permission(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_ID, id.toLong())
//        bytes.writeShortLe(offset + OFF_KIND, kind.toShort())
//        bytes.writeLongLe(offset + OFF_USER_ID, userId.toLong())
//        bytes[offset + OFF_ASSET_TYPE] = assetType.toByte()
//        bytes[offset + OFF_MIME] = mime.toByte()
//        bytes[offset + OFF_PERMISSION] = permission.toByte()
//    }
//}
//
//fun assetListFileAssetTypeLabel(assetType: UByte): String = when (assetType) {
//    ASSET_LIST_FILE_ASSET_TYPE_AUDIO -> "ASSET_LIST_FILE_ASSET_TYPE_AUDIO"
//    ASSET_LIST_FILE_ASSET_TYPE_IMAGE -> "ASSET_LIST_FILE_ASSET_TYPE_IMAGE"
//    ASSET_LIST_FILE_ASSET_TYPE_VIDEO -> "ASSET_LIST_FILE_ASSET_TYPE_VIDEO"
//    ASSET_LIST_FILE_ASSET_TYPE_TEXT -> "ASSET_LIST_FILE_ASSET_TYPE_TEXT"
//    ASSET_LIST_FILE_ASSET_TYPE_APPLICATION -> "ASSET_LIST_FILE_ASSET_TYPE_APPLICATION"
//    else -> error("AssetListFile.asset_type $assetType")
//}
//
//fun assetListFileMimeLabel(mime: UByte): String = when (mime) {
//    ASSET_LIST_FILE_MIME_AUDIO_MP3 -> "ASSET_LIST_FILE_MIME_AUDIO_MP3"
//    ASSET_LIST_FILE_MIME_IMAGE_PNG -> "ASSET_LIST_FILE_MIME_IMAGE_PNG"
//    ASSET_LIST_FILE_MIME_IMAGE_JPG -> "ASSET_LIST_FILE_MIME_IMAGE_JPG"
//    ASSET_LIST_FILE_MIME_TEXT_PLAIN -> "ASSET_LIST_FILE_MIME_TEXT_PLAIN"
//    ASSET_LIST_FILE_MIME_APPLICATION_PDF -> "ASSET_LIST_FILE_MIME_APPLICATION_PDF"
//    ASSET_LIST_FILE_MIME_VIDEO_MP4 -> "ASSET_LIST_FILE_MIME_VIDEO_MP4"
//    ASSET_LIST_FILE_MIME_HCL -> "ASSET_LIST_FILE_MIME_HCL"
//    ASSET_LIST_FILE_MIME_TEXT_HTML -> "ASSET_LIST_FILE_MIME_TEXT_HTML"
//    else -> error("AssetListFile.mime $mime")
//}
//
//fun assetListFilePermissionLabel(permission: UByte): String = when (permission) {
//    ASSET_LIST_FILE_PERMISSION_OWNER -> "ASSET_LIST_FILE_PERMISSION_OWNER"
//    ASSET_LIST_FILE_PERMISSION_STAFF -> "ASSET_LIST_FILE_PERMISSION_STAFF"
//    ASSET_LIST_FILE_PERMISSION_PUBLIC -> "ASSET_LIST_FILE_PERMISSION_PUBLIC"
//    ASSET_LIST_FILE_PERMISSION_PASSWORD -> "ASSET_LIST_FILE_PERMISSION_PASSWORD"
//    else -> error("AssetListFile.permission $permission")
//}
//