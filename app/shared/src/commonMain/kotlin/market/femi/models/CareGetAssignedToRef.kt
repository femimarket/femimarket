package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ASSIGNED_TO_ID = 0
private const val OFF_PAD = 8

const val CARE_GET_ASSIGNED_TO_STRIDE = 64

@JvmInline
value class CareGetAssignedToRef(val bytes: ByteArray) {

    companion object {
        operator fun invoke(): CareGetAssignedToRef = CareGetAssignedToRef(ByteArray(CARE_GET_ASSIGNED_TO_STRIDE))
    }

    val assignedToId: ULong get() = bytes.readLongLe(OFF_ASSIGNED_TO_ID).toULong()

    val pad: Int get() = OFF_PAD

    fun populate(assignedToId: ULong) {
        bytes.writeLongLe(OFF_ASSIGNED_TO_ID, assignedToId.toLong())
    }
}
