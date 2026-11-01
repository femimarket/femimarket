//package market.femi.models
//
//import kotlin.jvm.JvmInline
//
//private const val OFF_ID = 0
//private const val OFF_KIND = 8
//private const val OFF_HEADER_PAD = 10
//private const val OFF_WEIGHT_PENALTY_UNCOVERED_HIGH_PRIORITY_MULTIPLIER = 16
//private const val OFF_WEIGHT_MIN_SAME_CLIENT_GAP_MINS = 24
//private const val OFF_WEIGHT_PENALTY_NON_PREFERRED_WORKER = 28
//private const val OFF_WEIGHT_PENALTY_PARTIAL_DOUBLE_UP = 32
//private const val OFF_WEIGHT_PENALTY_PER_MINUTE_EARLY_LEAVE = 36
//private const val OFF_WEIGHT_PENALTY_PER_MINUTE_LATE = 40
//private const val OFF_WEIGHT_PENALTY_PER_MINUTE_PERMISSIONED_STRETCH = 44
//private const val OFF_WEIGHT_PENALTY_PER_MINUTE_START_MOVED = 48
//private const val OFF_WEIGHT_PENALTY_PER_MINUTE_TRAVEL = 52
//private const val OFF_WEIGHT_PENALTY_PER_TAXI_JOURNEY = 56
//private const val OFF_WEIGHT_PENALTY_UNCOVERED_VISIT = 60
//
//const val CARE_LIST_WEIGHT_RECORD_STRIDE = 64
//
//const val CARE_LIST_WEIGHT_OP_NONE: UByte = 0u
//const val CARE_LIST_WEIGHT_OP_EQ: UByte = 1u
//const val CARE_LIST_WEIGHT_OP_GT: UByte = 2u
//const val CARE_LIST_WEIGHT_OP_GTE: UByte = 3u
//const val CARE_LIST_WEIGHT_OP_LT: UByte = 4u
//const val CARE_LIST_WEIGHT_OP_LTE: UByte = 5u
//
//const val CARE_LIST_WEIGHT_FIELD_ID: UInt = 0u
//const val CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_UNCOVERED_HIGH_PRIORITY_MULTIPLIER: UInt = 1u
//const val CARE_LIST_WEIGHT_FIELD_WEIGHT_MIN_SAME_CLIENT_GAP_MINS: UInt = 2u
//const val CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_NON_PREFERRED_WORKER: UInt = 3u
//const val CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PARTIAL_DOUBLE_UP: UInt = 4u
//const val CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PER_MINUTE_EARLY_LEAVE: UInt = 5u
//const val CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PER_MINUTE_LATE: UInt = 6u
//const val CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PER_MINUTE_PERMISSIONED_STRETCH: UInt = 7u
//const val CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PER_MINUTE_START_MOVED: UInt = 8u
//const val CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PER_MINUTE_TRAVEL: UInt = 9u
//const val CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PER_TAXI_JOURNEY: UInt = 10u
//const val CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_UNCOVERED_VISIT: UInt = 11u
//
//@JvmInline
//value class CareListWeightRef(val bytes: ByteArray) {
//
//    val size: Int get() = bytes.size / CARE_LIST_WEIGHT_RECORD_STRIDE
//
//    private fun offsetOf(index: Int, baseOffset: Int): Int {
//        require(index in 0 until size) { "Index out of bounds: $index" }
//        return baseOffset + index * CARE_LIST_WEIGHT_RECORD_STRIDE
//    }
//
//    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()
//
//    fun kind(index: Int = 0, baseOffset: Int = 0): UShort = bytes.readShortLe(offsetOf(index, baseOffset) + OFF_KIND).toUShort()
//
//    fun headerPad(index: Int = 0, baseOffset: Int = 0): Int = offsetOf(index, baseOffset) + OFF_HEADER_PAD
//
//    fun weightPenaltyUncoveredHighPriorityMultiplier(index: Int = 0, baseOffset: Int = 0): Double = Double.fromBits(bytes.readLongLe(offsetOf(index, baseOffset) + OFF_WEIGHT_PENALTY_UNCOVERED_HIGH_PRIORITY_MULTIPLIER))
//
//    fun weightMinSameClientGapMins(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_WEIGHT_MIN_SAME_CLIENT_GAP_MINS)
//
//    fun weightPenaltyNonPreferredWorker(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_WEIGHT_PENALTY_NON_PREFERRED_WORKER)
//
//    fun weightPenaltyPartialDoubleUp(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_WEIGHT_PENALTY_PARTIAL_DOUBLE_UP)
//
//    fun weightPenaltyPerMinuteEarlyLeave(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_WEIGHT_PENALTY_PER_MINUTE_EARLY_LEAVE)
//
//    fun weightPenaltyPerMinuteLate(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_WEIGHT_PENALTY_PER_MINUTE_LATE)
//
//    fun weightPenaltyPerMinutePermissionedStretch(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_WEIGHT_PENALTY_PER_MINUTE_PERMISSIONED_STRETCH)
//
//    fun weightPenaltyPerMinuteStartMoved(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_WEIGHT_PENALTY_PER_MINUTE_START_MOVED)
//
//    fun weightPenaltyPerMinuteTravel(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_WEIGHT_PENALTY_PER_MINUTE_TRAVEL)
//
//    fun weightPenaltyPerTaxiJourney(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_WEIGHT_PENALTY_PER_TAXI_JOURNEY)
//
//    fun weightPenaltyUncoveredVisit(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_WEIGHT_PENALTY_UNCOVERED_VISIT)
//
//    fun write(
//        index: Int = 0,
//        baseOffset: Int = 0,
//        id: ULong = id(index, baseOffset),
//        kind: UShort = kind(index, baseOffset),
//        weightPenaltyUncoveredHighPriorityMultiplier: Double = weightPenaltyUncoveredHighPriorityMultiplier(index, baseOffset),
//        weightMinSameClientGapMins: Int = weightMinSameClientGapMins(index, baseOffset),
//        weightPenaltyNonPreferredWorker: Int = weightPenaltyNonPreferredWorker(index, baseOffset),
//        weightPenaltyPartialDoubleUp: Int = weightPenaltyPartialDoubleUp(index, baseOffset),
//        weightPenaltyPerMinuteEarlyLeave: Int = weightPenaltyPerMinuteEarlyLeave(index, baseOffset),
//        weightPenaltyPerMinuteLate: Int = weightPenaltyPerMinuteLate(index, baseOffset),
//        weightPenaltyPerMinutePermissionedStretch: Int = weightPenaltyPerMinutePermissionedStretch(index, baseOffset),
//        weightPenaltyPerMinuteStartMoved: Int = weightPenaltyPerMinuteStartMoved(index, baseOffset),
//        weightPenaltyPerMinuteTravel: Int = weightPenaltyPerMinuteTravel(index, baseOffset),
//        weightPenaltyPerTaxiJourney: Int = weightPenaltyPerTaxiJourney(index, baseOffset),
//        weightPenaltyUncoveredVisit: Int = weightPenaltyUncoveredVisit(index, baseOffset),
//    ) {
//        val offset = offsetOf(index, baseOffset)
//        bytes.writeLongLe(offset + OFF_ID, id.toLong())
//        bytes.writeShortLe(offset + OFF_KIND, kind.toShort())
//        bytes.writeLongLe(offset + OFF_WEIGHT_PENALTY_UNCOVERED_HIGH_PRIORITY_MULTIPLIER, weightPenaltyUncoveredHighPriorityMultiplier.toRawBits())
//        bytes.writeIntLe(offset + OFF_WEIGHT_MIN_SAME_CLIENT_GAP_MINS, weightMinSameClientGapMins)
//        bytes.writeIntLe(offset + OFF_WEIGHT_PENALTY_NON_PREFERRED_WORKER, weightPenaltyNonPreferredWorker)
//        bytes.writeIntLe(offset + OFF_WEIGHT_PENALTY_PARTIAL_DOUBLE_UP, weightPenaltyPartialDoubleUp)
//        bytes.writeIntLe(offset + OFF_WEIGHT_PENALTY_PER_MINUTE_EARLY_LEAVE, weightPenaltyPerMinuteEarlyLeave)
//        bytes.writeIntLe(offset + OFF_WEIGHT_PENALTY_PER_MINUTE_LATE, weightPenaltyPerMinuteLate)
//        bytes.writeIntLe(offset + OFF_WEIGHT_PENALTY_PER_MINUTE_PERMISSIONED_STRETCH, weightPenaltyPerMinutePermissionedStretch)
//        bytes.writeIntLe(offset + OFF_WEIGHT_PENALTY_PER_MINUTE_START_MOVED, weightPenaltyPerMinuteStartMoved)
//        bytes.writeIntLe(offset + OFF_WEIGHT_PENALTY_PER_MINUTE_TRAVEL, weightPenaltyPerMinuteTravel)
//        bytes.writeIntLe(offset + OFF_WEIGHT_PENALTY_PER_TAXI_JOURNEY, weightPenaltyPerTaxiJourney)
//        bytes.writeIntLe(offset + OFF_WEIGHT_PENALTY_UNCOVERED_VISIT, weightPenaltyUncoveredVisit)
//    }
//}
//