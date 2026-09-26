package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ORG_ID = 0
private const val OFF_PAD = 8

const val CARE_LIST_ORG_ROTA_SHIFT_RECORD_STRIDE = 64

@JvmInline
value class CareListOrgRotaShiftRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / CARE_LIST_ORG_ROTA_SHIFT_RECORD_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * CARE_LIST_ORG_ROTA_SHIFT_RECORD_STRIDE
    }

    fun orgId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ORG_ID).toULong()

    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD

    fun write(
        index: Int = 0,
        baseOffset: Int = 0,
        orgId: ULong = orgId(index, baseOffset),
    ) {
        val offset = offsetOf(index, baseOffset)
        bytes.writeLongLe(offset + OFF_ORG_ID, orgId.toLong())
    }
}
