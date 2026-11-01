//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_SAVE = 0
//private const val OFF_PAD = 1
//
//const val CARE_VALIDATE_ROTA_RECORD_STRIDE = 64
//
//const val CARE_VALIDATE_ROTA_SAVE_FALSE: UByte = 0u
//const val CARE_VALIDATE_ROTA_SAVE_TRUE: UByte = 1u
//
//@JvmInline
//value class CareValidateRotaRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / CARE_VALIDATE_ROTA_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * CARE_VALIDATE_ROTA_RECORD_STRIDE
//    }
//
//    fun save(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_SAVE].toUByte()
//
//    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        save: UByte = save(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes[offset + OFF_SAVE] = save.toByte()
//    }
//}
//
//fun careValidateRotaSaveLabel(save: UByte): String = when (save) {
//    CARE_VALIDATE_ROTA_SAVE_FALSE -> "CARE_VALIDATE_ROTA_SAVE_FALSE"
//    CARE_VALIDATE_ROTA_SAVE_TRUE -> "CARE_VALIDATE_ROTA_SAVE_TRUE"
//    else -> error("CareValidateRotaDto.save $save")
//}
//