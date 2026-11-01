//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_ID = 0
//private const val OFF_KIND = 8
//private const val OFF_HEADER_PAD = 10
//private const val OFF_ROTA_ID = 16
//private const val OFF_STAFF_ID = 24
//private const val OFF_SLOT_ID = 32
//private const val OFF_START_TIME = 40
//private const val OFF_END_TIME = 44
//private const val OFF_STATUS = 48
//private const val OFF_STATUS_PAD = 49
//private const val OFF_CLOCK_IN = 52
//private const val OFF_CLOCK_OUT = 56
//private const val OFF_RATING = 60
//private const val OFF_PAD = 61
//
//const val CARE_LIST_SHIFT_RECORD_STRIDE = 64
//
//const val CARE_LIST_SHIFT_STATUS_FALSE: UByte = 0u
//const val CARE_LIST_SHIFT_STATUS_TRUE: UByte = 1u
//
//const val CARE_LIST_SHIFT_OP_NONE: UByte = 0u
//const val CARE_LIST_SHIFT_OP_EQ: UByte = 1u
//const val CARE_LIST_SHIFT_OP_GT: UByte = 2u
//const val CARE_LIST_SHIFT_OP_GTE: UByte = 3u
//const val CARE_LIST_SHIFT_OP_LT: UByte = 4u
//const val CARE_LIST_SHIFT_OP_LTE: UByte = 5u
//
//const val CARE_LIST_SHIFT_FIELD_ID: UInt = 0u
//const val CARE_LIST_SHIFT_FIELD_ROTA_ID: UInt = 1u
//const val CARE_LIST_SHIFT_FIELD_STAFF_ID: UInt = 2u
//const val CARE_LIST_SHIFT_FIELD_SLOT_ID: UInt = 3u
//const val CARE_LIST_SHIFT_FIELD_START_TIME: UInt = 4u
//const val CARE_LIST_SHIFT_FIELD_END_TIME: UInt = 5u
//const val CARE_LIST_SHIFT_FIELD_STATUS: UInt = 6u
//const val CARE_LIST_SHIFT_FIELD_CLOCK_IN: UInt = 7u
//const val CARE_LIST_SHIFT_FIELD_CLOCK_OUT: UInt = 8u
//const val CARE_LIST_SHIFT_FIELD_RATING: UInt = 9u
//
//@JvmInline
//value class CareListShiftRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / CARE_LIST_SHIFT_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * CARE_LIST_SHIFT_RECORD_STRIDE
//    }
//
//    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()
//
//    fun kind(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_KIND).toUShort()
//
//    fun headerPad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_HEADER_PAD
//
//    fun rotaId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ROTA_ID).toULong()
//
//    fun staffId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_STAFF_ID).toULong()
//
//    fun slotId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_SLOT_ID).toULong()
//
//    fun startTime(index: Int = 0, baseOffset: Int = 0): UInt = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_START_TIME).toUInt()
//
//    fun endTime(index: Int = 0, baseOffset: Int = 0): UInt = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_END_TIME).toUInt()
//
//    fun status(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_STATUS].toUByte()
//
//    fun statusPad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_STATUS_PAD
//
//    fun clockIn(index: Int = 0, baseOffset: Int = 0): UInt = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_CLOCK_IN).toUInt()
//
//    fun clockOut(index: Int = 0, baseOffset: Int = 0): UInt = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_CLOCK_OUT).toUInt()
//
//    fun rating(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_RATING].toUByte()
//
//    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        id: ULong = id(index, baseOffset),
//        kind: UShort = kind(index, baseOffset),
//        rotaId: ULong = rotaId(index, baseOffset),
//        staffId: ULong = staffId(index, baseOffset),
//        slotId: ULong = slotId(index, baseOffset),
//        startTime: UInt = startTime(index, baseOffset),
//        endTime: UInt = endTime(index, baseOffset),
//        status: UByte = status(index, baseOffset),
//        clockIn: UInt = clockIn(index, baseOffset),
//        clockOut: UInt = clockOut(index, baseOffset),
//        rating: UByte = rating(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_ID, id.toLong())
//        bytes.writeShortLe(offset + OFF_KIND, kind.toShort())
//        bytes.writeLongLe(offset + OFF_ROTA_ID, rotaId.toLong())
//        bytes.writeLongLe(offset + OFF_STAFF_ID, staffId.toLong())
//        bytes.writeLongLe(offset + OFF_SLOT_ID, slotId.toLong())
//        bytes.writeIntLe(offset + OFF_START_TIME, startTime.toInt())
//        bytes.writeIntLe(offset + OFF_END_TIME, endTime.toInt())
//        bytes[offset + OFF_STATUS] = status.toByte()
//        bytes.writeIntLe(offset + OFF_CLOCK_IN, clockIn.toInt())
//        bytes.writeIntLe(offset + OFF_CLOCK_OUT, clockOut.toInt())
//        bytes[offset + OFF_RATING] = rating.toByte()
//    }
//}
//
//fun careListShiftStatusLabel(status: UByte): String = when (status) {
//    CARE_LIST_SHIFT_STATUS_FALSE -> "CARE_LIST_SHIFT_STATUS_FALSE"
//    CARE_LIST_SHIFT_STATUS_TRUE -> "CARE_LIST_SHIFT_STATUS_TRUE"
//    else -> error("CareListShift.status $status")
//}
//