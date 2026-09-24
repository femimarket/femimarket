package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_KIND = 8
private const val OFF_USER_ID = 16
private const val OFF_NAME = 24
private const val OFF_ASSET_TYPE = 88

private const val LEN_NAME = 64

const val MUSIC_LIST_ASSET_RECORD_STRIDE = 96

const val MUSIC_LIST_ASSET_TYPE_SONG: UByte = 0u
const val MUSIC_LIST_ASSET_TYPE_INSTRUMENTAL: UByte = 1u
const val MUSIC_LIST_ASSET_TYPE_FRONT_COVER: UByte = 2u
const val MUSIC_LIST_ASSET_TYPE_PROTAGONIST: UByte = 3u
const val MUSIC_LIST_ASSET_TYPE_SCENE: UByte = 4u
const val MUSIC_LIST_ASSET_TYPE_VIDEO: UByte = 5u

@JvmInline
value class MusicListAssetRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / MUSIC_LIST_ASSET_RECORD_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * MUSIC_LIST_ASSET_RECORD_STRIDE
    }

    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()

    fun kind(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_KIND].toUByte()

    fun userId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_USER_ID).toULong()

    fun name(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_NAME, LEN_NAME)

    fun assetType(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_ASSET_TYPE].toUByte()

    fun write(
        index: Int = 0,
        baseOffset: Int = 0,
        id: ULong = id(index, baseOffset),
        userId: ULong = userId(index, baseOffset),
        name: String = name(index, baseOffset),
        assetType: UByte = assetType(index, baseOffset),
    ) {
        val offset = offsetOf(index, baseOffset)
        bytes.writeLongLe(offset + OFF_ID, id.toLong())
        bytes.writeLongLe(offset + OFF_USER_ID, userId.toLong())
        bytes.writeText(offset + OFF_NAME, LEN_NAME, name)
        bytes[offset + OFF_ASSET_TYPE] = assetType.toByte()
    }
}
