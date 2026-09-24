package market.femi.models

private const val OFF_ID = 0
private const val OFF_KIND = 8
private const val OFF_WEIGHT_MIN_SAME_CLIENT_GAP_MINS = 12
private const val OFF_WEIGHT_PENALTY_NON_PREFERRED_WORKER = 16
private const val OFF_WEIGHT_PENALTY_PARTIAL_DOUBLE_UP = 20
private const val OFF_WEIGHT_PENALTY_PER_MINUTE_EARLY_LEAVE = 24
private const val OFF_WEIGHT_PENALTY_PER_MINUTE_LATE = 28
private const val OFF_WEIGHT_PENALTY_PER_MINUTE_PERMISSIONED_STRETCH = 32
private const val OFF_WEIGHT_PENALTY_PER_MINUTE_START_MOVED = 36
private const val OFF_WEIGHT_PENALTY_PER_MINUTE_TRAVEL = 40
private const val OFF_WEIGHT_PENALTY_PER_TAXI_JOURNEY = 44
private const val OFF_WEIGHT_PENALTY_UNCOVERED_HIGH_PRIORITY_MULTIPLIER = 48
private const val OFF_WEIGHT_PENALTY_UNCOVERED_VISIT = 56
private const val OFF_WEIGHT_SOLVER_MAX_SECONDS = 60
private const val OFF_WEIGHT_SOLVER_WORKERS = 64
private const val OFF_REASON = 68
private const val OFF_CREATED_BY = 104
private const val OFF_UPDATED_BY = 112
private const val OFF_CREATED_AT = 120
private const val OFF_UPDATED_AT = 128

private const val LEN_REASON = 32

const val CARE_LIST_WEIGHT_RECORD_STRIDE = 136

