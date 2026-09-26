package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_SERVICE_USER_ID = 0
private const val OFF_PAD = 8

const val CARE_GET_SERVICE_USER_SHIFTS_QUERY_STRIDE = 64

@JvmInline
value class CareGetServiceUserShiftsQueryRef(val bytes: ByteArray) {

    companion object {
        operator fun invoke(): CareGetServiceUserShiftsQueryRef = CareGetServiceUserShiftsQueryRef(ByteArray(CARE_GET_SERVICE_USER_SHIFTS_QUERY_STRIDE))
    }

    val serviceUserId: ULong get() = bytes.readLongLe(OFF_SERVICE_USER_ID).toULong()

    val pad: Int get() = OFF_PAD

    fun populate(serviceUserId: ULong) {
        bytes.writeLongLe(OFF_SERVICE_USER_ID, serviceUserId.toLong())
    }
}
