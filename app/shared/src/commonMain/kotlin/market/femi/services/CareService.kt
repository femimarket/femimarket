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
import market.femi.models.CareListTaskRef
import market.femi.models.CareListTravelRef
import market.femi.models.CareListWeightRef
import market.femi.models.CareListWhitelistRef
import market.femi.models.writeIntLe
import market.femi.models.writeLongLe
import market.femi.models.writeShortLe
import market.femi.models.writeText

interface CareService {
    object ListTask {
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
        const val OPS_SLOT_ID_EQ: ULong = 0x40uL
        const val OPS_SLOT_ID_GT: ULong = 0x80uL
        const val OPS_SLOT_ID_GTE: ULong = 0xC0uL
        const val OPS_SLOT_ID_LT: ULong = 0x100uL
        const val OPS_SLOT_ID_LTE: ULong = 0x140uL
        const val OPS_TASK_TYPE_EQ: ULong = 0x200uL
        const val OPS_TASK_TYPE_GT: ULong = 0x400uL
        const val OPS_TASK_TYPE_GTE: ULong = 0x600uL
        const val OPS_TASK_TYPE_LT: ULong = 0x800uL
        const val OPS_TASK_TYPE_LTE: ULong = 0xA00uL
    }
    suspend fun listTask(
        namespace: String,
        id: Long = 0,
        userId: Long = 0,
        slotId: Long = 0,
        taskType: UByte = 0u,
        ops: ULong = 0uL,
    ): CareListTaskRef
    suspend fun createListTask(
        namespace: String,
        userId: Long,
        slotId: Long,
        taskType: UByte,
    ): CareListTaskRef
    suspend fun updateListTask(
        namespace: String,
        id: Long,
        userId: Long,
        slotId: Long,
        taskType: UByte,
    )
    suspend fun patchListTaskUserId(
        namespace: String,
        id: Long,
        userId: Long,
    )
    suspend fun patchListTaskSlotId(
        namespace: String,
        id: Long,
        slotId: Long,
    )
    suspend fun patchListTaskTaskType(
        namespace: String,
        id: Long,
        taskType: UByte,
    )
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
        namespace: String,
        id: Long = 0,
        userId: Long = 0,
        bId: Long = 0,
        docType: UByte = 0u,
        ops: ULong = 0uL,
    ): CareListDocRef
    suspend fun createListDoc(
        namespace: String,
        userId: Long,
        bId: Long,
        docType: UByte,
    ): CareListDocRef
    suspend fun updateListDoc(
        namespace: String,
        id: Long,
        userId: Long,
        bId: Long,
        docType: UByte,
    )
    suspend fun patchListDocUserId(
        namespace: String,
        id: Long,
        userId: Long,
    )
    suspend fun patchListDocBId(
        namespace: String,
        id: Long,
        bId: Long,
    )
    suspend fun patchListDocDocType(
        namespace: String,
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
        namespace: String,
        id: Long = 0,
        userId: Long = 0,
        timestamp: ULong = 0uL,
        ops: ULong = 0uL,
    ): CareListRotaRef
    suspend fun createListRota(
        namespace: String,
        userId: Long,
        timestamp: ULong,
    ): CareListRotaRef
    suspend fun updateListRota(
        namespace: String,
        id: Long,
        userId: Long,
        timestamp: ULong,
    )
    suspend fun patchListRotaUserId(
        namespace: String,
        id: Long,
        userId: Long,
    )
    suspend fun patchListRotaTimestamp(
        namespace: String,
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
        namespace: String,
        id: Long = 0,
        staffId: Long = 0,
        bId: Long = 0,
        bKind: UByte = 0u,
        ops: ULong = 0uL,
    ): CareListWhitelistRef
    suspend fun createListWhitelist(
        namespace: String,
        staffId: Long,
        bId: Long,
        bKind: UByte,
    ): CareListWhitelistRef
    suspend fun updateListWhitelist(
        namespace: String,
        id: Long,
        staffId: Long,
        bId: Long,
        bKind: UByte,
    )
    suspend fun patchListWhitelistStaffId(
        namespace: String,
        id: Long,
        staffId: Long,
    )
    suspend fun patchListWhitelistBId(
        namespace: String,
        id: Long,
        bId: Long,
    )
    suspend fun patchListWhitelistBKind(
        namespace: String,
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
        namespace: String,
        id: Long = 0,
        staffId: Long = 0,
        availability: UByte = 0u,
        isOn: UByte = 0u,
        reason: String = "",
        ops: ULong = 0uL,
    ): CareListHolidayRef
    suspend fun createListHoliday(
        namespace: String,
        staffId: Long,
        availability: UByte,
        isOn: UByte,
        reason: String,
    ): CareListHolidayRef
    suspend fun updateListHoliday(
        namespace: String,
        id: Long,
        staffId: Long,
        availability: UByte,
        isOn: UByte,
        reason: String,
    )
    suspend fun patchListHolidayStaffId(
        namespace: String,
        id: Long,
        staffId: Long,
    )
    suspend fun patchListHolidayAvailability(
        namespace: String,
        id: Long,
        availability: UByte,
    )
    suspend fun patchListHolidayIsOn(
        namespace: String,
        id: Long,
        isOn: UByte,
    )
    suspend fun patchListHolidayReason(
        namespace: String,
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
        namespace: String,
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
        namespace: String,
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
        namespace: String,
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
        namespace: String,
        id: Long,
        userId: Long,
    )
    suspend fun patchListSlotStartTime(
        namespace: String,
        id: Long,
        startTime: UShort,
    )
    suspend fun patchListSlotEndTime(
        namespace: String,
        id: Long,
        endTime: UShort,
    )
    suspend fun patchListSlotDurationMins(
        namespace: String,
        id: Long,
        durationMins: UShort,
    )
    suspend fun patchListSlotEarliestStart(
        namespace: String,
        id: Long,
        earliestStart: UShort,
    )
    suspend fun patchListSlotLatestStart(
        namespace: String,
        id: Long,
        latestStart: UShort,
    )
    suspend fun patchListSlotIdealStart(
        namespace: String,
        id: Long,
        idealStart: UShort,
    )
    suspend fun patchListSlotPermissionedFrom(
        namespace: String,
        id: Long,
        permissionedFrom: UShort,
    )
    suspend fun patchListSlotPermissionedTo(
        namespace: String,
        id: Long,
        permissionedTo: UShort,
    )
    suspend fun patchListSlotWeight(
        namespace: String,
        id: Long,
        weight: UByte,
    )
    suspend fun patchListSlotMaxLateMins(
        namespace: String,
        id: Long,
        maxLateMins: UByte,
    )
    suspend fun patchListSlotMaxEarlyLeaveMin(
        namespace: String,
        id: Long,
        maxEarlyLeaveMin: UByte,
    )
    suspend fun patchListSlotStaffsEarlyLeaveCount(
        namespace: String,
        id: Long,
        staffsEarlyLeaveCount: UByte,
    )
    suspend fun patchListSlotStaffsRequired(
        namespace: String,
        id: Long,
        staffsRequired: UByte,
    )
    suspend fun patchListSlotAvailability(
        namespace: String,
        id: Long,
        availability: UByte,
    )
    suspend fun patchListSlotSlotType(
        namespace: String,
        id: Long,
        slotType: UByte,
    )
    suspend fun patchListSlotGender(
        namespace: String,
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
        namespace: String,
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
        namespace: String,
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
        namespace: String,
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
        namespace: String,
        id: Long,
        weightPenaltyUncoveredHighPriorityMultiplier: Double,
    )
    suspend fun patchListWeightWeightMinSameClientGapMins(
        namespace: String,
        id: Long,
        weightMinSameClientGapMins: Int,
    )
    suspend fun patchListWeightWeightPenaltyNonPreferredWorker(
        namespace: String,
        id: Long,
        weightPenaltyNonPreferredWorker: Int,
    )
    suspend fun patchListWeightWeightPenaltyPartialDoubleUp(
        namespace: String,
        id: Long,
        weightPenaltyPartialDoubleUp: Int,
    )
    suspend fun patchListWeightWeightPenaltyPerMinuteEarlyLeave(
        namespace: String,
        id: Long,
        weightPenaltyPerMinuteEarlyLeave: Int,
    )
    suspend fun patchListWeightWeightPenaltyPerMinuteLate(
        namespace: String,
        id: Long,
        weightPenaltyPerMinuteLate: Int,
    )
    suspend fun patchListWeightWeightPenaltyPerMinutePermissionedStretch(
        namespace: String,
        id: Long,
        weightPenaltyPerMinutePermissionedStretch: Int,
    )
    suspend fun patchListWeightWeightPenaltyPerMinuteStartMoved(
        namespace: String,
        id: Long,
        weightPenaltyPerMinuteStartMoved: Int,
    )
    suspend fun patchListWeightWeightPenaltyPerMinuteTravel(
        namespace: String,
        id: Long,
        weightPenaltyPerMinuteTravel: Int,
    )
    suspend fun patchListWeightWeightPenaltyPerTaxiJourney(
        namespace: String,
        id: Long,
        weightPenaltyPerTaxiJourney: Int,
    )
    suspend fun patchListWeightWeightPenaltyUncoveredVisit(
        namespace: String,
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
        namespace: String,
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
        namespace: String,
        rotaId: Long,
        staffId: Long,
        slotId: Long,
        startTime: UInt,
        endTime: UInt,
        status: UByte,
    ): CareListShiftRef
    suspend fun updateListShift(
        namespace: String,
        id: Long,
        rotaId: Long,
        staffId: Long,
        slotId: Long,
        startTime: UInt,
        endTime: UInt,
        status: UByte,
    )
    suspend fun patchListShiftRotaId(
        namespace: String,
        id: Long,
        rotaId: Long,
    )
    suspend fun patchListShiftStaffId(
        namespace: String,
        id: Long,
        staffId: Long,
    )
    suspend fun patchListShiftSlotId(
        namespace: String,
        id: Long,
        slotId: Long,
    )
    suspend fun patchListShiftStartTime(
        namespace: String,
        id: Long,
        startTime: UInt,
    )
    suspend fun patchListShiftEndTime(
        namespace: String,
        id: Long,
        endTime: UInt,
    )
    suspend fun patchListShiftStatus(
        namespace: String,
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
        namespace: String,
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
        namespace: String,
        fromUserId: Long,
        toUserId: Long,
        car: UByte,
        bike: UByte,
        walk: UByte,
        transit: UByte,
    ): CareListTravelRef
    suspend fun updateListTravel(
        namespace: String,
        id: Long,
        fromUserId: Long,
        toUserId: Long,
        car: UByte,
        bike: UByte,
        walk: UByte,
        transit: UByte,
    )
    suspend fun patchListTravelFromUserId(
        namespace: String,
        id: Long,
        fromUserId: Long,
    )
    suspend fun patchListTravelToUserId(
        namespace: String,
        id: Long,
        toUserId: Long,
    )
    suspend fun patchListTravelCar(
        namespace: String,
        id: Long,
        car: UByte,
    )
    suspend fun patchListTravelBike(
        namespace: String,
        id: Long,
        bike: UByte,
    )
    suspend fun patchListTravelWalk(
        namespace: String,
        id: Long,
        walk: UByte,
    )
    suspend fun patchListTravelTransit(
        namespace: String,
        id: Long,
        transit: UByte,
    )
    suspend fun listNearbyShift(
        namespace: String,
        id: Long,
        min: UInt,
        max: UInt,
        postcode: String,
    ): String
    suspend fun validateRota(
        namespace: String,
        save: UByte,
    ): ByteArray
    suspend fun aiRota(
        namespace: String,
        assetId: Long,
        rotaId: Long,
        availability: UByte,
    ): ByteArray
    suspend fun aiClockIn(
        namespace: String,
        postId: Long,
        shiftId: Long,
        lat: Double,
        lon: Double,
        photoAssetId: Long,
    )
    suspend fun aiClockOut(
        namespace: String,
        postId: Long,
        shiftId: Long,
        lat: Double,
        lon: Double,
        photoAssetId: Long,
    )
}

