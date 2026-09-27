package market.femi.services

import io.ktor.client.call.body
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
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.put
import market.femi.models.CareListShiftRef
import market.femi.models.CareListDocRef
import market.femi.models.CareSolveRotaRef
import market.femi.models.CareListMyRotaShiftRef
import market.femi.models.CareListRotaRef
import market.femi.models.CareListHolidayRef
import market.femi.models.CareListNearbyShiftRef
import market.femi.models.CareListSlotRef
import market.femi.models.CareListWeightRef
import market.femi.models.CareListWhitelistRef
import market.femi.models.CareListWhitelistsRef
import market.femi.models.RotaRef
import market.femi.models.WhitelistRef
import market.femi.models.CareGetMyRotaRef
import market.femi.models.CareGetOrgRotaShiftsRef
import market.femi.models.CareGetOrgShiftsRef
import market.femi.models.CareGetOrgWhitelistsRef
import market.femi.models.CareGetServiceUserShiftsRef
import market.femi.models.CareUpdateShiftStatusRef
import market.femi.models.CARE_LIST_DOC_RECORD_STRIDE
import market.femi.models.CARE_LIST_HOLIDAY_RECORD_STRIDE
import market.femi.models.CARE_LIST_ROTA_RECORD_STRIDE
import market.femi.models.CARE_LIST_SHIFT_RECORD_STRIDE
import market.femi.models.CARE_LIST_SLOT_RECORD_STRIDE
import market.femi.models.CARE_LIST_WEIGHT_RECORD_STRIDE
import market.femi.models.CARE_LIST_WHITELIST_RECORD_STRIDE
import market.femi.models.writeIntLe
import market.femi.models.writeLongLe
import market.femi.models.writeShortLe
import market.femi.models.writeText

@Serializable
data class CandidateName(
    val id: Int,
    @SerialName("candidate_id") val candidateId: String,
    @SerialName("first_name") val firstName: String,
    @SerialName("last_name") val lastName: String,
    @SerialName("created_at") val createdAt: String,
)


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
        const val OPS_SECOND3_EQ: ULong = 0x40uL
        const val OPS_SECOND3_GT: ULong = 0x80uL
        const val OPS_SECOND3_GTE: ULong = 0xC0uL
        const val OPS_SECOND3_LT: ULong = 0x100uL
        const val OPS_SECOND3_LTE: ULong = 0x140uL
        const val OPS_NOTE_EQ: ULong = 0x200uL
        const val OPS_NOTE_STARTS_WITH: ULong = 0xC00uL
        const val OPS_NOTE_CONTAINS: ULong = 0xE00uL
    }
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
    }

fun createRealCareService(kv: KvService, http: HttpService): CareService = RealCareService(kv, http)

class RealCareService(
    private val kv: KvService,
    private val http: HttpService,
    private val log: LogService = createRealLogService("RealCareService"),
    private val url: String = "${kv.apiUrl}/api/care",
) : CareService {

    }
