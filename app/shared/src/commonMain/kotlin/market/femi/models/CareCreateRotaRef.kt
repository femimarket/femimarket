package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_NOTE = 0

private const val LEN_NOTE = 32

const val CARE_CREATE_ROTA_STRIDE = 32

@JvmInline
value class CareCreateRotaRef(val bytes: ByteArray) {

    companion object {
        operator fun invoke(): CareCreateRotaRef = CareCreateRotaRef(ByteArray(CARE_CREATE_ROTA_STRIDE))
    }

    val note: String get() = bytes.text(OFF_NOTE, LEN_NOTE)

    fun populate(note: String) {
        bytes.writeText(OFF_NOTE, LEN_NOTE, note)
    }
}
