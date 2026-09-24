package market.femi.models

private const val OFF_ID = 0
private const val OFF_KIND = 8
private const val OFF_A_ID = 16
private const val OFF_B_ID = 24

const val MUSIC_LIST_ASSET_LINK_RECORD_STRIDE = 32

@JvmInline
value class MusicListAssetLinkRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / MUSIC_LIST_ASSET_LINK_RECORD_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * MUSIC_LIST_ASSET_LINK_RECORD_STRIDE
    }

    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()

    fun kind(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_KIND].toUByte()

    fun aId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_A_ID).toULong()

    fun bId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_B_ID).toULong()

    fun write(
        index: Int = 0,
        baseOffset: Int = 0,
        id: ULong = id(index, baseOffset),
        aId: ULong = aId(index, baseOffset),
        bId: ULong = bId(index, baseOffset),
    ) {
        val offset = offsetOf(index, baseOffset)
        bytes.writeLongLe(offset + OFF_ID, id.toLong())
        bytes.writeLongLe(offset + OFF_A_ID, aId.toLong())
        bytes.writeLongLe(offset + OFF_B_ID, bId.toLong())
    }
}
