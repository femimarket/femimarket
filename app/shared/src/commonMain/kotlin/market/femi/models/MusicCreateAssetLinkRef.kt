package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_A_ID = 0
private const val OFF_B_ID = 8

const val MUSIC_CREATE_ASSET_LINK_STRIDE = 16

@JvmInline
value class MusicCreateAssetLinkRef(val bytes: ByteArray) {

    companion object {
        operator fun invoke(): MusicCreateAssetLinkRef = MusicCreateAssetLinkRef(ByteArray(MUSIC_CREATE_ASSET_LINK_STRIDE))
    }

    val aId: ULong get() = bytes.readLongLe(OFF_A_ID).toULong()

    val bId: ULong get() = bytes.readLongLe(OFF_B_ID).toULong()

    fun populate(aId: Long, bId: Long) {
        bytes.writeLongLe(OFF_A_ID, aId)
        bytes.writeLongLe(OFF_B_ID, bId)
    }
}