@JvmInline
value class CareListWeightRef(val bytes: ByteArray) {

    val size: Int get() = bytes.size / CARE_LIST_WEIGHT_RECORD_STRIDE

    private fun offsetOf(index: Int, baseOffset: Int): Int {
        require(index in 0 until size) { "Index out of bounds: $index" }
        return baseOffset + index * CARE_LIST_WEIGHT_RECORD_STRIDE
    }

    fun id(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_ID).toULong()

    fun kind(index: Int = 0, baseOffset: Int = 0): UByte = bytes[offsetOf(index, baseOffset) + OFF_KIND].toUByte()

    fun weightMinSameClientGapMins(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_WEIGHT_MIN_SAME_CLIENT_GAP_MINS)

    fun weightPenaltyNonPreferredWorker(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_WEIGHT_PENALTY_NON_PREFERRED_WORKER)

    fun weightPenaltyPartialDoubleUp(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_WEIGHT_PENALTY_PARTIAL_DOUBLE_UP)

    fun weightPenaltyPerMinuteEarlyLeave(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_WEIGHT_PENALTY_PER_MINUTE_EARLY_LEAVE)

    fun weightPenaltyPerMinuteLate(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_WEIGHT_PENALTY_PER_MINUTE_LATE)

    fun weightPenaltyPerMinutePermissionedStretch(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_WEIGHT_PENALTY_PER_MINUTE_PERMISSIONED_STRETCH)

    fun weightPenaltyPerMinuteStartMoved(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_WEIGHT_PENALTY_PER_MINUTE_START_MOVED)

    fun weightPenaltyPerMinuteTravel(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_WEIGHT_PENALTY_PER_MINUTE_TRAVEL)

    fun weightPenaltyPerTaxiJourney(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_WEIGHT_PENALTY_PER_TAXI_JOURNEY)

    fun weightPenaltyUncoveredHighPriorityMultiplier(index: Int = 0, baseOffset: Int = 0): Double =
        Double.fromBits(bytes.readLongLe(offsetOf(index, baseOffset) + OFF_WEIGHT_PENALTY_UNCOVERED_HIGH_PRIORITY_MULTIPLIER))

    fun weightPenaltyUncoveredVisit(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_WEIGHT_PENALTY_UNCOVERED_VISIT)

    fun weightSolverMaxSeconds(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_WEIGHT_SOLVER_MAX_SECONDS)

    fun weightSolverWorkers(index: Int = 0, baseOffset: Int = 0): Int = bytes.readIntLe(offsetOf(index, baseOffset) + OFF_WEIGHT_SOLVER_WORKERS)

    fun reason(index: Int = 0, baseOffset: Int = 0): String = bytes.text(offsetOf(index, baseOffset) + OFF_REASON, LEN_REASON)

    fun createdBy(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_CREATED_BY).toULong()

    fun updatedBy(index: Int = 0, baseOffset: Int = 0): ULong = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_UPDATED_BY).toULong()

    fun createdAt(index: Int = 0, baseOffset: Int = 0): Long = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_CREATED_AT)

    fun updatedAt(index: Int = 0, baseOffset: Int = 0): Long = bytes.readLongLe(offsetOf(index, baseOffset) + OFF_UPDATED_AT)

    fun write(
        index: Int = 0,
        baseOffset: Int = 0,
        id: ULong = id(index, baseOffset),
        weightMinSameClientGapMins: Int = weightMinSameClientGapMins(index, baseOffset),
        weightPenaltyNonPreferredWorker: Int = weightPenaltyNonPreferredWorker(index, baseOffset),
        weightPenaltyPartialDoubleUp: Int = weightPenaltyPartialDoubleUp(index, baseOffset),
        weightPenaltyPerMinuteEarlyLeave: Int = weightPenaltyPerMinuteEarlyLeave(index, baseOffset),
        weightPenaltyPerMinuteLate: Int = weightPenaltyPerMinuteLate(index, baseOffset),
        weightPenaltyPerMinutePermissionedStretch: Int = weightPenaltyPerMinutePermissionedStretch(index, baseOffset),
        weightPenaltyPerMinuteStartMoved: Int = weightPenaltyPerMinuteStartMoved(index, baseOffset),
        weightPenaltyPerMinuteTravel: Int = weightPenaltyPerMinuteTravel(index, baseOffset),
        weightPenaltyPerTaxiJourney: Int = weightPenaltyPerTaxiJourney(index, baseOffset),
        weightPenaltyUncoveredHighPriorityMultiplier: Double = weightPenaltyUncoveredHighPriorityMultiplier(index, baseOffset),
        weightPenaltyUncoveredVisit: Int = weightPenaltyUncoveredVisit(index, baseOffset),
        weightSolverMaxSeconds: Int = weightSolverMaxSeconds(index, baseOffset),
        weightSolverWorkers: Int = weightSolverWorkers(index, baseOffset),
        reason: String = reason(index, baseOffset),
        createdBy: ULong = createdBy(index, baseOffset),
        updatedBy: ULong = updatedBy(index, baseOffset),
        createdAt: Long = createdAt(index, baseOffset),
        updatedAt: Long = updatedAt(index, baseOffset),
    ) {
        val offset = offsetOf(index, baseOffset)
        bytes.writeLongLe(offset + OFF_ID, id.toLong())
        bytes.writeIntLe(offset + OFF_WEIGHT_MIN_SAME_CLIENT_GAP_MINS, weightMinSameClientGapMins)
        bytes.writeIntLe(offset + OFF_WEIGHT_PENALTY_NON_PREFERRED_WORKER, weightPenaltyNonPreferredWorker)
        bytes.writeIntLe(offset + OFF_WEIGHT_PENALTY_PARTIAL_DOUBLE_UP, weightPenaltyPartialDoubleUp)
        bytes.writeIntLe(offset + OFF_WEIGHT_PENALTY_PER_MINUTE_EARLY_LEAVE, weightPenaltyPerMinuteEarlyLeave)
        bytes.writeIntLe(offset + OFF_WEIGHT_PENALTY_PER_MINUTE_LATE, weightPenaltyPerMinuteLate)
        bytes.writeIntLe(offset + OFF_WEIGHT_PENALTY_PER_MINUTE_PERMISSIONED_STRETCH, weightPenaltyPerMinutePermissionedStretch)
        bytes.writeIntLe(offset + OFF_WEIGHT_PENALTY_PER_MINUTE_START_MOVED, weightPenaltyPerMinuteStartMoved)
        bytes.writeIntLe(offset + OFF_WEIGHT_PENALTY_PER_MINUTE_TRAVEL, weightPenaltyPerMinuteTravel)
        bytes.writeIntLe(offset + OFF_WEIGHT_PENALTY_PER_TAXI_JOURNEY, weightPenaltyPerTaxiJourney)
        bytes.writeLongLe(offset + OFF_WEIGHT_PENALTY_UNCOVERED_HIGH_PRIORITY_MULTIPLIER, weightPenaltyUncoveredHighPriorityMultiplier.toRawBits())
        bytes.writeIntLe(offset + OFF_WEIGHT_PENALTY_UNCOVERED_VISIT, weightPenaltyUncoveredVisit)
        bytes.writeIntLe(offset + OFF_WEIGHT_SOLVER_MAX_SECONDS, weightSolverMaxSeconds)
        bytes.writeIntLe(offset + OFF_WEIGHT_SOLVER_WORKERS, weightSolverWorkers)
        bytes.writeText(offset + OFF_REASON, LEN_REASON, reason)
        bytes.writeLongLe(offset + OFF_CREATED_BY, createdBy.toLong())
        bytes.writeLongLe(offset + OFF_UPDATED_BY, updatedBy.toLong())
        bytes.writeLongLe(offset + OFF_CREATED_AT, createdAt)
        bytes.writeLongLe(offset + OFF_UPDATED_AT, updatedAt)
    }
}
