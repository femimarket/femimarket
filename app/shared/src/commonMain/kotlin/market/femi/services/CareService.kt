package market.femi.services

import io.ktor.client.request.get
import io.ktor.client.request.header
import io.ktor.client.request.patch
import io.ktor.client.request.post
import io.ktor.client.request.put
import io.ktor.client.request.setBody
import io.ktor.client.statement.bodyAsText
import io.ktor.client.statement.readRawBytes
import io.ktor.http.ContentType
import io.ktor.http.contentType
import io.ktor.http.isSuccess
import market.femi.models.CareListDocRef
import market.femi.models.CareListHolidayRef
import market.femi.models.CareListRotaRef
import market.femi.models.CareListShiftRef
import market.femi.models.CareListSlotRef
import market.femi.models.CareListTravelRef
import market.femi.models.CareListWeightRef
import market.femi.models.CareListWhitelistRef
import market.femi.models.writeIntLe
import market.femi.models.writeLongLe
import market.femi.models.writeShortLe
import market.femi.models.writeText

interface CareService {
    object ListDoc {
        const val OPS_ID_EQ: ULong = 0x1uL
        const val OPS_ID_GT: ULong = 0x2uL
        const val OPS_ID_GTE: ULong = 0x3uL
        const val OPS_ID_LT: ULong = 0x4uL
        const val OPS_ID_LTE: ULong = 0x5uL
        const val OPS_USER_ID_EQ: ULong = 0x8uL
        const val OPS_USER_ID_GT: ULong = 0x10uL
        const val OPS_USER_ID_GTE: ULong = 0x18uL
        const val OPS_USER_ID_LT: ULong = 0x20uL
        const val OPS_USER_ID_LTE: ULong = 0x28uL
        const val OPS_B_ID_EQ: ULong = 0x40uL
        const val OPS_B_ID_GT: ULong = 0x80uL
        const val OPS_B_ID_GTE: ULong = 0xC0uL
        const val OPS_B_ID_LT: ULong = 0x100uL
        const val OPS_B_ID_LTE: ULong = 0x140uL
        const val OPS_DOC_TYPE_EQ: ULong = 0x200uL
        const val OPS_DOC_TYPE_GT: ULong = 0x400uL
        const val OPS_DOC_TYPE_GTE: ULong = 0x600uL
        const val OPS_DOC_TYPE_LT: ULong = 0x800uL
        const val OPS_DOC_TYPE_LTE: ULong = 0xA00uL
    }
    suspend fun listDoc(
        id: Long = 0,
        userId: Long = 0,
        bId: Long = 0,
        docType: UByte = 0u,
        ops: ULong = 0uL,
    ): CareListDocRef
    suspend fun createListDoc(
        userId: Long,
        bId: Long,
        docType: UByte,
    ): CareListDocRef
    suspend fun updateListDoc(
        id: Long,
        userId: Long,
        bId: Long,
        docType: UByte,
    )
    suspend fun patchListDocUserId(
        id: Long,
        userId: Long,
    )
    suspend fun patchListDocBId(
        id: Long,
        bId: Long,
    )
    suspend fun patchListDocDocType(
        id: Long,
        docType: UByte,
    )
    object ListRota {
        const val OPS_ID_EQ: ULong = 0x1uL
        const val OPS_ID_GT: ULong = 0x2uL
        const val OPS_ID_GTE: ULong = 0x3uL
        const val OPS_ID_LT: ULong = 0x4uL
        const val OPS_ID_LTE: ULong = 0x5uL
        const val OPS_USER_ID_EQ: ULong = 0x8uL
        const val OPS_USER_ID_GT: ULong = 0x10uL
        const val OPS_USER_ID_GTE: ULong = 0x18uL
        const val OPS_USER_ID_LT: ULong = 0x20uL
        const val OPS_USER_ID_LTE: ULong = 0x28uL
        const val OPS_TIMESTAMP_EQ: ULong = 0x40uL
        const val OPS_TIMESTAMP_GT: ULong = 0x80uL
        const val OPS_TIMESTAMP_GTE: ULong = 0xC0uL
        const val OPS_TIMESTAMP_LT: ULong = 0x100uL
        const val OPS_TIMESTAMP_LTE: ULong = 0x140uL
    }
    suspend fun listRota(
        id: Long = 0,
        userId: Long = 0,
        timestamp: ULong = 0uL,
        ops: ULong = 0uL,
    ): CareListRotaRef
    suspend fun createListRota(
        userId: Long,
        timestamp: ULong,
    ): CareListRotaRef
    suspend fun updateListRota(
        id: Long,
        userId: Long,
        timestamp: ULong,
    )
    suspend fun patchListRotaUserId(
        id: Long,
        userId: Long,
    )
    suspend fun patchListRotaTimestamp(
        id: Long,
        timestamp: ULong,
    )
    object ListWhitelist {
        const val OPS_ID_EQ: ULong = 0x1uL
        const val OPS_ID_GT: ULong = 0x2uL
        const val OPS_ID_GTE: ULong = 0x3uL
        const val OPS_ID_LT: ULong = 0x4uL
        const val OPS_ID_LTE: ULong = 0x5uL
        const val OPS_STAFF_ID_EQ: ULong = 0x8uL
        const val OPS_STAFF_ID_GT: ULong = 0x10uL
        const val OPS_STAFF_ID_GTE: ULong = 0x18uL
        const val OPS_STAFF_ID_LT: ULong = 0x20uL
        const val OPS_STAFF_ID_LTE: ULong = 0x28uL
        const val OPS_B_ID_EQ: ULong = 0x40uL
        const val OPS_B_ID_GT: ULong = 0x80uL
        const val OPS_B_ID_GTE: ULong = 0xC0uL
        const val OPS_B_ID_LT: ULong = 0x100uL
        const val OPS_B_ID_LTE: ULong = 0x140uL
        const val OPS_B_KIND_EQ: ULong = 0x200uL
        const val OPS_B_KIND_GT: ULong = 0x400uL
        const val OPS_B_KIND_GTE: ULong = 0x600uL
        const val OPS_B_KIND_LT: ULong = 0x800uL
        const val OPS_B_KIND_LTE: ULong = 0xA00uL
    }
    suspend fun listWhitelist(
        id: Long = 0,
        staffId: Long = 0,
        bId: Long = 0,
        bKind: UByte = 0u,
        ops: ULong = 0uL,
    ): CareListWhitelistRef
    suspend fun createListWhitelist(
        staffId: Long,
        bId: Long,
        bKind: UByte,
    ): CareListWhitelistRef
    suspend fun updateListWhitelist(
        id: Long,
        staffId: Long,
        bId: Long,
        bKind: UByte,
    )
    suspend fun patchListWhitelistStaffId(
        id: Long,
        staffId: Long,
    )
    suspend fun patchListWhitelistBId(
        id: Long,
        bId: Long,
    )
    suspend fun patchListWhitelistBKind(
        id: Long,
        bKind: UByte,
    )
    object ListHoliday {
        const val OPS_ID_EQ: ULong = 0x1uL
        const val OPS_ID_GT: ULong = 0x2uL
        const val OPS_ID_GTE: ULong = 0x3uL
        const val OPS_ID_LT: ULong = 0x4uL
        const val OPS_ID_LTE: ULong = 0x5uL
        const val OPS_STAFF_ID_EQ: ULong = 0x8uL
        const val OPS_STAFF_ID_GT: ULong = 0x10uL
        const val OPS_STAFF_ID_GTE: ULong = 0x18uL
        const val OPS_STAFF_ID_LT: ULong = 0x20uL
        const val OPS_STAFF_ID_LTE: ULong = 0x28uL
        const val OPS_AVAILABILITY_EQ: ULong = 0x40uL
        const val OPS_AVAILABILITY_GT: ULong = 0x80uL
        const val OPS_AVAILABILITY_GTE: ULong = 0xC0uL
        const val OPS_AVAILABILITY_LT: ULong = 0x100uL
        const val OPS_AVAILABILITY_LTE: ULong = 0x140uL
        const val OPS_IS_ON_EQ: ULong = 0x200uL
        const val OPS_IS_ON_GT: ULong = 0x400uL
        const val OPS_IS_ON_GTE: ULong = 0x600uL
        const val OPS_IS_ON_LT: ULong = 0x800uL
        const val OPS_IS_ON_LTE: ULong = 0xA00uL
        const val OPS_REASON_EQ: ULong = 0x1000uL
        const val OPS_REASON_STARTS_WITH: ULong = 0x6000uL
        const val OPS_REASON_CONTAINS: ULong = 0x7000uL
    }
    suspend fun listHoliday(
        id: Long = 0,
        staffId: Long = 0,
        availability: UByte = 0u,
        isOn: UByte = 0u,
        reason: String = "",
        ops: ULong = 0uL,
    ): CareListHolidayRef
    suspend fun createListHoliday(
        staffId: Long,
        availability: UByte,
        isOn: UByte,
        reason: String,
    ): CareListHolidayRef
    suspend fun updateListHoliday(
        id: Long,
        staffId: Long,
        availability: UByte,
        isOn: UByte,
        reason: String,
    )
    suspend fun patchListHolidayStaffId(
        id: Long,
        staffId: Long,
    )
    suspend fun patchListHolidayAvailability(
        id: Long,
        availability: UByte,
    )
    suspend fun patchListHolidayIsOn(
        id: Long,
        isOn: UByte,
    )
    suspend fun patchListHolidayReason(
        id: Long,
        reason: String,
    )
    object ListSlot {
        const val OPS_ID_EQ: ULong = 0x1uL
        const val OPS_ID_GT: ULong = 0x2uL
        const val OPS_ID_GTE: ULong = 0x3uL
        const val OPS_ID_LT: ULong = 0x4uL
        const val OPS_ID_LTE: ULong = 0x5uL
        const val OPS_USER_ID_EQ: ULong = 0x8uL
        const val OPS_USER_ID_GT: ULong = 0x10uL
        const val OPS_USER_ID_GTE: ULong = 0x18uL
        const val OPS_USER_ID_LT: ULong = 0x20uL
        const val OPS_USER_ID_LTE: ULong = 0x28uL
        const val OPS_START_TIME_EQ: ULong = 0x40uL
        const val OPS_START_TIME_GT: ULong = 0x80uL
        const val OPS_START_TIME_GTE: ULong = 0xC0uL
        const val OPS_START_TIME_LT: ULong = 0x100uL
        const val OPS_START_TIME_LTE: ULong = 0x140uL
        const val OPS_END_TIME_EQ: ULong = 0x200uL
        const val OPS_END_TIME_GT: ULong = 0x400uL
        const val OPS_END_TIME_GTE: ULong = 0x600uL
        const val OPS_END_TIME_LT: ULong = 0x800uL
        const val OPS_END_TIME_LTE: ULong = 0xA00uL
        const val OPS_DURATION_MINS_EQ: ULong = 0x1000uL
        const val OPS_DURATION_MINS_GT: ULong = 0x2000uL
        const val OPS_DURATION_MINS_GTE: ULong = 0x3000uL
        const val OPS_DURATION_MINS_LT: ULong = 0x4000uL
        const val OPS_DURATION_MINS_LTE: ULong = 0x5000uL
        const val OPS_EARLIEST_START_EQ: ULong = 0x8000uL
        const val OPS_EARLIEST_START_GT: ULong = 0x10000uL
        const val OPS_EARLIEST_START_GTE: ULong = 0x18000uL
        const val OPS_EARLIEST_START_LT: ULong = 0x20000uL
        const val OPS_EARLIEST_START_LTE: ULong = 0x28000uL
        const val OPS_LATEST_START_EQ: ULong = 0x40000uL
        const val OPS_LATEST_START_GT: ULong = 0x80000uL
        const val OPS_LATEST_START_GTE: ULong = 0xC0000uL
        const val OPS_LATEST_START_LT: ULong = 0x100000uL
        const val OPS_LATEST_START_LTE: ULong = 0x140000uL
        const val OPS_IDEAL_START_EQ: ULong = 0x200000uL
        const val OPS_IDEAL_START_GT: ULong = 0x400000uL
        const val OPS_IDEAL_START_GTE: ULong = 0x600000uL
        const val OPS_IDEAL_START_LT: ULong = 0x800000uL
        const val OPS_IDEAL_START_LTE: ULong = 0xA00000uL
        const val OPS_PERMISSIONED_FROM_EQ: ULong = 0x1000000uL
        const val OPS_PERMISSIONED_FROM_GT: ULong = 0x2000000uL
        const val OPS_PERMISSIONED_FROM_GTE: ULong = 0x3000000uL
        const val OPS_PERMISSIONED_FROM_LT: ULong = 0x4000000uL
        const val OPS_PERMISSIONED_FROM_LTE: ULong = 0x5000000uL
        const val OPS_PERMISSIONED_TO_EQ: ULong = 0x8000000uL
        const val OPS_PERMISSIONED_TO_GT: ULong = 0x10000000uL
        const val OPS_PERMISSIONED_TO_GTE: ULong = 0x18000000uL
        const val OPS_PERMISSIONED_TO_LT: ULong = 0x20000000uL
        const val OPS_PERMISSIONED_TO_LTE: ULong = 0x28000000uL
        const val OPS_WEIGHT_EQ: ULong = 0x40000000uL
        const val OPS_WEIGHT_GT: ULong = 0x80000000uL
        const val OPS_WEIGHT_GTE: ULong = 0xC0000000uL
        const val OPS_WEIGHT_LT: ULong = 0x100000000uL
        const val OPS_WEIGHT_LTE: ULong = 0x140000000uL
        const val OPS_MAX_LATE_MINS_EQ: ULong = 0x200000000uL
        const val OPS_MAX_LATE_MINS_GT: ULong = 0x400000000uL
        const val OPS_MAX_LATE_MINS_GTE: ULong = 0x600000000uL
        const val OPS_MAX_LATE_MINS_LT: ULong = 0x800000000uL
        const val OPS_MAX_LATE_MINS_LTE: ULong = 0xA00000000uL
        const val OPS_MAX_EARLY_LEAVE_MIN_EQ: ULong = 0x1000000000uL
        const val OPS_MAX_EARLY_LEAVE_MIN_GT: ULong = 0x2000000000uL
        const val OPS_MAX_EARLY_LEAVE_MIN_GTE: ULong = 0x3000000000uL
        const val OPS_MAX_EARLY_LEAVE_MIN_LT: ULong = 0x4000000000uL
        const val OPS_MAX_EARLY_LEAVE_MIN_LTE: ULong = 0x5000000000uL
        const val OPS_STAFFS_EARLY_LEAVE_COUNT_EQ: ULong = 0x8000000000uL
        const val OPS_STAFFS_EARLY_LEAVE_COUNT_GT: ULong = 0x10000000000uL
        const val OPS_STAFFS_EARLY_LEAVE_COUNT_GTE: ULong = 0x18000000000uL
        const val OPS_STAFFS_EARLY_LEAVE_COUNT_LT: ULong = 0x20000000000uL
        const val OPS_STAFFS_EARLY_LEAVE_COUNT_LTE: ULong = 0x28000000000uL
        const val OPS_STAFFS_REQUIRED_EQ: ULong = 0x40000000000uL
        const val OPS_STAFFS_REQUIRED_GT: ULong = 0x80000000000uL
        const val OPS_STAFFS_REQUIRED_GTE: ULong = 0xC0000000000uL
        const val OPS_STAFFS_REQUIRED_LT: ULong = 0x100000000000uL
        const val OPS_STAFFS_REQUIRED_LTE: ULong = 0x140000000000uL
        const val OPS_AVAILABILITY_EQ: ULong = 0x200000000000uL
        const val OPS_AVAILABILITY_GT: ULong = 0x400000000000uL
        const val OPS_AVAILABILITY_GTE: ULong = 0x600000000000uL
        const val OPS_AVAILABILITY_LT: ULong = 0x800000000000uL
        const val OPS_AVAILABILITY_LTE: ULong = 0xA00000000000uL
        const val OPS_SLOT_TYPE_EQ: ULong = 0x1000000000000uL
        const val OPS_SLOT_TYPE_GT: ULong = 0x2000000000000uL
        const val OPS_SLOT_TYPE_GTE: ULong = 0x3000000000000uL
        const val OPS_SLOT_TYPE_LT: ULong = 0x4000000000000uL
        const val OPS_SLOT_TYPE_LTE: ULong = 0x5000000000000uL
        const val OPS_GENDER_EQ: ULong = 0x8000000000000uL
        const val OPS_GENDER_GT: ULong = 0x10000000000000uL
        const val OPS_GENDER_GTE: ULong = 0x18000000000000uL
        const val OPS_GENDER_LT: ULong = 0x20000000000000uL
        const val OPS_GENDER_LTE: ULong = 0x28000000000000uL
    }
    suspend fun listSlot(
        id: Long = 0,
        userId: Long = 0,
        startTime: UShort = 0u,
        endTime: UShort = 0u,
        durationMins: UShort = 0u,
        earliestStart: UShort = 0u,
        latestStart: UShort = 0u,
        idealStart: UShort = 0u,
        permissionedFrom: UShort = 0u,
        permissionedTo: UShort = 0u,
        weight: UByte = 0u,
        maxLateMins: UByte = 0u,
        maxEarlyLeaveMin: UByte = 0u,
        staffsEarlyLeaveCount: UByte = 0u,
        staffsRequired: UByte = 0u,
        availability: UByte = 0u,
        slotType: UByte = 0u,
        gender: UByte = 0u,
        ops: ULong = 0uL,
    ): CareListSlotRef
    suspend fun createListSlot(
        userId: Long,
        startTime: UShort,
        endTime: UShort,
        durationMins: UShort,
        earliestStart: UShort,
        latestStart: UShort,
        idealStart: UShort,
        permissionedFrom: UShort,
        permissionedTo: UShort,
        weight: UByte,
        maxLateMins: UByte,
        maxEarlyLeaveMin: UByte,
        staffsEarlyLeaveCount: UByte,
        staffsRequired: UByte,
        availability: UByte,
        slotType: UByte,
        gender: UByte,
    ): CareListSlotRef
    suspend fun updateListSlot(
        id: Long,
        userId: Long,
        startTime: UShort,
        endTime: UShort,
        durationMins: UShort,
        earliestStart: UShort,
        latestStart: UShort,
        idealStart: UShort,
        permissionedFrom: UShort,
        permissionedTo: UShort,
        weight: UByte,
        maxLateMins: UByte,
        maxEarlyLeaveMin: UByte,
        staffsEarlyLeaveCount: UByte,
        staffsRequired: UByte,
        availability: UByte,
        slotType: UByte,
        gender: UByte,
    )
    suspend fun patchListSlotUserId(
        id: Long,
        userId: Long,
    )
    suspend fun patchListSlotStartTime(
        id: Long,
        startTime: UShort,
    )
    suspend fun patchListSlotEndTime(
        id: Long,
        endTime: UShort,
    )
    suspend fun patchListSlotDurationMins(
        id: Long,
        durationMins: UShort,
    )
    suspend fun patchListSlotEarliestStart(
        id: Long,
        earliestStart: UShort,
    )
    suspend fun patchListSlotLatestStart(
        id: Long,
        latestStart: UShort,
    )
    suspend fun patchListSlotIdealStart(
        id: Long,
        idealStart: UShort,
    )
    suspend fun patchListSlotPermissionedFrom(
        id: Long,
        permissionedFrom: UShort,
    )
    suspend fun patchListSlotPermissionedTo(
        id: Long,
        permissionedTo: UShort,
    )
    suspend fun patchListSlotWeight(
        id: Long,
        weight: UByte,
    )
    suspend fun patchListSlotMaxLateMins(
        id: Long,
        maxLateMins: UByte,
    )
    suspend fun patchListSlotMaxEarlyLeaveMin(
        id: Long,
        maxEarlyLeaveMin: UByte,
    )
    suspend fun patchListSlotStaffsEarlyLeaveCount(
        id: Long,
        staffsEarlyLeaveCount: UByte,
    )
    suspend fun patchListSlotStaffsRequired(
        id: Long,
        staffsRequired: UByte,
    )
    suspend fun patchListSlotAvailability(
        id: Long,
        availability: UByte,
    )
    suspend fun patchListSlotSlotType(
        id: Long,
        slotType: UByte,
    )
    suspend fun patchListSlotGender(
        id: Long,
        gender: UByte,
    )
    object ListWeight {
        const val OPS_ID_EQ: ULong = 0x1uL
        const val OPS_ID_GT: ULong = 0x2uL
        const val OPS_ID_GTE: ULong = 0x3uL
        const val OPS_ID_LT: ULong = 0x4uL
        const val OPS_ID_LTE: ULong = 0x5uL
        const val OPS_WEIGHT_PENALTY_UNCOVERED_HIGH_PRIORITY_MULTIPLIER_EQ: ULong = 0x8uL
        const val OPS_WEIGHT_PENALTY_UNCOVERED_HIGH_PRIORITY_MULTIPLIER_GT: ULong = 0x10uL
        const val OPS_WEIGHT_PENALTY_UNCOVERED_HIGH_PRIORITY_MULTIPLIER_GTE: ULong = 0x18uL
        const val OPS_WEIGHT_PENALTY_UNCOVERED_HIGH_PRIORITY_MULTIPLIER_LT: ULong = 0x20uL
        const val OPS_WEIGHT_PENALTY_UNCOVERED_HIGH_PRIORITY_MULTIPLIER_LTE: ULong = 0x28uL
        const val OPS_WEIGHT_MIN_SAME_CLIENT_GAP_MINS_EQ: ULong = 0x40uL
        const val OPS_WEIGHT_MIN_SAME_CLIENT_GAP_MINS_GT: ULong = 0x80uL
        const val OPS_WEIGHT_MIN_SAME_CLIENT_GAP_MINS_GTE: ULong = 0xC0uL
        const val OPS_WEIGHT_MIN_SAME_CLIENT_GAP_MINS_LT: ULong = 0x100uL
        const val OPS_WEIGHT_MIN_SAME_CLIENT_GAP_MINS_LTE: ULong = 0x140uL
        const val OPS_WEIGHT_PENALTY_NON_PREFERRED_WORKER_EQ: ULong = 0x200uL
        const val OPS_WEIGHT_PENALTY_NON_PREFERRED_WORKER_GT: ULong = 0x400uL
        const val OPS_WEIGHT_PENALTY_NON_PREFERRED_WORKER_GTE: ULong = 0x600uL
        const val OPS_WEIGHT_PENALTY_NON_PREFERRED_WORKER_LT: ULong = 0x800uL
        const val OPS_WEIGHT_PENALTY_NON_PREFERRED_WORKER_LTE: ULong = 0xA00uL
        const val OPS_WEIGHT_PENALTY_PARTIAL_DOUBLE_UP_EQ: ULong = 0x1000uL
        const val OPS_WEIGHT_PENALTY_PARTIAL_DOUBLE_UP_GT: ULong = 0x2000uL
        const val OPS_WEIGHT_PENALTY_PARTIAL_DOUBLE_UP_GTE: ULong = 0x3000uL
        const val OPS_WEIGHT_PENALTY_PARTIAL_DOUBLE_UP_LT: ULong = 0x4000uL
        const val OPS_WEIGHT_PENALTY_PARTIAL_DOUBLE_UP_LTE: ULong = 0x5000uL
        const val OPS_WEIGHT_PENALTY_PER_MINUTE_EARLY_LEAVE_EQ: ULong = 0x8000uL
        const val OPS_WEIGHT_PENALTY_PER_MINUTE_EARLY_LEAVE_GT: ULong = 0x10000uL
        const val OPS_WEIGHT_PENALTY_PER_MINUTE_EARLY_LEAVE_GTE: ULong = 0x18000uL
        const val OPS_WEIGHT_PENALTY_PER_MINUTE_EARLY_LEAVE_LT: ULong = 0x20000uL
        const val OPS_WEIGHT_PENALTY_PER_MINUTE_EARLY_LEAVE_LTE: ULong = 0x28000uL
        const val OPS_WEIGHT_PENALTY_PER_MINUTE_LATE_EQ: ULong = 0x40000uL
        const val OPS_WEIGHT_PENALTY_PER_MINUTE_LATE_GT: ULong = 0x80000uL
        const val OPS_WEIGHT_PENALTY_PER_MINUTE_LATE_GTE: ULong = 0xC0000uL
        const val OPS_WEIGHT_PENALTY_PER_MINUTE_LATE_LT: ULong = 0x100000uL
        const val OPS_WEIGHT_PENALTY_PER_MINUTE_LATE_LTE: ULong = 0x140000uL
        const val OPS_WEIGHT_PENALTY_PER_MINUTE_PERMISSIONED_STRETCH_EQ: ULong = 0x200000uL
        const val OPS_WEIGHT_PENALTY_PER_MINUTE_PERMISSIONED_STRETCH_GT: ULong = 0x400000uL
        const val OPS_WEIGHT_PENALTY_PER_MINUTE_PERMISSIONED_STRETCH_GTE: ULong = 0x600000uL
        const val OPS_WEIGHT_PENALTY_PER_MINUTE_PERMISSIONED_STRETCH_LT: ULong = 0x800000uL
        const val OPS_WEIGHT_PENALTY_PER_MINUTE_PERMISSIONED_STRETCH_LTE: ULong = 0xA00000uL
        const val OPS_WEIGHT_PENALTY_PER_MINUTE_START_MOVED_EQ: ULong = 0x1000000uL
        const val OPS_WEIGHT_PENALTY_PER_MINUTE_START_MOVED_GT: ULong = 0x2000000uL
        const val OPS_WEIGHT_PENALTY_PER_MINUTE_START_MOVED_GTE: ULong = 0x3000000uL
        const val OPS_WEIGHT_PENALTY_PER_MINUTE_START_MOVED_LT: ULong = 0x4000000uL
        const val OPS_WEIGHT_PENALTY_PER_MINUTE_START_MOVED_LTE: ULong = 0x5000000uL
        const val OPS_WEIGHT_PENALTY_PER_MINUTE_TRAVEL_EQ: ULong = 0x8000000uL
        const val OPS_WEIGHT_PENALTY_PER_MINUTE_TRAVEL_GT: ULong = 0x10000000uL
        const val OPS_WEIGHT_PENALTY_PER_MINUTE_TRAVEL_GTE: ULong = 0x18000000uL
        const val OPS_WEIGHT_PENALTY_PER_MINUTE_TRAVEL_LT: ULong = 0x20000000uL
        const val OPS_WEIGHT_PENALTY_PER_MINUTE_TRAVEL_LTE: ULong = 0x28000000uL
        const val OPS_WEIGHT_PENALTY_PER_TAXI_JOURNEY_EQ: ULong = 0x40000000uL
        const val OPS_WEIGHT_PENALTY_PER_TAXI_JOURNEY_GT: ULong = 0x80000000uL
        const val OPS_WEIGHT_PENALTY_PER_TAXI_JOURNEY_GTE: ULong = 0xC0000000uL
        const val OPS_WEIGHT_PENALTY_PER_TAXI_JOURNEY_LT: ULong = 0x100000000uL
        const val OPS_WEIGHT_PENALTY_PER_TAXI_JOURNEY_LTE: ULong = 0x140000000uL
        const val OPS_WEIGHT_PENALTY_UNCOVERED_VISIT_EQ: ULong = 0x200000000uL
        const val OPS_WEIGHT_PENALTY_UNCOVERED_VISIT_GT: ULong = 0x400000000uL
        const val OPS_WEIGHT_PENALTY_UNCOVERED_VISIT_GTE: ULong = 0x600000000uL
        const val OPS_WEIGHT_PENALTY_UNCOVERED_VISIT_LT: ULong = 0x800000000uL
        const val OPS_WEIGHT_PENALTY_UNCOVERED_VISIT_LTE: ULong = 0xA00000000uL
    }
    suspend fun listWeight(
        id: Long = 0,
        weightPenaltyUncoveredHighPriorityMultiplier: Double = 0.0,
        weightMinSameClientGapMins: Int = 0,
        weightPenaltyNonPreferredWorker: Int = 0,
        weightPenaltyPartialDoubleUp: Int = 0,
        weightPenaltyPerMinuteEarlyLeave: Int = 0,
        weightPenaltyPerMinuteLate: Int = 0,
        weightPenaltyPerMinutePermissionedStretch: Int = 0,
        weightPenaltyPerMinuteStartMoved: Int = 0,
        weightPenaltyPerMinuteTravel: Int = 0,
        weightPenaltyPerTaxiJourney: Int = 0,
        weightPenaltyUncoveredVisit: Int = 0,
        ops: ULong = 0uL,
    ): CareListWeightRef
    suspend fun createListWeight(
        weightPenaltyUncoveredHighPriorityMultiplier: Double,
        weightMinSameClientGapMins: Int,
        weightPenaltyNonPreferredWorker: Int,
        weightPenaltyPartialDoubleUp: Int,
        weightPenaltyPerMinuteEarlyLeave: Int,
        weightPenaltyPerMinuteLate: Int,
        weightPenaltyPerMinutePermissionedStretch: Int,
        weightPenaltyPerMinuteStartMoved: Int,
        weightPenaltyPerMinuteTravel: Int,
        weightPenaltyPerTaxiJourney: Int,
        weightPenaltyUncoveredVisit: Int,
    ): CareListWeightRef
    suspend fun updateListWeight(
        id: Long,
        weightPenaltyUncoveredHighPriorityMultiplier: Double,
        weightMinSameClientGapMins: Int,
        weightPenaltyNonPreferredWorker: Int,
        weightPenaltyPartialDoubleUp: Int,
        weightPenaltyPerMinuteEarlyLeave: Int,
        weightPenaltyPerMinuteLate: Int,
        weightPenaltyPerMinutePermissionedStretch: Int,
        weightPenaltyPerMinuteStartMoved: Int,
        weightPenaltyPerMinuteTravel: Int,
        weightPenaltyPerTaxiJourney: Int,
        weightPenaltyUncoveredVisit: Int,
    )
    suspend fun patchListWeightWeightPenaltyUncoveredHighPriorityMultiplier(
        id: Long,
        weightPenaltyUncoveredHighPriorityMultiplier: Double,
    )
    suspend fun patchListWeightWeightMinSameClientGapMins(
        id: Long,
        weightMinSameClientGapMins: Int,
    )
    suspend fun patchListWeightWeightPenaltyNonPreferredWorker(
        id: Long,
        weightPenaltyNonPreferredWorker: Int,
    )
    suspend fun patchListWeightWeightPenaltyPartialDoubleUp(
        id: Long,
        weightPenaltyPartialDoubleUp: Int,
    )
    suspend fun patchListWeightWeightPenaltyPerMinuteEarlyLeave(
        id: Long,
        weightPenaltyPerMinuteEarlyLeave: Int,
    )
    suspend fun patchListWeightWeightPenaltyPerMinuteLate(
        id: Long,
        weightPenaltyPerMinuteLate: Int,
    )
    suspend fun patchListWeightWeightPenaltyPerMinutePermissionedStretch(
        id: Long,
        weightPenaltyPerMinutePermissionedStretch: Int,
    )
    suspend fun patchListWeightWeightPenaltyPerMinuteStartMoved(
        id: Long,
        weightPenaltyPerMinuteStartMoved: Int,
    )
    suspend fun patchListWeightWeightPenaltyPerMinuteTravel(
        id: Long,
        weightPenaltyPerMinuteTravel: Int,
    )
    suspend fun patchListWeightWeightPenaltyPerTaxiJourney(
        id: Long,
        weightPenaltyPerTaxiJourney: Int,
    )
    suspend fun patchListWeightWeightPenaltyUncoveredVisit(
        id: Long,
        weightPenaltyUncoveredVisit: Int,
    )
    object ListShift {
        const val OPS_ID_EQ: ULong = 0x1uL
        const val OPS_ID_GT: ULong = 0x2uL
        const val OPS_ID_GTE: ULong = 0x3uL
        const val OPS_ID_LT: ULong = 0x4uL
        const val OPS_ID_LTE: ULong = 0x5uL
        const val OPS_ROTA_ID_EQ: ULong = 0x8uL
        const val OPS_ROTA_ID_GT: ULong = 0x10uL
        const val OPS_ROTA_ID_GTE: ULong = 0x18uL
        const val OPS_ROTA_ID_LT: ULong = 0x20uL
        const val OPS_ROTA_ID_LTE: ULong = 0x28uL
        const val OPS_STAFF_ID_EQ: ULong = 0x40uL
        const val OPS_STAFF_ID_GT: ULong = 0x80uL
        const val OPS_STAFF_ID_GTE: ULong = 0xC0uL
        const val OPS_STAFF_ID_LT: ULong = 0x100uL
        const val OPS_STAFF_ID_LTE: ULong = 0x140uL
        const val OPS_SLOT_ID_EQ: ULong = 0x200uL
        const val OPS_SLOT_ID_GT: ULong = 0x400uL
        const val OPS_SLOT_ID_GTE: ULong = 0x600uL
        const val OPS_SLOT_ID_LT: ULong = 0x800uL
        const val OPS_SLOT_ID_LTE: ULong = 0xA00uL
        const val OPS_START_TIME_EQ: ULong = 0x1000uL
        const val OPS_START_TIME_GT: ULong = 0x2000uL
        const val OPS_START_TIME_GTE: ULong = 0x3000uL
        const val OPS_START_TIME_LT: ULong = 0x4000uL
        const val OPS_START_TIME_LTE: ULong = 0x5000uL
        const val OPS_END_TIME_EQ: ULong = 0x8000uL
        const val OPS_END_TIME_GT: ULong = 0x10000uL
        const val OPS_END_TIME_GTE: ULong = 0x18000uL
        const val OPS_END_TIME_LT: ULong = 0x20000uL
        const val OPS_END_TIME_LTE: ULong = 0x28000uL
        const val OPS_STATUS_EQ: ULong = 0x40000uL
        const val OPS_STATUS_GT: ULong = 0x80000uL
        const val OPS_STATUS_GTE: ULong = 0xC0000uL
        const val OPS_STATUS_LT: ULong = 0x100000uL
        const val OPS_STATUS_LTE: ULong = 0x140000uL
    }
    suspend fun listShift(
        id: Long = 0,
        rotaId: Long = 0,
        staffId: Long = 0,
        slotId: Long = 0,
        startTime: UInt = 0u,
        endTime: UInt = 0u,
        status: UByte = 0u,
        ops: ULong = 0uL,
    ): CareListShiftRef
    suspend fun createListShift(
        rotaId: Long,
        staffId: Long,
        slotId: Long,
        startTime: UInt,
        endTime: UInt,
        status: UByte,
    ): CareListShiftRef
    suspend fun updateListShift(
        id: Long,
        rotaId: Long,
        staffId: Long,
        slotId: Long,
        startTime: UInt,
        endTime: UInt,
        status: UByte,
    )
    suspend fun patchListShiftRotaId(
        id: Long,
        rotaId: Long,
    )
    suspend fun patchListShiftStaffId(
        id: Long,
        staffId: Long,
    )
    suspend fun patchListShiftSlotId(
        id: Long,
        slotId: Long,
    )
    suspend fun patchListShiftStartTime(
        id: Long,
        startTime: UInt,
    )
    suspend fun patchListShiftEndTime(
        id: Long,
        endTime: UInt,
    )
    suspend fun patchListShiftStatus(
        id: Long,
        status: UByte,
    )
    object ListTravel {
        const val OPS_ID_EQ: ULong = 0x1uL
        const val OPS_ID_GT: ULong = 0x2uL
        const val OPS_ID_GTE: ULong = 0x3uL
        const val OPS_ID_LT: ULong = 0x4uL
        const val OPS_ID_LTE: ULong = 0x5uL
        const val OPS_FROM_USER_ID_EQ: ULong = 0x8uL
        const val OPS_FROM_USER_ID_GT: ULong = 0x10uL
        const val OPS_FROM_USER_ID_GTE: ULong = 0x18uL
        const val OPS_FROM_USER_ID_LT: ULong = 0x20uL
        const val OPS_FROM_USER_ID_LTE: ULong = 0x28uL
        const val OPS_TO_USER_ID_EQ: ULong = 0x40uL
        const val OPS_TO_USER_ID_GT: ULong = 0x80uL
        const val OPS_TO_USER_ID_GTE: ULong = 0xC0uL
        const val OPS_TO_USER_ID_LT: ULong = 0x100uL
        const val OPS_TO_USER_ID_LTE: ULong = 0x140uL
        const val OPS_CAR_EQ: ULong = 0x200uL
        const val OPS_CAR_GT: ULong = 0x400uL
        const val OPS_CAR_GTE: ULong = 0x600uL
        const val OPS_CAR_LT: ULong = 0x800uL
        const val OPS_CAR_LTE: ULong = 0xA00uL
        const val OPS_BIKE_EQ: ULong = 0x1000uL
        const val OPS_BIKE_GT: ULong = 0x2000uL
        const val OPS_BIKE_GTE: ULong = 0x3000uL
        const val OPS_BIKE_LT: ULong = 0x4000uL
        const val OPS_BIKE_LTE: ULong = 0x5000uL
        const val OPS_WALK_EQ: ULong = 0x8000uL
        const val OPS_WALK_GT: ULong = 0x10000uL
        const val OPS_WALK_GTE: ULong = 0x18000uL
        const val OPS_WALK_LT: ULong = 0x20000uL
        const val OPS_WALK_LTE: ULong = 0x28000uL
        const val OPS_TRANSIT_EQ: ULong = 0x40000uL
        const val OPS_TRANSIT_GT: ULong = 0x80000uL
        const val OPS_TRANSIT_GTE: ULong = 0xC0000uL
        const val OPS_TRANSIT_LT: ULong = 0x100000uL
        const val OPS_TRANSIT_LTE: ULong = 0x140000uL
    }
    suspend fun listTravel(
        id: Long = 0,
        fromUserId: Long = 0,
        toUserId: Long = 0,
        car: UByte = 0u,
        bike: UByte = 0u,
        walk: UByte = 0u,
        transit: UByte = 0u,
        ops: ULong = 0uL,
    ): CareListTravelRef
    suspend fun createListTravel(
        fromUserId: Long,
        toUserId: Long,
        car: UByte,
        bike: UByte,
        walk: UByte,
        transit: UByte,
    ): CareListTravelRef
    suspend fun updateListTravel(
        id: Long,
        fromUserId: Long,
        toUserId: Long,
        car: UByte,
        bike: UByte,
        walk: UByte,
        transit: UByte,
    )
    suspend fun patchListTravelFromUserId(
        id: Long,
        fromUserId: Long,
    )
    suspend fun patchListTravelToUserId(
        id: Long,
        toUserId: Long,
    )
    suspend fun patchListTravelCar(
        id: Long,
        car: UByte,
    )
    suspend fun patchListTravelBike(
        id: Long,
        bike: UByte,
    )
    suspend fun patchListTravelWalk(
        id: Long,
        walk: UByte,
    )
    suspend fun patchListTravelTransit(
        id: Long,
        transit: UByte,
    )
    suspend fun solveRota(
        id: Long,
        availability: ULong,
    ): CareListShiftRef
    suspend fun listNearbyShift(
        id: Long,
        min: UInt,
        max: UInt,
        postcode: String,
    ): String
}

