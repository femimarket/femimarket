package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_USER = 0
private const val OFF_ASSIGNED_TO = 320
private const val OFF_SHIFT = 360

const val CARE_GET_ROTA_STRIDE = 536

@JvmInline
value class CareGetRotaRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / CARE_GET_ROTA_STRIDE

    fun userId(index: Int = 0): ULong = UserListUserRef(bytes).id(baseOffset = index * CARE_GET_ROTA_STRIDE + OFF_USER)

    fun userFirstName(index: Int = 0): String? = UserListUserRef(bytes).firstName(baseOffset = index * CARE_GET_ROTA_STRIDE + OFF_USER)

    fun assignedToStartTime(index: Int = 0): UInt = AssignedToRef(bytes).startTime(baseOffset = index * CARE_GET_ROTA_STRIDE + OFF_ASSIGNED_TO)

    fun assignedToEndTime(index: Int = 0): UInt = AssignedToRef(bytes).endTime(baseOffset = index * CARE_GET_ROTA_STRIDE + OFF_ASSIGNED_TO)

    fun shiftId(index: Int = 0): ULong = CareListShiftRef(bytes).id(baseOffset = index * CARE_GET_ROTA_STRIDE + OFF_SHIFT)

    fun shiftServiceUserId(index: Int = 0): ULong = CareListShiftRef(bytes).serviceUserId(baseOffset = index * CARE_GET_ROTA_STRIDE + OFF_SHIFT)

    fun shiftStaffsRequired(index: Int = 0): Int = CareListShiftRef(bytes).staffsRequired(baseOffset = index * CARE_GET_ROTA_STRIDE + OFF_SHIFT)
}
