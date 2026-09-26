package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_PAD = 8

const val CARE_GET_SHIFT_STRIDE = 64

@JvmInline
value class CareGetShiftRef(val bytes: ByteArray) {

    companion object {
        operator fun invoke(): CareGetShiftRef = CareGetShiftRef(ByteArray(CARE_GET_SHIFT_STRIDE))
    }

    val id: ULong get() = bytes.readLongLe(OFF_ID).toULong()

    val pad: Int get() = OFF_PAD

    fun populate(id: ULong) {
        bytes.writeLongLe(OFF_ID, id.toLong())
    }
}
