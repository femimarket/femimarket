package market.femi.models

import kotlin.jvm.JvmInline

private const val OFF_ID = 0
private const val OFF_AVAILABILITY = 8
private const val OFF_PAD = 16

const val CARE_SOLVE_ROTA_STRIDE = 64

@JvmInline
value class CareSolveRotaRef(val bytes: ByteArray) {

    companion object {
        operator fun invoke(): CareSolveRotaRef = CareSolveRotaRef(ByteArray(CARE_SOLVE_ROTA_STRIDE))
    }

    val id: ULong get() = bytes.readLongLe(OFF_ID).toULong()

    val availability: ULong get() = bytes.readLongLe(OFF_AVAILABILITY).toULong()

    val pad: Int get() = OFF_PAD

    fun populate(id: ULong, availability: ULong) {
        bytes.writeLongLe(OFF_ID, id.toLong())
        bytes.writeLongLe(OFF_AVAILABILITY, availability.toLong())
    }
}
