//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_ID = 0
//private const val OFF_KIND = 8
//private const val OFF_HEADER_PAD = 10
//private const val OFF_USER_ID = 16
//private const val OFF_B_ID = 24
//private const val OFF_PENCE = 32
//private const val OFF_TIMESTAMP = 40
//private const val OFF_UNTIL = 48
//private const val OFF_PAD = 56
//
//const val PAYMENT_LIST_PAYMENT_RECORD_STRIDE = 64
//
//const val PAYMENT_LIST_PAYMENT_OP_NONE: UByte = 0u
//const val PAYMENT_LIST_PAYMENT_OP_EQ: UByte = 1u
//const val PAYMENT_LIST_PAYMENT_OP_GT: UByte = 2u
//const val PAYMENT_LIST_PAYMENT_OP_GTE: UByte = 3u
//const val PAYMENT_LIST_PAYMENT_OP_LT: UByte = 4u
//const val PAYMENT_LIST_PAYMENT_OP_LTE: UByte = 5u
//
//const val PAYMENT_LIST_PAYMENT_FIELD_ID: UInt = 0u
//const val PAYMENT_LIST_PAYMENT_FIELD_USER_ID: UInt = 1u
//const val PAYMENT_LIST_PAYMENT_FIELD_B_ID: UInt = 2u
//const val PAYMENT_LIST_PAYMENT_FIELD_PENCE: UInt = 3u
//const val PAYMENT_LIST_PAYMENT_FIELD_TIMESTAMP: UInt = 4u
//const val PAYMENT_LIST_PAYMENT_FIELD_UNTIL: UInt = 5u
//
//@JvmInline
//value class PaymentListPaymentRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / PAYMENT_LIST_PAYMENT_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * PAYMENT_LIST_PAYMENT_RECORD_STRIDE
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
//    fun bId(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_B_ID).toULong()
//
//    fun pence(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_PENCE).toULong()
//
//    fun timestamp(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_TIMESTAMP).toULong()
//
//    fun until(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_UNTIL).toULong()
//
//    fun pad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_PAD
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        id: ULong = id(index, baseOffset),
//        kind: UShort = kind(index, baseOffset),
//        userId: ULong = userId(index, baseOffset),
//        bId: ULong = bId(index, baseOffset),
//        pence: ULong = pence(index, baseOffset),
//        timestamp: ULong = timestamp(index, baseOffset),
//        until: ULong = until(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_ID, id.toLong())
//        bytes.writeShortLe(offset + OFF_KIND, kind.toShort())
//        bytes.writeLongLe(offset + OFF_USER_ID, userId.toLong())
//        bytes.writeLongLe(offset + OFF_B_ID, bId.toLong())
//        bytes.writeLongLe(offset + OFF_PENCE, pence.toLong())
//        bytes.writeLongLe(offset + OFF_TIMESTAMP, timestamp.toLong())
//        bytes.writeLongLe(offset + OFF_UNTIL, until.toLong())
//    }
//}
//