fun createRealCareService(kv: KvService, http: HttpService): CareService = RealCareService(kv, http)

class RealCareService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealCareService"),
    private val url: String = "${kv.apiUrl}/api/care",
) : CareService {

    override suspend fun listDoc(
        id: Long,
        userId: Long,
        bId: Long,
        docType: UByte,
        ops: ULong,
    ): CareListDocRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeLongLe(16, userId)
        filter.writeLongLe(24, bId)
        filter[32] = docType.toByte()
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-doc") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listDoc] ${response.status}" }
            error("[listDoc] ${response.status}")
        }
        return CareListDocRef(response.readRawBytes())
    }

    override suspend fun createListDoc(
        userId: Long,
        bId: Long,
        docType: UByte,
    ): CareListDocRef {
        val body = ByteArray(64)
        body.writeLongLe(16, userId)
        body.writeLongLe(24, bId)
        body[32] = docType.toByte()
        val response = http.client.post("$url/list-doc") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListDoc] ${response.status}" }
            error("[createListDoc] ${response.status}")
        }
        return CareListDocRef(response.readRawBytes())
    }

    override suspend fun updateListDoc(
        id: Long,
        userId: Long,
        bId: Long,
        docType: UByte,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeLongLe(16, userId)
        body.writeLongLe(24, bId)
        body[32] = docType.toByte()
        val response = http.client.put("$url/list-doc") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListDoc] ${response.status}" }
            error("[updateListDoc] ${response.status}")
        }
    }

    override suspend fun patchListDocUserId(
        id: Long,
        userId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, userId)
        val response = http.client.patch("$url/list-doc/user-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListDocUserId] ${response.status}" }
            error("[patchListDocUserId] ${response.status}")
        }
    }

    override suspend fun patchListDocBId(
        id: Long,
        bId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, bId)
        val response = http.client.patch("$url/list-doc/b-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListDocBId] ${response.status}" }
            error("[patchListDocBId] ${response.status}")
        }
    }

    override suspend fun patchListDocDocType(
        id: Long,
        docType: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = docType.toByte()
        val response = http.client.patch("$url/list-doc/doc-type") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListDocDocType] ${response.status}" }
            error("[patchListDocDocType] ${response.status}")
        }
    }

    override suspend fun listRota(
        id: Long,
        userId: Long,
        timestamp: ULong,
        ops: ULong,
    ): CareListRotaRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeLongLe(16, userId)
        filter.writeLongLe(24, timestamp.toLong())
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-rota") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listRota] ${response.status}" }
            error("[listRota] ${response.status}")
        }
        return CareListRotaRef(response.readRawBytes())
    }

    override suspend fun createListRota(
        userId: Long,
        timestamp: ULong,
    ): CareListRotaRef {
        val body = ByteArray(64)
        body.writeLongLe(16, userId)
        body.writeLongLe(24, timestamp.toLong())
        val response = http.client.post("$url/list-rota") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListRota] ${response.status}" }
            error("[createListRota] ${response.status}")
        }
        return CareListRotaRef(response.readRawBytes())
    }

    override suspend fun updateListRota(
        id: Long,
        userId: Long,
        timestamp: ULong,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeLongLe(16, userId)
        body.writeLongLe(24, timestamp.toLong())
        val response = http.client.put("$url/list-rota") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListRota] ${response.status}" }
            error("[updateListRota] ${response.status}")
        }
    }

    override suspend fun patchListRotaUserId(
        id: Long,
        userId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, userId)
        val response = http.client.patch("$url/list-rota/user-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListRotaUserId] ${response.status}" }
            error("[patchListRotaUserId] ${response.status}")
        }
    }

    override suspend fun patchListRotaTimestamp(
        id: Long,
        timestamp: ULong,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, timestamp.toLong())
        val response = http.client.patch("$url/list-rota/timestamp") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListRotaTimestamp] ${response.status}" }
            error("[patchListRotaTimestamp] ${response.status}")
        }
    }

    override suspend fun listWhitelist(
        id: Long,
        staffId: Long,
        bId: Long,
        bKind: UByte,
        ops: ULong,
    ): CareListWhitelistRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeLongLe(16, staffId)
        filter.writeLongLe(24, bId)
        filter[32] = bKind.toByte()
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-whitelist") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listWhitelist] ${response.status}" }
            error("[listWhitelist] ${response.status}")
        }
        return CareListWhitelistRef(response.readRawBytes())
    }

    override suspend fun createListWhitelist(
        staffId: Long,
        bId: Long,
        bKind: UByte,
    ): CareListWhitelistRef {
        val body = ByteArray(64)
        body.writeLongLe(16, staffId)
        body.writeLongLe(24, bId)
        body[32] = bKind.toByte()
        val response = http.client.post("$url/list-whitelist") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListWhitelist] ${response.status}" }
            error("[createListWhitelist] ${response.status}")
        }
        return CareListWhitelistRef(response.readRawBytes())
    }

    override suspend fun updateListWhitelist(
        id: Long,
        staffId: Long,
        bId: Long,
        bKind: UByte,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeLongLe(16, staffId)
        body.writeLongLe(24, bId)
        body[32] = bKind.toByte()
        val response = http.client.put("$url/list-whitelist") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListWhitelist] ${response.status}" }
            error("[updateListWhitelist] ${response.status}")
        }
    }

    override suspend fun patchListWhitelistStaffId(
        id: Long,
        staffId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, staffId)
        val response = http.client.patch("$url/list-whitelist/staff-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListWhitelistStaffId] ${response.status}" }
            error("[patchListWhitelistStaffId] ${response.status}")
        }
    }

    override suspend fun patchListWhitelistBId(
        id: Long,
        bId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, bId)
        val response = http.client.patch("$url/list-whitelist/b-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListWhitelistBId] ${response.status}" }
            error("[patchListWhitelistBId] ${response.status}")
        }
    }

    override suspend fun patchListWhitelistBKind(
        id: Long,
        bKind: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = bKind.toByte()
        val response = http.client.patch("$url/list-whitelist/b-kind") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListWhitelistBKind] ${response.status}" }
            error("[patchListWhitelistBKind] ${response.status}")
        }
    }

    override suspend fun listHoliday(
        id: Long,
        staffId: Long,
        availability: UByte,
        isOn: UByte,
        reason: String,
        ops: ULong,
    ): CareListHolidayRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeLongLe(16, staffId)
        filter[24] = availability.toByte()
        filter[25] = isOn.toByte()
        filter.writeText(26, 32, reason)
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-holiday") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listHoliday] ${response.status}" }
            error("[listHoliday] ${response.status}")
        }
        return CareListHolidayRef(response.readRawBytes())
    }

    override suspend fun createListHoliday(
        staffId: Long,
        availability: UByte,
        isOn: UByte,
        reason: String,
    ): CareListHolidayRef {
        val body = ByteArray(64)
        body.writeLongLe(16, staffId)
        body[24] = availability.toByte()
        body[25] = isOn.toByte()
        body.writeText(26, 32, reason)
        val response = http.client.post("$url/list-holiday") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListHoliday] ${response.status}" }
            error("[createListHoliday] ${response.status}")
        }
        return CareListHolidayRef(response.readRawBytes())
    }

    override suspend fun updateListHoliday(
        id: Long,
        staffId: Long,
        availability: UByte,
        isOn: UByte,
        reason: String,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeLongLe(16, staffId)
        body[24] = availability.toByte()
        body[25] = isOn.toByte()
        body.writeText(26, 32, reason)
        val response = http.client.put("$url/list-holiday") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListHoliday] ${response.status}" }
            error("[updateListHoliday] ${response.status}")
        }
    }

    override suspend fun patchListHolidayStaffId(
        id: Long,
        staffId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, staffId)
        val response = http.client.patch("$url/list-holiday/staff-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListHolidayStaffId] ${response.status}" }
            error("[patchListHolidayStaffId] ${response.status}")
        }
    }

    override suspend fun patchListHolidayAvailability(
        id: Long,
        availability: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = availability.toByte()
        val response = http.client.patch("$url/list-holiday/availability") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListHolidayAvailability] ${response.status}" }
            error("[patchListHolidayAvailability] ${response.status}")
        }
    }

    override suspend fun patchListHolidayIsOn(
        id: Long,
        isOn: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = isOn.toByte()
        val response = http.client.patch("$url/list-holiday/is-on") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListHolidayIsOn] ${response.status}" }
            error("[patchListHolidayIsOn] ${response.status}")
        }
    }

    override suspend fun patchListHolidayReason(
        id: Long,
        reason: String,
    ) {
        val body = ByteArray(40)
        body.writeLongLe(0, id)
        body.writeText(8, 32, reason)
        val response = http.client.patch("$url/list-holiday/reason") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListHolidayReason] ${response.status}" }
            error("[patchListHolidayReason] ${response.status}")
        }
    }

    override suspend fun listSlot(
        id: Long,
        userId: Long,
        startTime: UShort,
        endTime: UShort,
        durationMins: UShort,
        earliestStart: UShort,
        latestStart: UShort,
        idealStart: UShort,
        permissionedFrom: UShort,
        permissionedTo: UShort,
        weight: UByte,
        maxLateMins: UByte,
        maxEarlyLeaveMin: UByte,
        staffsEarlyLeaveCount: UByte,
        staffsRequired: UByte,
        availability: UByte,
        slotType: UByte,
        gender: UByte,
        ops: ULong,
    ): CareListSlotRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeLongLe(16, userId)
        filter.writeShortLe(24, startTime.toShort())
        filter.writeShortLe(26, endTime.toShort())
        filter.writeShortLe(28, durationMins.toShort())
        filter.writeShortLe(30, earliestStart.toShort())
        filter.writeShortLe(32, latestStart.toShort())
        filter.writeShortLe(34, idealStart.toShort())
        filter.writeShortLe(36, permissionedFrom.toShort())
        filter.writeShortLe(38, permissionedTo.toShort())
        filter[40] = weight.toByte()
        filter[41] = maxLateMins.toByte()
        filter[42] = maxEarlyLeaveMin.toByte()
        filter[43] = staffsEarlyLeaveCount.toByte()
        filter[44] = staffsRequired.toByte()
        filter[45] = availability.toByte()
        filter[46] = slotType.toByte()
        filter[47] = gender.toByte()
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-slot") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listSlot] ${response.status}" }
            error("[listSlot] ${response.status}")
        }
        return CareListSlotRef(response.readRawBytes())
    }

    override suspend fun createListSlot(
        userId: Long,
        startTime: UShort,
        endTime: UShort,
        durationMins: UShort,
        earliestStart: UShort,
        latestStart: UShort,
        idealStart: UShort,
        permissionedFrom: UShort,
        permissionedTo: UShort,
        weight: UByte,
        maxLateMins: UByte,
        maxEarlyLeaveMin: UByte,
        staffsEarlyLeaveCount: UByte,
        staffsRequired: UByte,
        availability: UByte,
        slotType: UByte,
        gender: UByte,
    ): CareListSlotRef {
        val body = ByteArray(64)
        body.writeLongLe(16, userId)
        body.writeShortLe(24, startTime.toShort())
        body.writeShortLe(26, endTime.toShort())
        body.writeShortLe(28, durationMins.toShort())
        body.writeShortLe(30, earliestStart.toShort())
        body.writeShortLe(32, latestStart.toShort())
        body.writeShortLe(34, idealStart.toShort())
        body.writeShortLe(36, permissionedFrom.toShort())
        body.writeShortLe(38, permissionedTo.toShort())
        body[40] = weight.toByte()
        body[41] = maxLateMins.toByte()
        body[42] = maxEarlyLeaveMin.toByte()
        body[43] = staffsEarlyLeaveCount.toByte()
        body[44] = staffsRequired.toByte()
        body[45] = availability.toByte()
        body[46] = slotType.toByte()
        body[47] = gender.toByte()
        val response = http.client.post("$url/list-slot") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListSlot] ${response.status}" }
            error("[createListSlot] ${response.status}")
        }
        return CareListSlotRef(response.readRawBytes())
    }

    override suspend fun updateListSlot(
        id: Long,
        userId: Long,
        startTime: UShort,
        endTime: UShort,
        durationMins: UShort,
        earliestStart: UShort,
        latestStart: UShort,
        idealStart: UShort,
        permissionedFrom: UShort,
        permissionedTo: UShort,
        weight: UByte,
        maxLateMins: UByte,
        maxEarlyLeaveMin: UByte,
        staffsEarlyLeaveCount: UByte,
        staffsRequired: UByte,
        availability: UByte,
        slotType: UByte,
        gender: UByte,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeLongLe(16, userId)
        body.writeShortLe(24, startTime.toShort())
        body.writeShortLe(26, endTime.toShort())
        body.writeShortLe(28, durationMins.toShort())
        body.writeShortLe(30, earliestStart.toShort())
        body.writeShortLe(32, latestStart.toShort())
        body.writeShortLe(34, idealStart.toShort())
        body.writeShortLe(36, permissionedFrom.toShort())
        body.writeShortLe(38, permissionedTo.toShort())
        body[40] = weight.toByte()
        body[41] = maxLateMins.toByte()
        body[42] = maxEarlyLeaveMin.toByte()
        body[43] = staffsEarlyLeaveCount.toByte()
        body[44] = staffsRequired.toByte()
        body[45] = availability.toByte()
        body[46] = slotType.toByte()
        body[47] = gender.toByte()
        val response = http.client.put("$url/list-slot") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListSlot] ${response.status}" }
            error("[updateListSlot] ${response.status}")
        }
    }

    override suspend fun patchListSlotUserId(
        id: Long,
        userId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, userId)
        val response = http.client.patch("$url/list-slot/user-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListSlotUserId] ${response.status}" }
            error("[patchListSlotUserId] ${response.status}")
        }
    }

    override suspend fun patchListSlotStartTime(
        id: Long,
        startTime: UShort,
    ) {
        val body = ByteArray(10)
        body.writeLongLe(0, id)
        body.writeShortLe(8, startTime.toShort())
        val response = http.client.patch("$url/list-slot/start-time") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListSlotStartTime] ${response.status}" }
            error("[patchListSlotStartTime] ${response.status}")
        }
    }

    override suspend fun patchListSlotEndTime(
        id: Long,
        endTime: UShort,
    ) {
        val body = ByteArray(10)
        body.writeLongLe(0, id)
        body.writeShortLe(8, endTime.toShort())
        val response = http.client.patch("$url/list-slot/end-time") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListSlotEndTime] ${response.status}" }
            error("[patchListSlotEndTime] ${response.status}")
        }
    }

    override suspend fun patchListSlotDurationMins(
        id: Long,
        durationMins: UShort,
    ) {
        val body = ByteArray(10)
        body.writeLongLe(0, id)
        body.writeShortLe(8, durationMins.toShort())
        val response = http.client.patch("$url/list-slot/duration-mins") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListSlotDurationMins] ${response.status}" }
            error("[patchListSlotDurationMins] ${response.status}")
        }
    }

    override suspend fun patchListSlotEarliestStart(
        id: Long,
        earliestStart: UShort,
    ) {
        val body = ByteArray(10)
        body.writeLongLe(0, id)
        body.writeShortLe(8, earliestStart.toShort())
        val response = http.client.patch("$url/list-slot/earliest-start") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListSlotEarliestStart] ${response.status}" }
            error("[patchListSlotEarliestStart] ${response.status}")
        }
    }

    override suspend fun patchListSlotLatestStart(
        id: Long,
        latestStart: UShort,
    ) {
        val body = ByteArray(10)
        body.writeLongLe(0, id)
        body.writeShortLe(8, latestStart.toShort())
        val response = http.client.patch("$url/list-slot/latest-start") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListSlotLatestStart] ${response.status}" }
            error("[patchListSlotLatestStart] ${response.status}")
        }
    }

    override suspend fun patchListSlotIdealStart(
        id: Long,
        idealStart: UShort,
    ) {
        val body = ByteArray(10)
        body.writeLongLe(0, id)
        body.writeShortLe(8, idealStart.toShort())
        val response = http.client.patch("$url/list-slot/ideal-start") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListSlotIdealStart] ${response.status}" }
            error("[patchListSlotIdealStart] ${response.status}")
        }
    }

    override suspend fun patchListSlotPermissionedFrom(
        id: Long,
        permissionedFrom: UShort,
    ) {
        val body = ByteArray(10)
        body.writeLongLe(0, id)
        body.writeShortLe(8, permissionedFrom.toShort())
        val response = http.client.patch("$url/list-slot/permissioned-from") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListSlotPermissionedFrom] ${response.status}" }
            error("[patchListSlotPermissionedFrom] ${response.status}")
        }
    }

    override suspend fun patchListSlotPermissionedTo(
        id: Long,
        permissionedTo: UShort,
    ) {
        val body = ByteArray(10)
        body.writeLongLe(0, id)
        body.writeShortLe(8, permissionedTo.toShort())
        val response = http.client.patch("$url/list-slot/permissioned-to") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListSlotPermissionedTo] ${response.status}" }
            error("[patchListSlotPermissionedTo] ${response.status}")
        }
    }

    override suspend fun patchListSlotWeight(
        id: Long,
        weight: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = weight.toByte()
        val response = http.client.patch("$url/list-slot/weight") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListSlotWeight] ${response.status}" }
            error("[patchListSlotWeight] ${response.status}")
        }
    }

    override suspend fun patchListSlotMaxLateMins(
        id: Long,
        maxLateMins: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = maxLateMins.toByte()
        val response = http.client.patch("$url/list-slot/max-late-mins") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListSlotMaxLateMins] ${response.status}" }
            error("[patchListSlotMaxLateMins] ${response.status}")
        }
    }

    override suspend fun patchListSlotMaxEarlyLeaveMin(
        id: Long,
        maxEarlyLeaveMin: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = maxEarlyLeaveMin.toByte()
        val response = http.client.patch("$url/list-slot/max-early-leave-min") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListSlotMaxEarlyLeaveMin] ${response.status}" }
            error("[patchListSlotMaxEarlyLeaveMin] ${response.status}")
        }
    }

    override suspend fun patchListSlotStaffsEarlyLeaveCount(
        id: Long,
        staffsEarlyLeaveCount: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = staffsEarlyLeaveCount.toByte()
        val response = http.client.patch("$url/list-slot/staffs-early-leave-count") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListSlotStaffsEarlyLeaveCount] ${response.status}" }
            error("[patchListSlotStaffsEarlyLeaveCount] ${response.status}")
        }
    }

    override suspend fun patchListSlotStaffsRequired(
        id: Long,
        staffsRequired: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = staffsRequired.toByte()
        val response = http.client.patch("$url/list-slot/staffs-required") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListSlotStaffsRequired] ${response.status}" }
            error("[patchListSlotStaffsRequired] ${response.status}")
        }
    }

    override suspend fun patchListSlotAvailability(
        id: Long,
        availability: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = availability.toByte()
        val response = http.client.patch("$url/list-slot/availability") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListSlotAvailability] ${response.status}" }
            error("[patchListSlotAvailability] ${response.status}")
        }
    }

    override suspend fun patchListSlotSlotType(
        id: Long,
        slotType: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = slotType.toByte()
        val response = http.client.patch("$url/list-slot/slot-type") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListSlotSlotType] ${response.status}" }
            error("[patchListSlotSlotType] ${response.status}")
        }
    }

    override suspend fun patchListSlotGender(
        id: Long,
        gender: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = gender.toByte()
        val response = http.client.patch("$url/list-slot/gender") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListSlotGender] ${response.status}" }
            error("[patchListSlotGender] ${response.status}")
        }
    }

    override suspend fun listWeight(
        id: Long,
        weightPenaltyUncoveredHighPriorityMultiplier: Double,
        weightMinSameClientGapMins: Int,
        weightPenaltyNonPreferredWorker: Int,
        weightPenaltyPartialDoubleUp: Int,
        weightPenaltyPerMinuteEarlyLeave: Int,
        weightPenaltyPerMinuteLate: Int,
        weightPenaltyPerMinutePermissionedStretch: Int,
        weightPenaltyPerMinuteStartMoved: Int,
        weightPenaltyPerMinuteTravel: Int,
        weightPenaltyPerTaxiJourney: Int,
        weightPenaltyUncoveredVisit: Int,
        ops: ULong,
    ): CareListWeightRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeLongLe(16, weightPenaltyUncoveredHighPriorityMultiplier.toRawBits())
        filter.writeIntLe(24, weightMinSameClientGapMins)
        filter.writeIntLe(28, weightPenaltyNonPreferredWorker)
        filter.writeIntLe(32, weightPenaltyPartialDoubleUp)
        filter.writeIntLe(36, weightPenaltyPerMinuteEarlyLeave)
        filter.writeIntLe(40, weightPenaltyPerMinuteLate)
        filter.writeIntLe(44, weightPenaltyPerMinutePermissionedStretch)
        filter.writeIntLe(48, weightPenaltyPerMinuteStartMoved)
        filter.writeIntLe(52, weightPenaltyPerMinuteTravel)
        filter.writeIntLe(56, weightPenaltyPerTaxiJourney)
        filter.writeIntLe(60, weightPenaltyUncoveredVisit)
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-weight") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listWeight] ${response.status}" }
            error("[listWeight] ${response.status}")
        }
        return CareListWeightRef(response.readRawBytes())
    }

    override suspend fun createListWeight(
        weightPenaltyUncoveredHighPriorityMultiplier: Double,
        weightMinSameClientGapMins: Int,
        weightPenaltyNonPreferredWorker: Int,
        weightPenaltyPartialDoubleUp: Int,
        weightPenaltyPerMinuteEarlyLeave: Int,
        weightPenaltyPerMinuteLate: Int,
        weightPenaltyPerMinutePermissionedStretch: Int,
        weightPenaltyPerMinuteStartMoved: Int,
        weightPenaltyPerMinuteTravel: Int,
        weightPenaltyPerTaxiJourney: Int,
        weightPenaltyUncoveredVisit: Int,
    ): CareListWeightRef {
        val body = ByteArray(64)
        body.writeLongLe(16, weightPenaltyUncoveredHighPriorityMultiplier.toRawBits())
        body.writeIntLe(24, weightMinSameClientGapMins)
        body.writeIntLe(28, weightPenaltyNonPreferredWorker)
        body.writeIntLe(32, weightPenaltyPartialDoubleUp)
        body.writeIntLe(36, weightPenaltyPerMinuteEarlyLeave)
        body.writeIntLe(40, weightPenaltyPerMinuteLate)
        body.writeIntLe(44, weightPenaltyPerMinutePermissionedStretch)
        body.writeIntLe(48, weightPenaltyPerMinuteStartMoved)
        body.writeIntLe(52, weightPenaltyPerMinuteTravel)
        body.writeIntLe(56, weightPenaltyPerTaxiJourney)
        body.writeIntLe(60, weightPenaltyUncoveredVisit)
        val response = http.client.post("$url/list-weight") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListWeight] ${response.status}" }
            error("[createListWeight] ${response.status}")
        }
        return CareListWeightRef(response.readRawBytes())
    }

    override suspend fun updateListWeight(
        id: Long,
        weightPenaltyUncoveredHighPriorityMultiplier: Double,
        weightMinSameClientGapMins: Int,
        weightPenaltyNonPreferredWorker: Int,
        weightPenaltyPartialDoubleUp: Int,
        weightPenaltyPerMinuteEarlyLeave: Int,
        weightPenaltyPerMinuteLate: Int,
        weightPenaltyPerMinutePermissionedStretch: Int,
        weightPenaltyPerMinuteStartMoved: Int,
        weightPenaltyPerMinuteTravel: Int,
        weightPenaltyPerTaxiJourney: Int,
        weightPenaltyUncoveredVisit: Int,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeLongLe(16, weightPenaltyUncoveredHighPriorityMultiplier.toRawBits())
        body.writeIntLe(24, weightMinSameClientGapMins)
        body.writeIntLe(28, weightPenaltyNonPreferredWorker)
        body.writeIntLe(32, weightPenaltyPartialDoubleUp)
        body.writeIntLe(36, weightPenaltyPerMinuteEarlyLeave)
        body.writeIntLe(40, weightPenaltyPerMinuteLate)
        body.writeIntLe(44, weightPenaltyPerMinutePermissionedStretch)
        body.writeIntLe(48, weightPenaltyPerMinuteStartMoved)
        body.writeIntLe(52, weightPenaltyPerMinuteTravel)
        body.writeIntLe(56, weightPenaltyPerTaxiJourney)
        body.writeIntLe(60, weightPenaltyUncoveredVisit)
        val response = http.client.put("$url/list-weight") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListWeight] ${response.status}" }
            error("[updateListWeight] ${response.status}")
        }
    }

    override suspend fun patchListWeightWeightPenaltyUncoveredHighPriorityMultiplier(
        id: Long,
        weightPenaltyUncoveredHighPriorityMultiplier: Double,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, weightPenaltyUncoveredHighPriorityMultiplier.toRawBits())
        val response = http.client.patch("$url/list-weight/weight-penalty-uncovered-high-priority-multiplier") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListWeightWeightPenaltyUncoveredHighPriorityMultiplier] ${response.status}" }
            error("[patchListWeightWeightPenaltyUncoveredHighPriorityMultiplier] ${response.status}")
        }
    }

    override suspend fun patchListWeightWeightMinSameClientGapMins(
        id: Long,
        weightMinSameClientGapMins: Int,
    ) {
        val body = ByteArray(12)
        body.writeLongLe(0, id)
        body.writeIntLe(8, weightMinSameClientGapMins)
        val response = http.client.patch("$url/list-weight/weight-min-same-client-gap-mins") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListWeightWeightMinSameClientGapMins] ${response.status}" }
            error("[patchListWeightWeightMinSameClientGapMins] ${response.status}")
        }
    }

    override suspend fun patchListWeightWeightPenaltyNonPreferredWorker(
        id: Long,
        weightPenaltyNonPreferredWorker: Int,
    ) {
        val body = ByteArray(12)
        body.writeLongLe(0, id)
        body.writeIntLe(8, weightPenaltyNonPreferredWorker)
        val response = http.client.patch("$url/list-weight/weight-penalty-non-preferred-worker") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListWeightWeightPenaltyNonPreferredWorker] ${response.status}" }
            error("[patchListWeightWeightPenaltyNonPreferredWorker] ${response.status}")
        }
    }

    override suspend fun patchListWeightWeightPenaltyPartialDoubleUp(
        id: Long,
        weightPenaltyPartialDoubleUp: Int,
    ) {
        val body = ByteArray(12)
        body.writeLongLe(0, id)
        body.writeIntLe(8, weightPenaltyPartialDoubleUp)
        val response = http.client.patch("$url/list-weight/weight-penalty-partial-double-up") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListWeightWeightPenaltyPartialDoubleUp] ${response.status}" }
            error("[patchListWeightWeightPenaltyPartialDoubleUp] ${response.status}")
        }
    }

    override suspend fun patchListWeightWeightPenaltyPerMinuteEarlyLeave(
        id: Long,
        weightPenaltyPerMinuteEarlyLeave: Int,
    ) {
        val body = ByteArray(12)
        body.writeLongLe(0, id)
        body.writeIntLe(8, weightPenaltyPerMinuteEarlyLeave)
        val response = http.client.patch("$url/list-weight/weight-penalty-per-minute-early-leave") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListWeightWeightPenaltyPerMinuteEarlyLeave] ${response.status}" }
            error("[patchListWeightWeightPenaltyPerMinuteEarlyLeave] ${response.status}")
        }
    }

    override suspend fun patchListWeightWeightPenaltyPerMinuteLate(
        id: Long,
        weightPenaltyPerMinuteLate: Int,
    ) {
        val body = ByteArray(12)
        body.writeLongLe(0, id)
        body.writeIntLe(8, weightPenaltyPerMinuteLate)
        val response = http.client.patch("$url/list-weight/weight-penalty-per-minute-late") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListWeightWeightPenaltyPerMinuteLate] ${response.status}" }
            error("[patchListWeightWeightPenaltyPerMinuteLate] ${response.status}")
        }
    }

    override suspend fun patchListWeightWeightPenaltyPerMinutePermissionedStretch(
        id: Long,
        weightPenaltyPerMinutePermissionedStretch: Int,
    ) {
        val body = ByteArray(12)
        body.writeLongLe(0, id)
        body.writeIntLe(8, weightPenaltyPerMinutePermissionedStretch)
        val response = http.client.patch("$url/list-weight/weight-penalty-per-minute-permissioned-stretch") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListWeightWeightPenaltyPerMinutePermissionedStretch] ${response.status}" }
            error("[patchListWeightWeightPenaltyPerMinutePermissionedStretch] ${response.status}")
        }
    }

    override suspend fun patchListWeightWeightPenaltyPerMinuteStartMoved(
        id: Long,
        weightPenaltyPerMinuteStartMoved: Int,
    ) {
        val body = ByteArray(12)
        body.writeLongLe(0, id)
        body.writeIntLe(8, weightPenaltyPerMinuteStartMoved)
        val response = http.client.patch("$url/list-weight/weight-penalty-per-minute-start-moved") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListWeightWeightPenaltyPerMinuteStartMoved] ${response.status}" }
            error("[patchListWeightWeightPenaltyPerMinuteStartMoved] ${response.status}")
        }
    }

    override suspend fun patchListWeightWeightPenaltyPerMinuteTravel(
        id: Long,
        weightPenaltyPerMinuteTravel: Int,
    ) {
        val body = ByteArray(12)
        body.writeLongLe(0, id)
        body.writeIntLe(8, weightPenaltyPerMinuteTravel)
        val response = http.client.patch("$url/list-weight/weight-penalty-per-minute-travel") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListWeightWeightPenaltyPerMinuteTravel] ${response.status}" }
            error("[patchListWeightWeightPenaltyPerMinuteTravel] ${response.status}")
        }
    }

    override suspend fun patchListWeightWeightPenaltyPerTaxiJourney(
        id: Long,
        weightPenaltyPerTaxiJourney: Int,
    ) {
        val body = ByteArray(12)
        body.writeLongLe(0, id)
        body.writeIntLe(8, weightPenaltyPerTaxiJourney)
        val response = http.client.patch("$url/list-weight/weight-penalty-per-taxi-journey") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListWeightWeightPenaltyPerTaxiJourney] ${response.status}" }
            error("[patchListWeightWeightPenaltyPerTaxiJourney] ${response.status}")
        }
    }

    override suspend fun patchListWeightWeightPenaltyUncoveredVisit(
        id: Long,
        weightPenaltyUncoveredVisit: Int,
    ) {
        val body = ByteArray(12)
        body.writeLongLe(0, id)
        body.writeIntLe(8, weightPenaltyUncoveredVisit)
        val response = http.client.patch("$url/list-weight/weight-penalty-uncovered-visit") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListWeightWeightPenaltyUncoveredVisit] ${response.status}" }
            error("[patchListWeightWeightPenaltyUncoveredVisit] ${response.status}")
        }
    }

    override suspend fun listShift(
        id: Long,
        rotaId: Long,
        staffId: Long,
        slotId: Long,
        startTime: UInt,
        endTime: UInt,
        status: UByte,
        ops: ULong,
    ): CareListShiftRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeLongLe(16, rotaId)
        filter.writeLongLe(24, staffId)
        filter.writeLongLe(32, slotId)
        filter.writeIntLe(40, startTime.toInt())
        filter.writeIntLe(44, endTime.toInt())
        filter[48] = status.toByte()
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-shift") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listShift] ${response.status}" }
            error("[listShift] ${response.status}")
        }
        return CareListShiftRef(response.readRawBytes())
    }

    override suspend fun createListShift(
        rotaId: Long,
        staffId: Long,
        slotId: Long,
        startTime: UInt,
        endTime: UInt,
        status: UByte,
    ): CareListShiftRef {
        val body = ByteArray(64)
        body.writeLongLe(16, rotaId)
        body.writeLongLe(24, staffId)
        body.writeLongLe(32, slotId)
        body.writeIntLe(40, startTime.toInt())
        body.writeIntLe(44, endTime.toInt())
        body[48] = status.toByte()
        val response = http.client.post("$url/list-shift") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListShift] ${response.status}" }
            error("[createListShift] ${response.status}")
        }
        return CareListShiftRef(response.readRawBytes())
    }

    override suspend fun updateListShift(
        id: Long,
        rotaId: Long,
        staffId: Long,
        slotId: Long,
        startTime: UInt,
        endTime: UInt,
        status: UByte,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeLongLe(16, rotaId)
        body.writeLongLe(24, staffId)
        body.writeLongLe(32, slotId)
        body.writeIntLe(40, startTime.toInt())
        body.writeIntLe(44, endTime.toInt())
        body[48] = status.toByte()
        val response = http.client.put("$url/list-shift") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListShift] ${response.status}" }
            error("[updateListShift] ${response.status}")
        }
    }

    override suspend fun patchListShiftRotaId(
        id: Long,
        rotaId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, rotaId)
        val response = http.client.patch("$url/list-shift/rota-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListShiftRotaId] ${response.status}" }
            error("[patchListShiftRotaId] ${response.status}")
        }
    }

    override suspend fun patchListShiftStaffId(
        id: Long,
        staffId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, staffId)
        val response = http.client.patch("$url/list-shift/staff-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListShiftStaffId] ${response.status}" }
            error("[patchListShiftStaffId] ${response.status}")
        }
    }

    override suspend fun patchListShiftSlotId(
        id: Long,
        slotId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, slotId)
        val response = http.client.patch("$url/list-shift/slot-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListShiftSlotId] ${response.status}" }
            error("[patchListShiftSlotId] ${response.status}")
        }
    }

    override suspend fun patchListShiftStartTime(
        id: Long,
        startTime: UInt,
    ) {
        val body = ByteArray(12)
        body.writeLongLe(0, id)
        body.writeIntLe(8, startTime.toInt())
        val response = http.client.patch("$url/list-shift/start-time") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListShiftStartTime] ${response.status}" }
            error("[patchListShiftStartTime] ${response.status}")
        }
    }

    override suspend fun patchListShiftEndTime(
        id: Long,
        endTime: UInt,
    ) {
        val body = ByteArray(12)
        body.writeLongLe(0, id)
        body.writeIntLe(8, endTime.toInt())
        val response = http.client.patch("$url/list-shift/end-time") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListShiftEndTime] ${response.status}" }
            error("[patchListShiftEndTime] ${response.status}")
        }
    }

    override suspend fun patchListShiftStatus(
        id: Long,
        status: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = status.toByte()
        val response = http.client.patch("$url/list-shift/status") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListShiftStatus] ${response.status}" }
            error("[patchListShiftStatus] ${response.status}")
        }
    }

    override suspend fun listTravel(
        id: Long,
        fromUserId: Long,
        toUserId: Long,
        car: UByte,
        bike: UByte,
        walk: UByte,
        transit: UByte,
        ops: ULong,
    ): CareListTravelRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeLongLe(16, fromUserId)
        filter.writeLongLe(24, toUserId)
        filter[32] = car.toByte()
        filter[33] = bike.toByte()
        filter[34] = walk.toByte()
        filter[35] = transit.toByte()
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/list-travel") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            log.e { "[listTravel] ${response.status}" }
            error("[listTravel] ${response.status}")
        }
        return CareListTravelRef(response.readRawBytes())
    }

    override suspend fun createListTravel(
        fromUserId: Long,
        toUserId: Long,
        car: UByte,
        bike: UByte,
        walk: UByte,
        transit: UByte,
    ): CareListTravelRef {
        val body = ByteArray(64)
        body.writeLongLe(16, fromUserId)
        body.writeLongLe(24, toUserId)
        body[32] = car.toByte()
        body[33] = bike.toByte()
        body[34] = walk.toByte()
        body[35] = transit.toByte()
        val response = http.client.post("$url/list-travel") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[createListTravel] ${response.status}" }
            error("[createListTravel] ${response.status}")
        }
        return CareListTravelRef(response.readRawBytes())
    }

    override suspend fun updateListTravel(
        id: Long,
        fromUserId: Long,
        toUserId: Long,
        car: UByte,
        bike: UByte,
        walk: UByte,
        transit: UByte,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeLongLe(16, fromUserId)
        body.writeLongLe(24, toUserId)
        body[32] = car.toByte()
        body[33] = bike.toByte()
        body[34] = walk.toByte()
        body[35] = transit.toByte()
        val response = http.client.put("$url/list-travel") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[updateListTravel] ${response.status}" }
            error("[updateListTravel] ${response.status}")
        }
    }

    override suspend fun patchListTravelFromUserId(
        id: Long,
        fromUserId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, fromUserId)
        val response = http.client.patch("$url/list-travel/from-user-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListTravelFromUserId] ${response.status}" }
            error("[patchListTravelFromUserId] ${response.status}")
        }
    }

    override suspend fun patchListTravelToUserId(
        id: Long,
        toUserId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, toUserId)
        val response = http.client.patch("$url/list-travel/to-user-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListTravelToUserId] ${response.status}" }
            error("[patchListTravelToUserId] ${response.status}")
        }
    }

    override suspend fun patchListTravelCar(
        id: Long,
        car: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = car.toByte()
        val response = http.client.patch("$url/list-travel/car") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListTravelCar] ${response.status}" }
            error("[patchListTravelCar] ${response.status}")
        }
    }

    override suspend fun patchListTravelBike(
        id: Long,
        bike: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = bike.toByte()
        val response = http.client.patch("$url/list-travel/bike") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListTravelBike] ${response.status}" }
            error("[patchListTravelBike] ${response.status}")
        }
    }

    override suspend fun patchListTravelWalk(
        id: Long,
        walk: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = walk.toByte()
        val response = http.client.patch("$url/list-travel/walk") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListTravelWalk] ${response.status}" }
            error("[patchListTravelWalk] ${response.status}")
        }
    }

    override suspend fun patchListTravelTransit(
        id: Long,
        transit: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = transit.toByte()
        val response = http.client.patch("$url/list-travel/transit") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[patchListTravelTransit] ${response.status}" }
            error("[patchListTravelTransit] ${response.status}")
        }
    }

    override suspend fun solveRota(
        id: Long,
        availability: ULong,
    ): CareListShiftRef {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeLongLe(8, availability.toLong())
        val response = http.client.post("$url/solve-rota") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[solveRota] ${response.status}" }
            error("[solveRota] ${response.status}")
        }
        return CareListShiftRef(response.readRawBytes())
    }

    override suspend fun listNearbyShift(
        id: Long,
        min: UInt,
        max: UInt,
        postcode: String,
    ): String {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeIntLe(8, min.toInt())
        body.writeIntLe(12, max.toInt())
        body.writeText(16, 10, postcode)
        val response = http.client.post("$url/list-nearby-shift") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            log.e { "[listNearbyShift] ${response.status}" }
            error("[listNearbyShift] ${response.status}")
        }
        return response.bodyAsText()
    }
}
