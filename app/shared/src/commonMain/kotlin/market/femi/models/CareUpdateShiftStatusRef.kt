package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_STATUS = 8
private const val OFF_REASON = 9

private const val LEN_REASON = 32

const val CARE_UPDATE_SHIFT_STATUS_STRIDE = 48

@JvmInline
value class CareUpdateShiftStatusRef(val bytes: ByteArray) {

    companion object {
        operator fun invoke(): CareUpdateShiftStatusRef = CareUpdateShiftStatusRef(ByteArray(CARE_UPDATE_SHIFT_STATUS_STRIDE))
    }

    val id: ULong get() = bytes.readLongLe(OFF_ID).toULong()

    val status: UByte get() = bytes[OFF_STATUS].toUByte()

    val reason: String get() = bytes.text(OFF_REASON, LEN_REASON)

    fun populate(id: ULong, status: UByte, reason: String) {
        bytes.writeLongLe(OFF_ID, id.toLong())
        bytes[OFF_STATUS] = status.toByte()
        bytes.writeText(OFF_REASON, LEN_REASON, reason)
    }
}
