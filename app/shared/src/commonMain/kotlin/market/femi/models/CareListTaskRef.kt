//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_ID = 0
//private const val OFF_KIND = 8
//private const val OFF_HEADER_PAD = 10
//private const val OFF_USER_ID = 16
//private const val OFF_SLOT_ID = 24
//private const val OFF_TASK_TYPE = 32
//private const val OFF_PAD = 33
//
//const val CARE_LIST_TASK_RECORD_STRIDE = 64
//
//const val CARE_LIST_TASK_TASK_TYPE_CETRIZINE_10MG_TABS: UByte = 0u
//const val CARE_LIST_TASK_TASK_TYPE_THIAMINE_100MG: UByte = 1u
//const val CARE_LIST_TASK_TASK_TYPE_LANSOPRAZOLE_30MG: UByte = 2u
//const val CARE_LIST_TASK_TASK_TYPE_CODYDRAMOL: UByte = 3u
//const val CARE_LIST_TASK_TASK_TYPE_LAMOTRIGINE: UByte = 4u
//const val CARE_LIST_TASK_TASK_TYPE_VALACICLOVIR_500MG: UByte = 5u
//
//const val CARE_LIST_TASK_OP_NONE: UByte = 0u
//const val CARE_LIST_TASK_OP_EQ: UByte = 1u
//const val CARE_LIST_TASK_OP_GT: UByte = 2u
//const val CARE_LIST_TASK_OP_GTE: UByte = 3u
//const val CARE_LIST_TASK_OP_LT: UByte = 4u
//const val CARE_LIST_TASK_OP_LTE: UByte = 5u
//
//const val CARE_LIST_TASK_FIELD_ID: UInt = 0u
//const val CARE_LIST_TASK_FIELD_USER_ID: UInt = 1u
//const val CARE_LIST_TASK_FIELD_SLOT_ID: UInt = 2u
//const val CARE_LIST_TASK_FIELD_TASK_TYPE: UInt = 3u
//
//@JvmInline
//value class CareListTaskRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / CARE_LIST_TASK_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * CARE_LIST_TASK_RECORD_STRIDE
//    }
//
//    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()
//
//    fun kind(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_KIND).toUShort()
//
//    fun headerPad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_HEADER_PAD
//
//    fun userId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_USER_ID).toULong()
//
//    fun slotId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_SLOT_ID).toULong()
//
//    fun taskType(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_TASK_TYPE].toUByte()
//
//    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        id: ULong = id(index, baseOffset),
//        kind: UShort = kind(index, baseOffset),
//        userId: ULong = userId(index, baseOffset),
//        slotId: ULong = slotId(index, baseOffset),
//        taskType: UByte = taskType(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_ID, id.toLong())
//        bytes.writeShortLe(offset + OFF_KIND, kind.toShort())
//        bytes.writeLongLe(offset + OFF_USER_ID, userId.toLong())
//        bytes.writeLongLe(offset + OFF_SLOT_ID, slotId.toLong())
//        bytes[offset + OFF_TASK_TYPE] = taskType.toByte()
//    }
//}
//
//fun careListTaskTaskTypeLabel(taskType: UByte): String = when (taskType) {
//    CARE_LIST_TASK_TASK_TYPE_CETRIZINE_10MG_TABS -> "CARE_LIST_TASK_TASK_TYPE_CETRIZINE_10MG_TABS"
//    CARE_LIST_TASK_TASK_TYPE_THIAMINE_100MG -> "CARE_LIST_TASK_TASK_TYPE_THIAMINE_100MG"
//    CARE_LIST_TASK_TASK_TYPE_LANSOPRAZOLE_30MG -> "CARE_LIST_TASK_TASK_TYPE_LANSOPRAZOLE_30MG"
//    CARE_LIST_TASK_TASK_TYPE_CODYDRAMOL -> "CARE_LIST_TASK_TASK_TYPE_CODYDRAMOL"
//    CARE_LIST_TASK_TASK_TYPE_LAMOTRIGINE -> "CARE_LIST_TASK_TASK_TYPE_LAMOTRIGINE"
//    CARE_LIST_TASK_TASK_TYPE_VALACICLOVIR_500MG -> "CARE_LIST_TASK_TASK_TYPE_VALACICLOVIR_500MG"
//    else -> error("CareListTask.task_type $taskType")
//}
//