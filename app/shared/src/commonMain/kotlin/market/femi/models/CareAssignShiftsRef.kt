package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_PAD = 8

const val CARE_ASSIGN_SHIFTS_STRIDE = 64

@JvmInline
value class CareAssignShiftsRef(val bytes: ByteArray) {

    companion object {
        operator fun invoke(): CareAssignShiftsRef = CareAssignShiftsRef(ByteArray(CARE_ASSIGN_SHIFTS_STRIDE))
    }

    val id: ULong get() = bytes.readLongLe(OFF_ID).toULong()

    val pad: Int get() = OFF_PAD

    fun populate(id: ULong) {
        bytes.writeLongLe(OFF_ID, id.toLong())
    }
}
