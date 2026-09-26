package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ASSIGNED_TO_ID = 0
private const val OFF_PAD = 8

const val CARE_GET_ROTA_SHIFT_STRIDE = 64

@JvmInline
value class CareGetRotaShiftRef(val bytes: ByteArray) {

    companion object {
        operator fun invoke(): CareGetRotaShiftRef = CareGetRotaShiftRef(ByteArray(CARE_GET_ROTA_SHIFT_STRIDE))
    }

    val assignedToId: ULong get() = bytes.readLongLe(OFF_ASSIGNED_TO_ID).toULong()

    val pad: Int get() = OFF_PAD

    fun populate(assignedToId: ULong) {
        bytes.writeLongLe(OFF_ASSIGNED_TO_ID, assignedToId.toLong())
    }
}