fun createRealCareService(kv: KvService, http: HttpService): CareService = RealCareService(kv, http)

class RealCareService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealCareService"),
    private val url: String = kv.apiUrl,
) : CareService {

    override suspend fun listTask(
        namespace: String,
        id: Long,
        userId: Long,
        slotId: Long,
        taskType: UByte,
        ops: ULong,
    ): CareListTaskRef {
        val filter = ByteArray(64)
        filter.writeLongLe(0, id)
        filter.writeLongLe(16, userId)
        filter.writeLongLe(24, slotId)
        filter[32] = taskType.toByte()
        filter.writeLongLe(8, ops.toLong())
        val response = http.client.get("$url/api/$namespace/care/list-task") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[listTask] ${response.status}: $reason" }
            error("[listTask] ${response.status}: $reason")
        }
        return CareListTaskRef(response.readRawBytes())
    }

    override suspend fun createListTask(
        namespace: String,
        userId: Long,
        slotId: Long,
        taskType: UByte,
    ): CareListTaskRef {
        val body = ByteArray(64)
        body.writeLongLe(16, userId)
        body.writeLongLe(24, slotId)
        body[32] = taskType.toByte()
        val response = http.client.post("$url/api/$namespace/care/list-task") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[createListTask] ${response.status}: $reason" }
            error("[createListTask] ${response.status}: $reason")
        }
        return CareListTaskRef(response.readRawBytes())
    }

    override suspend fun updateListTask(
        namespace: String,
        id: Long,
        userId: Long,
        slotId: Long,
        taskType: UByte,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeLongLe(16, userId)
        body.writeLongLe(24, slotId)
        body[32] = taskType.toByte()
        val response = http.client.put("$url/api/$namespace/care/list-task") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[updateListTask] ${response.status}: $reason" }
            error("[updateListTask] ${response.status}: $reason")
        }
    }

    override suspend fun patchListTaskUserId(
        namespace: String,
        id: Long,
        userId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, userId)
        val response = http.client.patch("$url/api/$namespace/care/list-task/user-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListTaskUserId] ${response.status}: $reason" }
            error("[patchListTaskUserId] ${response.status}: $reason")
        }
    }

    override suspend fun patchListTaskSlotId(
        namespace: String,
        id: Long,
        slotId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, slotId)
        val response = http.client.patch("$url/api/$namespace/care/list-task/slot-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListTaskSlotId] ${response.status}: $reason" }
            error("[patchListTaskSlotId] ${response.status}: $reason")
        }
    }

    override suspend fun patchListTaskTaskType(
        namespace: String,
        id: Long,
        taskType: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = taskType.toByte()
        val response = http.client.patch("$url/api/$namespace/care/list-task/task-type") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListTaskTaskType] ${response.status}: $reason" }
            error("[patchListTaskTaskType] ${response.status}: $reason")
        }
    }

    override suspend fun listDoc(
        namespace: String,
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
        val response = http.client.get("$url/api/$namespace/care/list-doc") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[listDoc] ${response.status}: $reason" }
            error("[listDoc] ${response.status}: $reason")
        }
        return CareListDocRef(response.readRawBytes())
    }

    override suspend fun createListDoc(
        namespace: String,
        userId: Long,
        bId: Long,
        docType: UByte,
    ): CareListDocRef {
        val body = ByteArray(64)
        body.writeLongLe(16, userId)
        body.writeLongLe(24, bId)
        body[32] = docType.toByte()
        val response = http.client.post("$url/api/$namespace/care/list-doc") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[createListDoc] ${response.status}: $reason" }
            error("[createListDoc] ${response.status}: $reason")
        }
        return CareListDocRef(response.readRawBytes())
    }

    override suspend fun updateListDoc(
        namespace: String,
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
        val response = http.client.put("$url/api/$namespace/care/list-doc") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[updateListDoc] ${response.status}: $reason" }
            error("[updateListDoc] ${response.status}: $reason")
        }
    }

    override suspend fun patchListDocUserId(
        namespace: String,
        id: Long,
        userId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, userId)
        val response = http.client.patch("$url/api/$namespace/care/list-doc/user-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListDocUserId] ${response.status}: $reason" }
            error("[patchListDocUserId] ${response.status}: $reason")
        }
    }

    override suspend fun patchListDocBId(
        namespace: String,
        id: Long,
        bId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, bId)
        val response = http.client.patch("$url/api/$namespace/care/list-doc/b-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListDocBId] ${response.status}: $reason" }
            error("[patchListDocBId] ${response.status}: $reason")
        }
    }

    override suspend fun patchListDocDocType(
        namespace: String,
        id: Long,
        docType: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = docType.toByte()
        val response = http.client.patch("$url/api/$namespace/care/list-doc/doc-type") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListDocDocType] ${response.status}: $reason" }
            error("[patchListDocDocType] ${response.status}: $reason")
        }
    }

    override suspend fun listRota(
        namespace: String,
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
        val response = http.client.get("$url/api/$namespace/care/list-rota") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[listRota] ${response.status}: $reason" }
            error("[listRota] ${response.status}: $reason")
        }
        return CareListRotaRef(response.readRawBytes())
    }

    override suspend fun createListRota(
        namespace: String,
        userId: Long,
        timestamp: ULong,
    ): CareListRotaRef {
        val body = ByteArray(64)
        body.writeLongLe(16, userId)
        body.writeLongLe(24, timestamp.toLong())
        val response = http.client.post("$url/api/$namespace/care/list-rota") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[createListRota] ${response.status}: $reason" }
            error("[createListRota] ${response.status}: $reason")
        }
        return CareListRotaRef(response.readRawBytes())
    }

    override suspend fun updateListRota(
        namespace: String,
        id: Long,
        userId: Long,
        timestamp: ULong,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, id)
        body.writeLongLe(16, userId)
        body.writeLongLe(24, timestamp.toLong())
        val response = http.client.put("$url/api/$namespace/care/list-rota") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[updateListRota] ${response.status}: $reason" }
            error("[updateListRota] ${response.status}: $reason")
        }
    }

    override suspend fun patchListRotaUserId(
        namespace: String,
        id: Long,
        userId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, userId)
        val response = http.client.patch("$url/api/$namespace/care/list-rota/user-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListRotaUserId] ${response.status}: $reason" }
            error("[patchListRotaUserId] ${response.status}: $reason")
        }
    }

    override suspend fun patchListRotaTimestamp(
        namespace: String,
        id: Long,
        timestamp: ULong,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, timestamp.toLong())
        val response = http.client.patch("$url/api/$namespace/care/list-rota/timestamp") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListRotaTimestamp] ${response.status}: $reason" }
            error("[patchListRotaTimestamp] ${response.status}: $reason")
        }
    }

    override suspend fun listWhitelist(
        namespace: String,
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
        val response = http.client.get("$url/api/$namespace/care/list-whitelist") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[listWhitelist] ${response.status}: $reason" }
            error("[listWhitelist] ${response.status}: $reason")
        }
        return CareListWhitelistRef(response.readRawBytes())
    }

    override suspend fun createListWhitelist(
        namespace: String,
        staffId: Long,
        bId: Long,
        bKind: UByte,
    ): CareListWhitelistRef {
        val body = ByteArray(64)
        body.writeLongLe(16, staffId)
        body.writeLongLe(24, bId)
        body[32] = bKind.toByte()
        val response = http.client.post("$url/api/$namespace/care/list-whitelist") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[createListWhitelist] ${response.status}: $reason" }
            error("[createListWhitelist] ${response.status}: $reason")
        }
        return CareListWhitelistRef(response.readRawBytes())
    }

    override suspend fun updateListWhitelist(
        namespace: String,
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
        val response = http.client.put("$url/api/$namespace/care/list-whitelist") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[updateListWhitelist] ${response.status}: $reason" }
            error("[updateListWhitelist] ${response.status}: $reason")
        }
    }

    override suspend fun patchListWhitelistStaffId(
        namespace: String,
        id: Long,
        staffId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, staffId)
        val response = http.client.patch("$url/api/$namespace/care/list-whitelist/staff-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListWhitelistStaffId] ${response.status}: $reason" }
            error("[patchListWhitelistStaffId] ${response.status}: $reason")
        }
    }

    override suspend fun patchListWhitelistBId(
        namespace: String,
        id: Long,
        bId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, bId)
        val response = http.client.patch("$url/api/$namespace/care/list-whitelist/b-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListWhitelistBId] ${response.status}: $reason" }
            error("[patchListWhitelistBId] ${response.status}: $reason")
        }
    }

    override suspend fun patchListWhitelistBKind(
        namespace: String,
        id: Long,
        bKind: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = bKind.toByte()
        val response = http.client.patch("$url/api/$namespace/care/list-whitelist/b-kind") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListWhitelistBKind] ${response.status}: $reason" }
            error("[patchListWhitelistBKind] ${response.status}: $reason")
        }
    }

    override suspend fun listHoliday(
        namespace: String,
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
        val response = http.client.get("$url/api/$namespace/care/list-holiday") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[listHoliday] ${response.status}: $reason" }
            error("[listHoliday] ${response.status}: $reason")
        }
        return CareListHolidayRef(response.readRawBytes())
    }

    override suspend fun createListHoliday(
        namespace: String,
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
        val response = http.client.post("$url/api/$namespace/care/list-holiday") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[createListHoliday] ${response.status}: $reason" }
            error("[createListHoliday] ${response.status}: $reason")
        }
        return CareListHolidayRef(response.readRawBytes())
    }

    override suspend fun updateListHoliday(
        namespace: String,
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
        val response = http.client.put("$url/api/$namespace/care/list-holiday") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[updateListHoliday] ${response.status}: $reason" }
            error("[updateListHoliday] ${response.status}: $reason")
        }
    }

    override suspend fun patchListHolidayStaffId(
        namespace: String,
        id: Long,
        staffId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, staffId)
        val response = http.client.patch("$url/api/$namespace/care/list-holiday/staff-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListHolidayStaffId] ${response.status}: $reason" }
            error("[patchListHolidayStaffId] ${response.status}: $reason")
        }
    }

    override suspend fun patchListHolidayAvailability(
        namespace: String,
        id: Long,
        availability: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = availability.toByte()
        val response = http.client.patch("$url/api/$namespace/care/list-holiday/availability") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListHolidayAvailability] ${response.status}: $reason" }
            error("[patchListHolidayAvailability] ${response.status}: $reason")
        }
    }

    override suspend fun patchListHolidayIsOn(
        namespace: String,
        id: Long,
        isOn: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = isOn.toByte()
        val response = http.client.patch("$url/api/$namespace/care/list-holiday/is-on") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListHolidayIsOn] ${response.status}: $reason" }
            error("[patchListHolidayIsOn] ${response.status}: $reason")
        }
    }

    override suspend fun patchListHolidayReason(
        namespace: String,
        id: Long,
        reason: String,
    ) {
        val body = ByteArray(40)
        body.writeLongLe(0, id)
        body.writeText(8, 32, reason)
        val response = http.client.patch("$url/api/$namespace/care/list-holiday/reason") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListHolidayReason] ${response.status}: $reason" }
            error("[patchListHolidayReason] ${response.status}: $reason")
        }
    }

    override suspend fun listSlot(
        namespace: String,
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
        val response = http.client.get("$url/api/$namespace/care/list-slot") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[listSlot] ${response.status}: $reason" }
            error("[listSlot] ${response.status}: $reason")
        }
        return CareListSlotRef(response.readRawBytes())
    }

    override suspend fun createListSlot(
        namespace: String,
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
        val response = http.client.post("$url/api/$namespace/care/list-slot") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[createListSlot] ${response.status}: $reason" }
            error("[createListSlot] ${response.status}: $reason")
        }
        return CareListSlotRef(response.readRawBytes())
    }

    override suspend fun updateListSlot(
        namespace: String,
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
        val response = http.client.put("$url/api/$namespace/care/list-slot") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[updateListSlot] ${response.status}: $reason" }
            error("[updateListSlot] ${response.status}: $reason")
        }
    }

    override suspend fun patchListSlotUserId(
        namespace: String,
        id: Long,
        userId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, userId)
        val response = http.client.patch("$url/api/$namespace/care/list-slot/user-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListSlotUserId] ${response.status}: $reason" }
            error("[patchListSlotUserId] ${response.status}: $reason")
        }
    }

    override suspend fun patchListSlotStartTime(
        namespace: String,
        id: Long,
        startTime: UShort,
    ) {
        val body = ByteArray(10)
        body.writeLongLe(0, id)
        body.writeShortLe(8, startTime.toShort())
        val response = http.client.patch("$url/api/$namespace/care/list-slot/start-time") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListSlotStartTime] ${response.status}: $reason" }
            error("[patchListSlotStartTime] ${response.status}: $reason")
        }
    }

    override suspend fun patchListSlotEndTime(
        namespace: String,
        id: Long,
        endTime: UShort,
    ) {
        val body = ByteArray(10)
        body.writeLongLe(0, id)
        body.writeShortLe(8, endTime.toShort())
        val response = http.client.patch("$url/api/$namespace/care/list-slot/end-time") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListSlotEndTime] ${response.status}: $reason" }
            error("[patchListSlotEndTime] ${response.status}: $reason")
        }
    }

    override suspend fun patchListSlotDurationMins(
        namespace: String,
        id: Long,
        durationMins: UShort,
    ) {
        val body = ByteArray(10)
        body.writeLongLe(0, id)
        body.writeShortLe(8, durationMins.toShort())
        val response = http.client.patch("$url/api/$namespace/care/list-slot/duration-mins") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListSlotDurationMins] ${response.status}: $reason" }
            error("[patchListSlotDurationMins] ${response.status}: $reason")
        }
    }

    override suspend fun patchListSlotEarliestStart(
        namespace: String,
        id: Long,
        earliestStart: UShort,
    ) {
        val body = ByteArray(10)
        body.writeLongLe(0, id)
        body.writeShortLe(8, earliestStart.toShort())
        val response = http.client.patch("$url/api/$namespace/care/list-slot/earliest-start") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListSlotEarliestStart] ${response.status}: $reason" }
            error("[patchListSlotEarliestStart] ${response.status}: $reason")
        }
    }

    override suspend fun patchListSlotLatestStart(
        namespace: String,
        id: Long,
        latestStart: UShort,
    ) {
        val body = ByteArray(10)
        body.writeLongLe(0, id)
        body.writeShortLe(8, latestStart.toShort())
        val response = http.client.patch("$url/api/$namespace/care/list-slot/latest-start") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListSlotLatestStart] ${response.status}: $reason" }
            error("[patchListSlotLatestStart] ${response.status}: $reason")
        }
    }

    override suspend fun patchListSlotIdealStart(
        namespace: String,
        id: Long,
        idealStart: UShort,
    ) {
        val body = ByteArray(10)
        body.writeLongLe(0, id)
        body.writeShortLe(8, idealStart.toShort())
        val response = http.client.patch("$url/api/$namespace/care/list-slot/ideal-start") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListSlotIdealStart] ${response.status}: $reason" }
            error("[patchListSlotIdealStart] ${response.status}: $reason")
        }
    }

    override suspend fun patchListSlotPermissionedFrom(
        namespace: String,
        id: Long,
        permissionedFrom: UShort,
    ) {
        val body = ByteArray(10)
        body.writeLongLe(0, id)
        body.writeShortLe(8, permissionedFrom.toShort())
        val response = http.client.patch("$url/api/$namespace/care/list-slot/permissioned-from") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListSlotPermissionedFrom] ${response.status}: $reason" }
            error("[patchListSlotPermissionedFrom] ${response.status}: $reason")
        }
    }

    override suspend fun patchListSlotPermissionedTo(
        namespace: String,
        id: Long,
        permissionedTo: UShort,
    ) {
        val body = ByteArray(10)
        body.writeLongLe(0, id)
        body.writeShortLe(8, permissionedTo.toShort())
        val response = http.client.patch("$url/api/$namespace/care/list-slot/permissioned-to") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListSlotPermissionedTo] ${response.status}: $reason" }
            error("[patchListSlotPermissionedTo] ${response.status}: $reason")
        }
    }

    override suspend fun patchListSlotWeight(
        namespace: String,
        id: Long,
        weight: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = weight.toByte()
        val response = http.client.patch("$url/api/$namespace/care/list-slot/weight") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListSlotWeight] ${response.status}: $reason" }
            error("[patchListSlotWeight] ${response.status}: $reason")
        }
    }

    override suspend fun patchListSlotMaxLateMins(
        namespace: String,
        id: Long,
        maxLateMins: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = maxLateMins.toByte()
        val response = http.client.patch("$url/api/$namespace/care/list-slot/max-late-mins") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListSlotMaxLateMins] ${response.status}: $reason" }
            error("[patchListSlotMaxLateMins] ${response.status}: $reason")
        }
    }

    override suspend fun patchListSlotMaxEarlyLeaveMin(
        namespace: String,
        id: Long,
        maxEarlyLeaveMin: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = maxEarlyLeaveMin.toByte()
        val response = http.client.patch("$url/api/$namespace/care/list-slot/max-early-leave-min") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListSlotMaxEarlyLeaveMin] ${response.status}: $reason" }
            error("[patchListSlotMaxEarlyLeaveMin] ${response.status}: $reason")
        }
    }

    override suspend fun patchListSlotStaffsEarlyLeaveCount(
        namespace: String,
        id: Long,
        staffsEarlyLeaveCount: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = staffsEarlyLeaveCount.toByte()
        val response = http.client.patch("$url/api/$namespace/care/list-slot/staffs-early-leave-count") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListSlotStaffsEarlyLeaveCount] ${response.status}: $reason" }
            error("[patchListSlotStaffsEarlyLeaveCount] ${response.status}: $reason")
        }
    }

    override suspend fun patchListSlotStaffsRequired(
        namespace: String,
        id: Long,
        staffsRequired: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = staffsRequired.toByte()
        val response = http.client.patch("$url/api/$namespace/care/list-slot/staffs-required") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListSlotStaffsRequired] ${response.status}: $reason" }
            error("[patchListSlotStaffsRequired] ${response.status}: $reason")
        }
    }

    override suspend fun patchListSlotAvailability(
        namespace: String,
        id: Long,
        availability: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = availability.toByte()
        val response = http.client.patch("$url/api/$namespace/care/list-slot/availability") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListSlotAvailability] ${response.status}: $reason" }
            error("[patchListSlotAvailability] ${response.status}: $reason")
        }
    }

    override suspend fun patchListSlotSlotType(
        namespace: String,
        id: Long,
        slotType: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = slotType.toByte()
        val response = http.client.patch("$url/api/$namespace/care/list-slot/slot-type") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListSlotSlotType] ${response.status}: $reason" }
            error("[patchListSlotSlotType] ${response.status}: $reason")
        }
    }

    override suspend fun patchListSlotGender(
        namespace: String,
        id: Long,
        gender: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = gender.toByte()
        val response = http.client.patch("$url/api/$namespace/care/list-slot/gender") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListSlotGender] ${response.status}: $reason" }
            error("[patchListSlotGender] ${response.status}: $reason")
        }
    }

    override suspend fun listWeight(
        namespace: String,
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
        val response = http.client.get("$url/api/$namespace/care/list-weight") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[listWeight] ${response.status}: $reason" }
            error("[listWeight] ${response.status}: $reason")
        }
        return CareListWeightRef(response.readRawBytes())
    }

    override suspend fun createListWeight(
        namespace: String,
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
        val response = http.client.post("$url/api/$namespace/care/list-weight") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[createListWeight] ${response.status}: $reason" }
            error("[createListWeight] ${response.status}: $reason")
        }
        return CareListWeightRef(response.readRawBytes())
    }

    override suspend fun updateListWeight(
        namespace: String,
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
        val response = http.client.put("$url/api/$namespace/care/list-weight") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[updateListWeight] ${response.status}: $reason" }
            error("[updateListWeight] ${response.status}: $reason")
        }
    }

    override suspend fun patchListWeightWeightPenaltyUncoveredHighPriorityMultiplier(
        namespace: String,
        id: Long,
        weightPenaltyUncoveredHighPriorityMultiplier: Double,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, weightPenaltyUncoveredHighPriorityMultiplier.toRawBits())
        val response = http.client.patch("$url/api/$namespace/care/list-weight/weight-penalty-uncovered-high-priority-multiplier") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListWeightWeightPenaltyUncoveredHighPriorityMultiplier] ${response.status}: $reason" }
            error("[patchListWeightWeightPenaltyUncoveredHighPriorityMultiplier] ${response.status}: $reason")
        }
    }

    override suspend fun patchListWeightWeightMinSameClientGapMins(
        namespace: String,
        id: Long,
        weightMinSameClientGapMins: Int,
    ) {
        val body = ByteArray(12)
        body.writeLongLe(0, id)
        body.writeIntLe(8, weightMinSameClientGapMins)
        val response = http.client.patch("$url/api/$namespace/care/list-weight/weight-min-same-client-gap-mins") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListWeightWeightMinSameClientGapMins] ${response.status}: $reason" }
            error("[patchListWeightWeightMinSameClientGapMins] ${response.status}: $reason")
        }
    }

    override suspend fun patchListWeightWeightPenaltyNonPreferredWorker(
        namespace: String,
        id: Long,
        weightPenaltyNonPreferredWorker: Int,
    ) {
        val body = ByteArray(12)
        body.writeLongLe(0, id)
        body.writeIntLe(8, weightPenaltyNonPreferredWorker)
        val response = http.client.patch("$url/api/$namespace/care/list-weight/weight-penalty-non-preferred-worker") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListWeightWeightPenaltyNonPreferredWorker] ${response.status}: $reason" }
            error("[patchListWeightWeightPenaltyNonPreferredWorker] ${response.status}: $reason")
        }
    }

    override suspend fun patchListWeightWeightPenaltyPartialDoubleUp(
        namespace: String,
        id: Long,
        weightPenaltyPartialDoubleUp: Int,
    ) {
        val body = ByteArray(12)
        body.writeLongLe(0, id)
        body.writeIntLe(8, weightPenaltyPartialDoubleUp)
        val response = http.client.patch("$url/api/$namespace/care/list-weight/weight-penalty-partial-double-up") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListWeightWeightPenaltyPartialDoubleUp] ${response.status}: $reason" }
            error("[patchListWeightWeightPenaltyPartialDoubleUp] ${response.status}: $reason")
        }
    }

    override suspend fun patchListWeightWeightPenaltyPerMinuteEarlyLeave(
        namespace: String,
        id: Long,
        weightPenaltyPerMinuteEarlyLeave: Int,
    ) {
        val body = ByteArray(12)
        body.writeLongLe(0, id)
        body.writeIntLe(8, weightPenaltyPerMinuteEarlyLeave)
        val response = http.client.patch("$url/api/$namespace/care/list-weight/weight-penalty-per-minute-early-leave") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListWeightWeightPenaltyPerMinuteEarlyLeave] ${response.status}: $reason" }
            error("[patchListWeightWeightPenaltyPerMinuteEarlyLeave] ${response.status}: $reason")
        }
    }

    override suspend fun patchListWeightWeightPenaltyPerMinuteLate(
        namespace: String,
        id: Long,
        weightPenaltyPerMinuteLate: Int,
    ) {
        val body = ByteArray(12)
        body.writeLongLe(0, id)
        body.writeIntLe(8, weightPenaltyPerMinuteLate)
        val response = http.client.patch("$url/api/$namespace/care/list-weight/weight-penalty-per-minute-late") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListWeightWeightPenaltyPerMinuteLate] ${response.status}: $reason" }
            error("[patchListWeightWeightPenaltyPerMinuteLate] ${response.status}: $reason")
        }
    }

    override suspend fun patchListWeightWeightPenaltyPerMinutePermissionedStretch(
        namespace: String,
        id: Long,
        weightPenaltyPerMinutePermissionedStretch: Int,
    ) {
        val body = ByteArray(12)
        body.writeLongLe(0, id)
        body.writeIntLe(8, weightPenaltyPerMinutePermissionedStretch)
        val response = http.client.patch("$url/api/$namespace/care/list-weight/weight-penalty-per-minute-permissioned-stretch") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListWeightWeightPenaltyPerMinutePermissionedStretch] ${response.status}: $reason" }
            error("[patchListWeightWeightPenaltyPerMinutePermissionedStretch] ${response.status}: $reason")
        }
    }

    override suspend fun patchListWeightWeightPenaltyPerMinuteStartMoved(
        namespace: String,
        id: Long,
        weightPenaltyPerMinuteStartMoved: Int,
    ) {
        val body = ByteArray(12)
        body.writeLongLe(0, id)
        body.writeIntLe(8, weightPenaltyPerMinuteStartMoved)
        val response = http.client.patch("$url/api/$namespace/care/list-weight/weight-penalty-per-minute-start-moved") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListWeightWeightPenaltyPerMinuteStartMoved] ${response.status}: $reason" }
            error("[patchListWeightWeightPenaltyPerMinuteStartMoved] ${response.status}: $reason")
        }
    }

    override suspend fun patchListWeightWeightPenaltyPerMinuteTravel(
        namespace: String,
        id: Long,
        weightPenaltyPerMinuteTravel: Int,
    ) {
        val body = ByteArray(12)
        body.writeLongLe(0, id)
        body.writeIntLe(8, weightPenaltyPerMinuteTravel)
        val response = http.client.patch("$url/api/$namespace/care/list-weight/weight-penalty-per-minute-travel") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListWeightWeightPenaltyPerMinuteTravel] ${response.status}: $reason" }
            error("[patchListWeightWeightPenaltyPerMinuteTravel] ${response.status}: $reason")
        }
    }

    override suspend fun patchListWeightWeightPenaltyPerTaxiJourney(
        namespace: String,
        id: Long,
        weightPenaltyPerTaxiJourney: Int,
    ) {
        val body = ByteArray(12)
        body.writeLongLe(0, id)
        body.writeIntLe(8, weightPenaltyPerTaxiJourney)
        val response = http.client.patch("$url/api/$namespace/care/list-weight/weight-penalty-per-taxi-journey") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListWeightWeightPenaltyPerTaxiJourney] ${response.status}: $reason" }
            error("[patchListWeightWeightPenaltyPerTaxiJourney] ${response.status}: $reason")
        }
    }

    override suspend fun patchListWeightWeightPenaltyUncoveredVisit(
        namespace: String,
        id: Long,
        weightPenaltyUncoveredVisit: Int,
    ) {
        val body = ByteArray(12)
        body.writeLongLe(0, id)
        body.writeIntLe(8, weightPenaltyUncoveredVisit)
        val response = http.client.patch("$url/api/$namespace/care/list-weight/weight-penalty-uncovered-visit") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListWeightWeightPenaltyUncoveredVisit] ${response.status}: $reason" }
            error("[patchListWeightWeightPenaltyUncoveredVisit] ${response.status}: $reason")
        }
    }

    override suspend fun listShift(
        namespace: String,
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
        val response = http.client.get("$url/api/$namespace/care/list-shift") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[listShift] ${response.status}: $reason" }
            error("[listShift] ${response.status}: $reason")
        }
        return CareListShiftRef(response.readRawBytes())
    }

    override suspend fun createListShift(
        namespace: String,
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
        val response = http.client.post("$url/api/$namespace/care/list-shift") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[createListShift] ${response.status}: $reason" }
            error("[createListShift] ${response.status}: $reason")
        }
        return CareListShiftRef(response.readRawBytes())
    }

    override suspend fun updateListShift(
        namespace: String,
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
        val response = http.client.put("$url/api/$namespace/care/list-shift") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[updateListShift] ${response.status}: $reason" }
            error("[updateListShift] ${response.status}: $reason")
        }
    }

    override suspend fun patchListShiftRotaId(
        namespace: String,
        id: Long,
        rotaId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, rotaId)
        val response = http.client.patch("$url/api/$namespace/care/list-shift/rota-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListShiftRotaId] ${response.status}: $reason" }
            error("[patchListShiftRotaId] ${response.status}: $reason")
        }
    }

    override suspend fun patchListShiftStaffId(
        namespace: String,
        id: Long,
        staffId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, staffId)
        val response = http.client.patch("$url/api/$namespace/care/list-shift/staff-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListShiftStaffId] ${response.status}: $reason" }
            error("[patchListShiftStaffId] ${response.status}: $reason")
        }
    }

    override suspend fun patchListShiftSlotId(
        namespace: String,
        id: Long,
        slotId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, slotId)
        val response = http.client.patch("$url/api/$namespace/care/list-shift/slot-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListShiftSlotId] ${response.status}: $reason" }
            error("[patchListShiftSlotId] ${response.status}: $reason")
        }
    }

    override suspend fun patchListShiftStartTime(
        namespace: String,
        id: Long,
        startTime: UInt,
    ) {
        val body = ByteArray(12)
        body.writeLongLe(0, id)
        body.writeIntLe(8, startTime.toInt())
        val response = http.client.patch("$url/api/$namespace/care/list-shift/start-time") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListShiftStartTime] ${response.status}: $reason" }
            error("[patchListShiftStartTime] ${response.status}: $reason")
        }
    }

    override suspend fun patchListShiftEndTime(
        namespace: String,
        id: Long,
        endTime: UInt,
    ) {
        val body = ByteArray(12)
        body.writeLongLe(0, id)
        body.writeIntLe(8, endTime.toInt())
        val response = http.client.patch("$url/api/$namespace/care/list-shift/end-time") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListShiftEndTime] ${response.status}: $reason" }
            error("[patchListShiftEndTime] ${response.status}: $reason")
        }
    }

    override suspend fun patchListShiftStatus(
        namespace: String,
        id: Long,
        status: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = status.toByte()
        val response = http.client.patch("$url/api/$namespace/care/list-shift/status") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListShiftStatus] ${response.status}: $reason" }
            error("[patchListShiftStatus] ${response.status}: $reason")
        }
    }

    override suspend fun listTravel(
        namespace: String,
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
        val response = http.client.get("$url/api/$namespace/care/list-travel") {
            header("filter", filter.toHexString())
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[listTravel] ${response.status}: $reason" }
            error("[listTravel] ${response.status}: $reason")
        }
        return CareListTravelRef(response.readRawBytes())
    }

    override suspend fun createListTravel(
        namespace: String,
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
        val response = http.client.post("$url/api/$namespace/care/list-travel") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[createListTravel] ${response.status}: $reason" }
            error("[createListTravel] ${response.status}: $reason")
        }
        return CareListTravelRef(response.readRawBytes())
    }

    override suspend fun updateListTravel(
        namespace: String,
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
        val response = http.client.put("$url/api/$namespace/care/list-travel") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[updateListTravel] ${response.status}: $reason" }
            error("[updateListTravel] ${response.status}: $reason")
        }
    }

    override suspend fun patchListTravelFromUserId(
        namespace: String,
        id: Long,
        fromUserId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, fromUserId)
        val response = http.client.patch("$url/api/$namespace/care/list-travel/from-user-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListTravelFromUserId] ${response.status}: $reason" }
            error("[patchListTravelFromUserId] ${response.status}: $reason")
        }
    }

    override suspend fun patchListTravelToUserId(
        namespace: String,
        id: Long,
        toUserId: Long,
    ) {
        val body = ByteArray(16)
        body.writeLongLe(0, id)
        body.writeLongLe(8, toUserId)
        val response = http.client.patch("$url/api/$namespace/care/list-travel/to-user-id") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListTravelToUserId] ${response.status}: $reason" }
            error("[patchListTravelToUserId] ${response.status}: $reason")
        }
    }

    override suspend fun patchListTravelCar(
        namespace: String,
        id: Long,
        car: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = car.toByte()
        val response = http.client.patch("$url/api/$namespace/care/list-travel/car") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListTravelCar] ${response.status}: $reason" }
            error("[patchListTravelCar] ${response.status}: $reason")
        }
    }

    override suspend fun patchListTravelBike(
        namespace: String,
        id: Long,
        bike: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = bike.toByte()
        val response = http.client.patch("$url/api/$namespace/care/list-travel/bike") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListTravelBike] ${response.status}: $reason" }
            error("[patchListTravelBike] ${response.status}: $reason")
        }
    }

    override suspend fun patchListTravelWalk(
        namespace: String,
        id: Long,
        walk: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = walk.toByte()
        val response = http.client.patch("$url/api/$namespace/care/list-travel/walk") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListTravelWalk] ${response.status}: $reason" }
            error("[patchListTravelWalk] ${response.status}: $reason")
        }
    }

    override suspend fun patchListTravelTransit(
        namespace: String,
        id: Long,
        transit: UByte,
    ) {
        val body = ByteArray(9)
        body.writeLongLe(0, id)
        body[8] = transit.toByte()
        val response = http.client.patch("$url/api/$namespace/care/list-travel/transit") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[patchListTravelTransit] ${response.status}: $reason" }
            error("[patchListTravelTransit] ${response.status}: $reason")
        }
    }

    override suspend fun listNearbyShift(
        namespace: String,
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
        val response = http.client.post("$url/api/$namespace/care/list-nearby-shift") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[listNearbyShift] ${response.status}: $reason" }
            error("[listNearbyShift] ${response.status}: $reason")
        }
        return response.bodyAsText()
    }

    override suspend fun validateRota(
        namespace: String,
        save: UByte,
    ): ByteArray {
        val body = ByteArray(64)
        body[0] = save.toByte()
        val response = http.client.post("$url/api/$namespace/care/validate-rota") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[validateRota] ${response.status}: $reason" }
            error("[validateRota] ${response.status}: $reason")
        }
        return response.readRawBytes()
    }

    override suspend fun aiRota(
        namespace: String,
        assetId: Long,
        rotaId: Long,
        availability: UByte,
    ): ByteArray {
        val body = ByteArray(64)
        body.writeLongLe(0, assetId)
        body.writeLongLe(8, rotaId)
        body[16] = availability.toByte()
        val response = http.client.post("$url/api/$namespace/care/ai-rota") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[aiRota] ${response.status}: $reason" }
            error("[aiRota] ${response.status}: $reason")
        }
        return response.readRawBytes()
    }

    override suspend fun aiClockIn(
        namespace: String,
        postId: Long,
        shiftId: Long,
        lat: Double,
        lon: Double,
        photoAssetId: Long,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, postId)
        body.writeLongLe(8, shiftId)
        body.writeLongLe(16, lat.toRawBits())
        body.writeLongLe(24, lon.toRawBits())
        body.writeLongLe(32, photoAssetId)
        val response = http.client.post("$url/api/$namespace/care/ai-clock-in") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[aiClockIn] ${response.status}: $reason" }
            error("[aiClockIn] ${response.status}: $reason")
        }
    }

    override suspend fun aiClockOut(
        namespace: String,
        postId: Long,
        shiftId: Long,
        lat: Double,
        lon: Double,
        photoAssetId: Long,
    ) {
        val body = ByteArray(64)
        body.writeLongLe(0, postId)
        body.writeLongLe(8, shiftId)
        body.writeLongLe(16, lat.toRawBits())
        body.writeLongLe(24, lon.toRawBits())
        body.writeLongLe(32, photoAssetId)
        val response = http.client.post("$url/api/$namespace/care/ai-clock-out") {
            contentType(ContentType.Application.OctetStream)
            setBody(body)
        }
        if (!response.status.isSuccess()) {
            val reason = response.bodyAsText()
            log.e { "[aiClockOut] ${response.status}: $reason" }
            error("[aiClockOut] ${response.status}: $reason")
        }
    }
}
