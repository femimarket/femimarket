package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_SERVICE_USER = 0
private const val OFF_PARENT = 320
private const val OFF_STAFFS = 640
private const val OFF_SHIFT = 1280

const val CARE_GET_MY_ROTA_STRIDE = 1456
const val CARE_GET_MY_ROTA_STAFFS = 2

@JvmInline
value class CareGetMyRotaRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / CARE_GET_MY_ROTA_STRIDE

    fun serviceUserOffset(index: Int = 0): Int = index * CARE_GET_MY_ROTA_STRIDE + OFF_SERVICE_USER

    fun parentOffset(index: Int = 0): Int = index * CARE_GET_MY_ROTA_STRIDE + OFF_PARENT

    fun staffsOffset(staff: Int, index: Int = 0): Int = index * CARE_GET_MY_ROTA_STRIDE + OFF_STAFFS + staff * USER_LIST_USER_RECORD_STRIDE

    fun shiftOffset(index: Int = 0): Int = index * CARE_GET_MY_ROTA_STRIDE + OFF_SHIFT
}
