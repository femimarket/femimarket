//package market.femi.services
//
//import market.femi.models.CareListTaskRef
//import market.femi.models.CARE_LIST_TASK_TASK_TYPE_CETRIZINE_10MG_TABS
//import market.femi.models.CARE_LIST_TASK_TASK_TYPE_THIAMINE_100MG
//import market.femi.models.CARE_LIST_TASK_TASK_TYPE_LANSOPRAZOLE_30MG
//import market.femi.models.CARE_LIST_TASK_TASK_TYPE_CODYDRAMOL
//import market.femi.models.CARE_LIST_TASK_TASK_TYPE_LAMOTRIGINE
//import market.femi.models.CARE_LIST_TASK_TASK_TYPE_VALACICLOVIR_500MG
//import market.femi.models.CARE_LIST_TASK_OP_NONE
//import market.femi.models.CARE_LIST_TASK_OP_EQ
//import market.femi.models.CARE_LIST_TASK_OP_GT
//import market.femi.models.CARE_LIST_TASK_OP_GTE
//import market.femi.models.CARE_LIST_TASK_OP_LT
//import market.femi.models.CARE_LIST_TASK_OP_LTE
//import market.femi.models.CARE_LIST_TASK_FIELD_ID
//import market.femi.models.CARE_LIST_TASK_FIELD_USER_ID
//import market.femi.models.CARE_LIST_TASK_FIELD_SLOT_ID
//import market.femi.models.CARE_LIST_TASK_FIELD_TASK_TYPE
//import market.femi.models.CareListDocRef
//import market.femi.models.CARE_LIST_DOC_DOC_TYPE_SLOT
//import market.femi.models.CARE_LIST_DOC_OP_NONE
//import market.femi.models.CARE_LIST_DOC_OP_EQ
//import market.femi.models.CARE_LIST_DOC_OP_GT
//import market.femi.models.CARE_LIST_DOC_OP_GTE
//import market.femi.models.CARE_LIST_DOC_OP_LT
//import market.femi.models.CARE_LIST_DOC_OP_LTE
//import market.femi.models.CARE_LIST_DOC_FIELD_ID
//import market.femi.models.CARE_LIST_DOC_FIELD_USER_ID
//import market.femi.models.CARE_LIST_DOC_FIELD_B_ID
//import market.femi.models.CARE_LIST_DOC_FIELD_DOC_TYPE
//import market.femi.models.CareListRotaRef
//import market.femi.models.CARE_LIST_ROTA_OP_NONE
//import market.femi.models.CARE_LIST_ROTA_OP_EQ
//import market.femi.models.CARE_LIST_ROTA_OP_GT
//import market.femi.models.CARE_LIST_ROTA_OP_GTE
//import market.femi.models.CARE_LIST_ROTA_OP_LT
//import market.femi.models.CARE_LIST_ROTA_OP_LTE
//import market.femi.models.CARE_LIST_ROTA_FIELD_ID
//import market.femi.models.CARE_LIST_ROTA_FIELD_USER_ID
//import market.femi.models.CARE_LIST_ROTA_FIELD_TIMESTAMP
//import market.femi.models.CareListWhitelistRef
//import market.femi.models.CARE_LIST_WHITELIST_B_KIND_SHIFT
//import market.femi.models.CARE_LIST_WHITELIST_B_KIND_STAFF
//import market.femi.models.CARE_LIST_WHITELIST_OP_NONE
//import market.femi.models.CARE_LIST_WHITELIST_OP_EQ
//import market.femi.models.CARE_LIST_WHITELIST_OP_GT
//import market.femi.models.CARE_LIST_WHITELIST_OP_GTE
//import market.femi.models.CARE_LIST_WHITELIST_OP_LT
//import market.femi.models.CARE_LIST_WHITELIST_OP_LTE
//import market.femi.models.CARE_LIST_WHITELIST_FIELD_ID
//import market.femi.models.CARE_LIST_WHITELIST_FIELD_STAFF_ID
//import market.femi.models.CARE_LIST_WHITELIST_FIELD_B_ID
//import market.femi.models.CARE_LIST_WHITELIST_FIELD_B_KIND
//import market.femi.models.CareListHolidayRef
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_MONDAY_MORNING
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_MONDAY_LUNCH
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_MONDAY_TEA
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_MONDAY_EVENING
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_MONDAY_NIGHT
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_TUESDAY_MORNING
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_TUESDAY_LUNCH
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_TUESDAY_TEA
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_TUESDAY_EVENING
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_TUESDAY_NIGHT
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_WEDNESDAY_MORNING
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_WEDNESDAY_LUNCH
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_WEDNESDAY_TEA
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_WEDNESDAY_EVENING
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_WEDNESDAY_NIGHT
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_THURSDAY_MORNING
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_THURSDAY_LUNCH
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_THURSDAY_TEA
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_THURSDAY_EVENING
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_THURSDAY_NIGHT
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_FRIDAY_MORNING
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_FRIDAY_LUNCH
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_FRIDAY_TEA
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_FRIDAY_EVENING
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_FRIDAY_NIGHT
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_SATURDAY_MORNING
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_SATURDAY_LUNCH
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_SATURDAY_TEA
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_SATURDAY_EVENING
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_SATURDAY_NIGHT
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_SUNDAY_MORNING
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_SUNDAY_LUNCH
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_SUNDAY_TEA
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_SUNDAY_EVENING
//import market.femi.models.CARE_LIST_HOLIDAY_AVAILABILITY_SUNDAY_NIGHT
//import market.femi.models.CARE_LIST_HOLIDAY_OP_NONE
//import market.femi.models.CARE_LIST_HOLIDAY_OP_EQ
//import market.femi.models.CARE_LIST_HOLIDAY_OP_GT
//import market.femi.models.CARE_LIST_HOLIDAY_OP_GTE
//import market.femi.models.CARE_LIST_HOLIDAY_OP_LT
//import market.femi.models.CARE_LIST_HOLIDAY_OP_LTE
//import market.femi.models.CARE_LIST_HOLIDAY_OP_STARTS_WITH
//import market.femi.models.CARE_LIST_HOLIDAY_OP_CONTAINS
//import market.femi.models.CARE_LIST_HOLIDAY_FIELD_ID
//import market.femi.models.CARE_LIST_HOLIDAY_FIELD_STAFF_ID
//import market.femi.models.CARE_LIST_HOLIDAY_FIELD_AVAILABILITY
//import market.femi.models.CARE_LIST_HOLIDAY_FIELD_IS_ON
//import market.femi.models.CARE_LIST_HOLIDAY_FIELD_REASON
//import market.femi.models.CareListSlotRef
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_MONDAY_MORNING
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_MONDAY_LUNCH
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_MONDAY_TEA
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_MONDAY_EVENING
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_MONDAY_NIGHT
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_TUESDAY_MORNING
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_TUESDAY_LUNCH
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_TUESDAY_TEA
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_TUESDAY_EVENING
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_TUESDAY_NIGHT
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_WEDNESDAY_MORNING
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_WEDNESDAY_LUNCH
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_WEDNESDAY_TEA
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_WEDNESDAY_EVENING
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_WEDNESDAY_NIGHT
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_THURSDAY_MORNING
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_THURSDAY_LUNCH
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_THURSDAY_TEA
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_THURSDAY_EVENING
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_THURSDAY_NIGHT
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_FRIDAY_MORNING
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_FRIDAY_LUNCH
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_FRIDAY_TEA
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_FRIDAY_EVENING
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_FRIDAY_NIGHT
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_SATURDAY_MORNING
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_SATURDAY_LUNCH
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_SATURDAY_TEA
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_SATURDAY_EVENING
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_SATURDAY_NIGHT
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_SUNDAY_MORNING
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_SUNDAY_LUNCH
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_SUNDAY_TEA
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_SUNDAY_EVENING
//import market.femi.models.CARE_LIST_SLOT_AVAILABILITY_SUNDAY_NIGHT
//import market.femi.models.CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_BREAKFAST30
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_BREAKFAST45
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_BREAKFAST60
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_LUNCH30
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_LUNCH45
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_LUNCH60
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_TEA30
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_TEA45
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_TEA60
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_BEDTIME30
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_BEDTIME45
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_BEDTIME60
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_LONG_HOURS
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_WAKING_NIGHT
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_LIVE_IN
//import market.femi.models.CARE_LIST_SLOT_GENDER_FEMALE
//import market.femi.models.CARE_LIST_SLOT_GENDER_MALE
//import market.femi.models.CARE_LIST_SLOT_OP_NONE
//import market.femi.models.CARE_LIST_SLOT_OP_EQ
//import market.femi.models.CARE_LIST_SLOT_OP_GT
//import market.femi.models.CARE_LIST_SLOT_OP_GTE
//import market.femi.models.CARE_LIST_SLOT_OP_LT
//import market.femi.models.CARE_LIST_SLOT_OP_LTE
//import market.femi.models.CARE_LIST_SLOT_FIELD_ID
//import market.femi.models.CARE_LIST_SLOT_FIELD_USER_ID
//import market.femi.models.CARE_LIST_SLOT_FIELD_START_TIME
//import market.femi.models.CARE_LIST_SLOT_FIELD_END_TIME
//import market.femi.models.CARE_LIST_SLOT_FIELD_DURATION_MINS
//import market.femi.models.CARE_LIST_SLOT_FIELD_EARLIEST_START
//import market.femi.models.CARE_LIST_SLOT_FIELD_LATEST_START
//import market.femi.models.CARE_LIST_SLOT_FIELD_IDEAL_START
//import market.femi.models.CARE_LIST_SLOT_FIELD_PERMISSIONED_FROM
//import market.femi.models.CARE_LIST_SLOT_FIELD_PERMISSIONED_TO
//import market.femi.models.CARE_LIST_SLOT_FIELD_WEIGHT
//import market.femi.models.CARE_LIST_SLOT_FIELD_MAX_LATE_MINS
//import market.femi.models.CARE_LIST_SLOT_FIELD_MAX_EARLY_LEAVE_MIN
//import market.femi.models.CARE_LIST_SLOT_FIELD_STAFFS_EARLY_LEAVE_COUNT
//import market.femi.models.CARE_LIST_SLOT_FIELD_STAFFS_REQUIRED
//import market.femi.models.CARE_LIST_SLOT_FIELD_AVAILABILITY
//import market.femi.models.CARE_LIST_SLOT_FIELD_SLOT_TYPE
//import market.femi.models.CARE_LIST_SLOT_FIELD_GENDER
//import market.femi.models.CareListWeightRef
//import market.femi.models.CARE_LIST_WEIGHT_OP_NONE
//import market.femi.models.CARE_LIST_WEIGHT_OP_EQ
//import market.femi.models.CARE_LIST_WEIGHT_OP_GT
//import market.femi.models.CARE_LIST_WEIGHT_OP_GTE
//import market.femi.models.CARE_LIST_WEIGHT_OP_LT
//import market.femi.models.CARE_LIST_WEIGHT_OP_LTE
//import market.femi.models.CARE_LIST_WEIGHT_FIELD_ID
//import market.femi.models.CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_UNCOVERED_HIGH_PRIORITY_MULTIPLIER
//import market.femi.models.CARE_LIST_WEIGHT_FIELD_WEIGHT_MIN_SAME_CLIENT_GAP_MINS
//import market.femi.models.CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_NON_PREFERRED_WORKER
//import market.femi.models.CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PARTIAL_DOUBLE_UP
//import market.femi.models.CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PER_MINUTE_EARLY_LEAVE
//import market.femi.models.CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PER_MINUTE_LATE
//import market.femi.models.CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PER_MINUTE_PERMISSIONED_STRETCH
//import market.femi.models.CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PER_MINUTE_START_MOVED
//import market.femi.models.CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PER_MINUTE_TRAVEL
//import market.femi.models.CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PER_TAXI_JOURNEY
//import market.femi.models.CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_UNCOVERED_VISIT
//import market.femi.models.CareListShiftRef
//import market.femi.models.CARE_LIST_SHIFT_STATUS_FALSE
//import market.femi.models.CARE_LIST_SHIFT_STATUS_TRUE
//import market.femi.models.CARE_LIST_SHIFT_OP_NONE
//import market.femi.models.CARE_LIST_SHIFT_OP_EQ
//import market.femi.models.CARE_LIST_SHIFT_OP_GT
//import market.femi.models.CARE_LIST_SHIFT_OP_GTE
//import market.femi.models.CARE_LIST_SHIFT_OP_LT
//import market.femi.models.CARE_LIST_SHIFT_OP_LTE
//import market.femi.models.CARE_LIST_SHIFT_FIELD_ID
//import market.femi.models.CARE_LIST_SHIFT_FIELD_ROTA_ID
//import market.femi.models.CARE_LIST_SHIFT_FIELD_STAFF_ID
//import market.femi.models.CARE_LIST_SHIFT_FIELD_SLOT_ID
//import market.femi.models.CARE_LIST_SHIFT_FIELD_START_TIME
//import market.femi.models.CARE_LIST_SHIFT_FIELD_END_TIME
//import market.femi.models.CARE_LIST_SHIFT_FIELD_STATUS
//import market.femi.models.CARE_LIST_SHIFT_FIELD_CLOCK_IN
//import market.femi.models.CARE_LIST_SHIFT_FIELD_CLOCK_OUT
//import market.femi.models.CARE_LIST_SHIFT_FIELD_RATING
//import market.femi.models.CareListTravelRef
//import market.femi.models.CARE_LIST_TRAVEL_OP_NONE
//import market.femi.models.CARE_LIST_TRAVEL_OP_EQ
//import market.femi.models.CARE_LIST_TRAVEL_OP_GT
//import market.femi.models.CARE_LIST_TRAVEL_OP_GTE
//import market.femi.models.CARE_LIST_TRAVEL_OP_LT
//import market.femi.models.CARE_LIST_TRAVEL_OP_LTE
//import market.femi.models.CARE_LIST_TRAVEL_FIELD_ID
//import market.femi.models.CARE_LIST_TRAVEL_FIELD_FROM_USER_ID
//import market.femi.models.CARE_LIST_TRAVEL_FIELD_TO_USER_ID
//import market.femi.models.CARE_LIST_TRAVEL_FIELD_CAR
//import market.femi.models.CARE_LIST_TRAVEL_FIELD_BIKE
//import market.femi.models.CARE_LIST_TRAVEL_FIELD_WALK
//import market.femi.models.CARE_LIST_TRAVEL_FIELD_TRANSIT
//import market.femi.models.CareListNearbyShiftRef
//import market.femi.models.CareValidateRotaRef
//import market.femi.models.CARE_VALIDATE_ROTA_SAVE_FALSE
//import market.femi.models.CARE_VALIDATE_ROTA_SAVE_TRUE
//import market.femi.models.CareAiRotaRef
//import market.femi.models.CareAiClockInRef
//import market.femi.models.CareAiClockOutRef
//import market.femi.models.ChatListPostRef
//import market.femi.models.CHAT_LIST_POST_POST_TYPE_CLOCK_IN
//import market.femi.models.CHAT_LIST_POST_POST_TYPE_CLOCK_OUT
//import market.femi.models.CHAT_LIST_POST_POST_TYPE_ROTA
//import market.femi.models.CHAT_LIST_POST_POST_TYPE_STAFF
//import market.femi.models.CHAT_LIST_POST_OP_NONE
//import market.femi.models.CHAT_LIST_POST_OP_EQ
//import market.femi.models.CHAT_LIST_POST_OP_GT
//import market.femi.models.CHAT_LIST_POST_OP_GTE
//import market.femi.models.CHAT_LIST_POST_OP_LT
//import market.femi.models.CHAT_LIST_POST_OP_LTE
//import market.femi.models.CHAT_LIST_POST_FIELD_ID
//import market.femi.models.CHAT_LIST_POST_FIELD_USER_ID
//import market.femi.models.CHAT_LIST_POST_FIELD_POST_TYPE
//import market.femi.models.CHAT_LIST_POST_FIELD_TIMESTAMP
//import market.femi.models.ChatListReplyRef
//import market.femi.models.CHAT_LIST_REPLY_OP_NONE
//import market.femi.models.CHAT_LIST_REPLY_OP_EQ
//import market.femi.models.CHAT_LIST_REPLY_OP_GT
//import market.femi.models.CHAT_LIST_REPLY_OP_GTE
//import market.femi.models.CHAT_LIST_REPLY_OP_LT
//import market.femi.models.CHAT_LIST_REPLY_OP_LTE
//import market.femi.models.CHAT_LIST_REPLY_FIELD_ID
//import market.femi.models.CHAT_LIST_REPLY_FIELD_POST_ID
//import market.femi.models.CHAT_LIST_REPLY_FIELD_USER_ID
//import market.femi.models.CHAT_LIST_REPLY_FIELD_ASSET_ID
//import market.femi.models.ChatListReadRef
//import market.femi.models.CHAT_LIST_READ_OP_NONE
//import market.femi.models.CHAT_LIST_READ_OP_EQ
//import market.femi.models.CHAT_LIST_READ_OP_GT
//import market.femi.models.CHAT_LIST_READ_OP_GTE
//import market.femi.models.CHAT_LIST_READ_OP_LT
//import market.femi.models.CHAT_LIST_READ_OP_LTE
//import market.femi.models.CHAT_LIST_READ_FIELD_ID
//import market.femi.models.CHAT_LIST_READ_FIELD_USER_ID
//import market.femi.models.CHAT_LIST_READ_FIELD_POST_ID
//import market.femi.models.CHAT_LIST_READ_FIELD_TIMESTAMP
//import market.femi.models.ChatPinRef
//import market.femi.models.CHAT_PIN_OP_NONE
//import market.femi.models.CHAT_PIN_OP_EQ
//import market.femi.models.CHAT_PIN_OP_GT
//import market.femi.models.CHAT_PIN_OP_GTE
//import market.femi.models.CHAT_PIN_OP_LT
//import market.femi.models.CHAT_PIN_OP_LTE
//import market.femi.models.CHAT_PIN_FIELD_ID
//import market.femi.models.CHAT_PIN_FIELD_USER_ID
//import market.femi.models.CHAT_PIN_FIELD_POST_ID
//import market.femi.models.CHAT_PIN_FIELD_PINNED
//import market.femi.models.ChatReplyRef
//import market.femi.models.ChatListPostFilterRef
//import market.femi.models.GeoListGeoRef
//import market.femi.models.GEO_LIST_GEO_OP_NONE
//import market.femi.models.GEO_LIST_GEO_OP_EQ
//import market.femi.models.GEO_LIST_GEO_OP_GT
//import market.femi.models.GEO_LIST_GEO_OP_GTE
//import market.femi.models.GEO_LIST_GEO_OP_LT
//import market.femi.models.GEO_LIST_GEO_OP_LTE
//import market.femi.models.GEO_LIST_GEO_OP_STARTS_WITH
//import market.femi.models.GEO_LIST_GEO_OP_CONTAINS
//import market.femi.models.GEO_LIST_GEO_FIELD_ID
//import market.femi.models.GEO_LIST_GEO_FIELD_LAT
//import market.femi.models.GEO_LIST_GEO_FIELD_LONG
//import market.femi.models.GEO_LIST_GEO_FIELD_COUNTRY
//import market.femi.models.GEO_LIST_GEO_FIELD_POSTCODE
//import market.femi.models.GeoListTrackerRef
//import market.femi.models.GEO_LIST_TRACKER_OP_NONE
//import market.femi.models.GEO_LIST_TRACKER_OP_EQ
//import market.femi.models.GEO_LIST_TRACKER_OP_GT
//import market.femi.models.GEO_LIST_TRACKER_OP_GTE
//import market.femi.models.GEO_LIST_TRACKER_OP_LT
//import market.femi.models.GEO_LIST_TRACKER_OP_LTE
//import market.femi.models.GEO_LIST_TRACKER_FIELD_ID
//import market.femi.models.GEO_LIST_TRACKER_FIELD_USER_ID
//import market.femi.models.GEO_LIST_TRACKER_FIELD_LAT
//import market.femi.models.GEO_LIST_TRACKER_FIELD_LONG
//import market.femi.models.GEO_LIST_TRACKER_FIELD_TIMESTAMP
//import market.femi.models.AssetListFileRef
//import market.femi.models.ASSET_LIST_FILE_PERMISSION_OWNER
//import market.femi.models.ASSET_LIST_FILE_PERMISSION_STAFF
//import market.femi.models.ASSET_LIST_FILE_PERMISSION_PUBLIC
//import market.femi.models.ASSET_LIST_FILE_PERMISSION_PASSWORD
//import market.femi.models.ASSET_LIST_FILE_ASSET_TYPE_AUDIO
//import market.femi.models.ASSET_LIST_FILE_ASSET_TYPE_IMAGE
//import market.femi.models.ASSET_LIST_FILE_ASSET_TYPE_VIDEO
//import market.femi.models.ASSET_LIST_FILE_ASSET_TYPE_TEXT
//import market.femi.models.ASSET_LIST_FILE_ASSET_TYPE_APPLICATION
//import market.femi.models.ASSET_LIST_FILE_MIME_AUDIO_MP3
//import market.femi.models.ASSET_LIST_FILE_MIME_IMAGE_PNG
//import market.femi.models.ASSET_LIST_FILE_MIME_IMAGE_JPG
//import market.femi.models.ASSET_LIST_FILE_MIME_TEXT_PLAIN
//import market.femi.models.ASSET_LIST_FILE_MIME_APPLICATION_PDF
//import market.femi.models.ASSET_LIST_FILE_MIME_VIDEO_MP4
//import market.femi.models.ASSET_LIST_FILE_MIME_HCL
//import market.femi.models.ASSET_LIST_FILE_MIME_TEXT_HTML
//import market.femi.models.ASSET_LIST_FILE_OP_NONE
//import market.femi.models.ASSET_LIST_FILE_OP_EQ
//import market.femi.models.ASSET_LIST_FILE_OP_GT
//import market.femi.models.ASSET_LIST_FILE_OP_GTE
//import market.femi.models.ASSET_LIST_FILE_OP_LT
//import market.femi.models.ASSET_LIST_FILE_OP_LTE
//import market.femi.models.ASSET_LIST_FILE_FIELD_ID
//import market.femi.models.ASSET_LIST_FILE_FIELD_USER_ID
//import market.femi.models.ASSET_LIST_FILE_FIELD_ASSET_TYPE
//import market.femi.models.ASSET_LIST_FILE_FIELD_MIME
//import market.femi.models.ASSET_LIST_FILE_FIELD_PERMISSION
//import market.femi.models.MusicListLineRef
//import market.femi.models.MUSIC_LIST_LINE_OP_NONE
//import market.femi.models.MUSIC_LIST_LINE_OP_EQ
//import market.femi.models.MUSIC_LIST_LINE_OP_GT
//import market.femi.models.MUSIC_LIST_LINE_OP_GTE
//import market.femi.models.MUSIC_LIST_LINE_OP_LT
//import market.femi.models.MUSIC_LIST_LINE_OP_LTE
//import market.femi.models.MUSIC_LIST_LINE_FIELD_ID
//import market.femi.models.MUSIC_LIST_LINE_FIELD_ASSET_ID
//import market.femi.models.MusicListPartRef
//import market.femi.models.MUSIC_LIST_PART_OP_NONE
//import market.femi.models.MUSIC_LIST_PART_OP_EQ
//import market.femi.models.MUSIC_LIST_PART_OP_GT
//import market.femi.models.MUSIC_LIST_PART_OP_GTE
//import market.femi.models.MUSIC_LIST_PART_OP_LT
//import market.femi.models.MUSIC_LIST_PART_OP_LTE
//import market.femi.models.MUSIC_LIST_PART_FIELD_ID
//import market.femi.models.MUSIC_LIST_PART_FIELD_LINE_ID
//import market.femi.models.MUSIC_LIST_PART_FIELD_WORD_ID
//import market.femi.models.MusicListAnnotationRef
//import market.femi.models.MUSIC_LIST_ANNOTATION_ANNOTATION_TYPE_MEANING
//import market.femi.models.MUSIC_LIST_ANNOTATION_ANNOTATION_TYPE_GOAL
//import market.femi.models.MUSIC_LIST_ANNOTATION_OP_NONE
//import market.femi.models.MUSIC_LIST_ANNOTATION_OP_EQ
//import market.femi.models.MUSIC_LIST_ANNOTATION_OP_GT
//import market.femi.models.MUSIC_LIST_ANNOTATION_OP_GTE
//import market.femi.models.MUSIC_LIST_ANNOTATION_OP_LT
//import market.femi.models.MUSIC_LIST_ANNOTATION_OP_LTE
//import market.femi.models.MUSIC_LIST_ANNOTATION_OP_STARTS_WITH
//import market.femi.models.MUSIC_LIST_ANNOTATION_OP_CONTAINS
//import market.femi.models.MUSIC_LIST_ANNOTATION_FIELD_ID
//import market.femi.models.MUSIC_LIST_ANNOTATION_FIELD_LINE_ID
//import market.femi.models.MUSIC_LIST_ANNOTATION_FIELD_ANNOTATION_TYPE
//import market.femi.models.MUSIC_LIST_ANNOTATION_FIELD_VALUE
//import market.femi.models.MusicListGenreRef
//import market.femi.models.MUSIC_LIST_GENRE_OP_NONE
//import market.femi.models.MUSIC_LIST_GENRE_OP_EQ
//import market.femi.models.MUSIC_LIST_GENRE_OP_GT
//import market.femi.models.MUSIC_LIST_GENRE_OP_GTE
//import market.femi.models.MUSIC_LIST_GENRE_OP_LT
//import market.femi.models.MUSIC_LIST_GENRE_OP_LTE
//import market.femi.models.MUSIC_LIST_GENRE_OP_STARTS_WITH
//import market.femi.models.MUSIC_LIST_GENRE_OP_CONTAINS
//import market.femi.models.MUSIC_LIST_GENRE_FIELD_ID
//import market.femi.models.MUSIC_LIST_GENRE_FIELD_VALUE
//import market.femi.models.MusicExtractAssetRef
//import market.femi.models.MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_IMAGE
//import market.femi.models.MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_GENRE
//import market.femi.models.MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_LYRICS
//import market.femi.models.MUSIC_EXTRACT_ASSET_HEADER_SYLT
//import market.femi.models.MUSIC_EXTRACT_ASSET_HEADER_USLT
//import market.femi.models.MUSIC_EXTRACT_ASSET_SEPARATOR_LINE
//import market.femi.models.MUSIC_EXTRACT_ASSET_SEPARATOR_WORD
//import market.femi.models.MUSIC_EXTRACT_ASSET_SEPARATOR_PART
//import market.femi.models.MUSIC_EXTRACT_ASSET_LAST_END_MS
//import market.femi.models.GraphListLinkRef
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ANNOTATION_MEANING
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ANNOTATION_GOAL
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_MUSIC_LIST_LYRICS
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_MUSIC_LIST_LINE
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_LYRICS
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_GENRE
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_SONG_COVER
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CLOCK_IN
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CLOCK_OUT
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CARE_PLAN
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CHAT_REPLY
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_CLOCK_IN
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_CLOCK_OUT
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_CHAT_LIST_POST_RECIPIENT
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_ASSET_CAN_READ
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_CHAT_POST_SHIFT
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ROTA_RULES
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ROTA_CARE_WORKER
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ROTA_SERVICE_USER
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_ROTA
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_GATEKEEP_ASSET_PUBLIC
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_GATEKEEP_ASSET_LOGGED_IN
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ROTA_TRAVEL
//import market.femi.models.GRAPH_LIST_LINK_OP_NONE
//import market.femi.models.GRAPH_LIST_LINK_OP_EQ
//import market.femi.models.GRAPH_LIST_LINK_OP_GT
//import market.femi.models.GRAPH_LIST_LINK_OP_GTE
//import market.femi.models.GRAPH_LIST_LINK_OP_LT
//import market.femi.models.GRAPH_LIST_LINK_OP_LTE
//import market.femi.models.GRAPH_LIST_LINK_FIELD_ID
//import market.femi.models.GRAPH_LIST_LINK_FIELD_A_ID
//import market.femi.models.GRAPH_LIST_LINK_FIELD_B_ID
//import market.femi.models.GRAPH_LIST_LINK_FIELD_LINK_TYPE
//import market.femi.models.GraphListGroupRef
//import market.femi.models.GRAPH_LIST_GROUP_OP_NONE
//import market.femi.models.GRAPH_LIST_GROUP_OP_EQ
//import market.femi.models.GRAPH_LIST_GROUP_OP_GT
//import market.femi.models.GRAPH_LIST_GROUP_OP_GTE
//import market.femi.models.GRAPH_LIST_GROUP_OP_LT
//import market.femi.models.GRAPH_LIST_GROUP_OP_LTE
//import market.femi.models.GRAPH_LIST_GROUP_OP_STARTS_WITH
//import market.femi.models.GRAPH_LIST_GROUP_OP_CONTAINS
//import market.femi.models.GRAPH_LIST_GROUP_FIELD_ID
//import market.femi.models.GRAPH_LIST_GROUP_FIELD_NAME
//import market.femi.models.LocaleListLangRef
//import market.femi.models.LOCALE_LIST_LANG_OP_NONE
//import market.femi.models.LOCALE_LIST_LANG_OP_EQ
//import market.femi.models.LOCALE_LIST_LANG_OP_GT
//import market.femi.models.LOCALE_LIST_LANG_OP_GTE
//import market.femi.models.LOCALE_LIST_LANG_OP_LT
//import market.femi.models.LOCALE_LIST_LANG_OP_LTE
//import market.femi.models.LOCALE_LIST_LANG_OP_STARTS_WITH
//import market.femi.models.LOCALE_LIST_LANG_OP_CONTAINS
//import market.femi.models.LOCALE_LIST_LANG_FIELD_ID
//import market.femi.models.LOCALE_LIST_LANG_FIELD_CODE2
//import market.femi.models.LocaleListWordRef
//import market.femi.models.LOCALE_LIST_WORD_OP_NONE
//import market.femi.models.LOCALE_LIST_WORD_OP_EQ
//import market.femi.models.LOCALE_LIST_WORD_OP_GT
//import market.femi.models.LOCALE_LIST_WORD_OP_GTE
//import market.femi.models.LOCALE_LIST_WORD_OP_LT
//import market.femi.models.LOCALE_LIST_WORD_OP_LTE
//import market.femi.models.LOCALE_LIST_WORD_OP_STARTS_WITH
//import market.femi.models.LOCALE_LIST_WORD_OP_CONTAINS
//import market.femi.models.LOCALE_LIST_WORD_FIELD_ID
//import market.femi.models.LOCALE_LIST_WORD_FIELD_LANG_ID
//import market.femi.models.LOCALE_LIST_WORD_FIELD_TEXT
//import market.femi.models.PaymentListPaymentRef
//import market.femi.models.PAYMENT_LIST_PAYMENT_OP_NONE
//import market.femi.models.PAYMENT_LIST_PAYMENT_OP_EQ
//import market.femi.models.PAYMENT_LIST_PAYMENT_OP_GT
//import market.femi.models.PAYMENT_LIST_PAYMENT_OP_GTE
//import market.femi.models.PAYMENT_LIST_PAYMENT_OP_LT
//import market.femi.models.PAYMENT_LIST_PAYMENT_OP_LTE
//import market.femi.models.PAYMENT_LIST_PAYMENT_FIELD_ID
//import market.femi.models.PAYMENT_LIST_PAYMENT_FIELD_USER_ID
//import market.femi.models.PAYMENT_LIST_PAYMENT_FIELD_B_ID
//import market.femi.models.PAYMENT_LIST_PAYMENT_FIELD_PENCE
//import market.femi.models.PAYMENT_LIST_PAYMENT_FIELD_TIMESTAMP
//import market.femi.models.PAYMENT_LIST_PAYMENT_FIELD_UNTIL
//import market.femi.models.RotaAiRulesRef
//import market.femi.models.RotaGenerateRef
//import market.femi.models.LogListLogRef
//import market.femi.models.LogReadEntryRef
//import market.femi.models.LOG_READ_ENTRY_MAX_COUNT
//import market.femi.models.UiListInstanceRef
//import market.femi.models.UI_LIST_INSTANCE_OP_NONE
//import market.femi.models.UI_LIST_INSTANCE_OP_EQ
//import market.femi.models.UI_LIST_INSTANCE_OP_GT
//import market.femi.models.UI_LIST_INSTANCE_OP_GTE
//import market.femi.models.UI_LIST_INSTANCE_OP_LT
//import market.femi.models.UI_LIST_INSTANCE_OP_LTE
//import market.femi.models.UI_LIST_INSTANCE_FIELD_ID
//import market.femi.models.UI_LIST_INSTANCE_FIELD_USER_ID
//import market.femi.models.UI_LIST_INSTANCE_FIELD_SCREEN_ID
//import market.femi.models.UI_LIST_INSTANCE_FIELD_ARG_A
//import market.femi.models.UI_LIST_INSTANCE_FIELD_ASSET_ID
//import market.femi.models.UiHclToAstRef
//import market.femi.models.UiAstToHclRef
//import market.femi.models.UserListOrgRef
//import market.femi.models.USER_LIST_ORG_OP_NONE
//import market.femi.models.USER_LIST_ORG_OP_EQ
//import market.femi.models.USER_LIST_ORG_OP_GT
//import market.femi.models.USER_LIST_ORG_OP_GTE
//import market.femi.models.USER_LIST_ORG_OP_LT
//import market.femi.models.USER_LIST_ORG_OP_LTE
//import market.femi.models.USER_LIST_ORG_OP_STARTS_WITH
//import market.femi.models.USER_LIST_ORG_OP_CONTAINS
//import market.femi.models.USER_LIST_ORG_FIELD_ID
//import market.femi.models.USER_LIST_ORG_FIELD_NAME
//import market.femi.models.UserListIdRef
//import market.femi.models.USER_LIST_ID_USER_TYPE_SERVICE_USER
//import market.femi.models.USER_LIST_ID_USER_TYPE_STAFF
//import market.femi.models.USER_LIST_ID_USER_TYPE_CANDIDATE
//import market.femi.models.USER_LIST_ID_USER_TYPE_MANAGEMENT
//import market.femi.models.USER_LIST_ID_USER_TYPE_COMPANY
//import market.femi.models.USER_LIST_ID_USER_TYPE_BOT
//import market.femi.models.USER_LIST_ID_MASK_USER_TYPE_SERVICE_USER
//import market.femi.models.USER_LIST_ID_MASK_USER_TYPE_STAFF
//import market.femi.models.USER_LIST_ID_MASK_USER_TYPE_CANDIDATE
//import market.femi.models.USER_LIST_ID_MASK_USER_TYPE_MANAGEMENT
//import market.femi.models.USER_LIST_ID_MASK_USER_TYPE_COMPANY
//import market.femi.models.USER_LIST_ID_MASK_USER_TYPE_BOT
//import market.femi.models.USER_LIST_ID_OP_NONE
//import market.femi.models.USER_LIST_ID_OP_EQ
//import market.femi.models.USER_LIST_ID_OP_GT
//import market.femi.models.USER_LIST_ID_OP_GTE
//import market.femi.models.USER_LIST_ID_OP_LT
//import market.femi.models.USER_LIST_ID_OP_LTE
//import market.femi.models.USER_LIST_ID_FIELD_ID
//import market.femi.models.USER_LIST_ID_FIELD_USER_TYPE
//import market.femi.models.USER_LIST_ID_FIELD_PASSWORD
//import market.femi.models.USER_LIST_ID_FIELD_ASSET_ID
//import market.femi.models.UserListOrgLinkRef
//import market.femi.models.USER_LIST_ORG_LINK_B_KIND_USER
//import market.femi.models.USER_LIST_ORG_LINK_B_KIND_SHIFT
//import market.femi.models.USER_LIST_ORG_LINK_B_KIND_WHITELIST
//import market.femi.models.USER_LIST_ORG_LINK_B_KIND_ROTA
//import market.femi.models.USER_LIST_ORG_LINK_OP_NONE
//import market.femi.models.USER_LIST_ORG_LINK_OP_EQ
//import market.femi.models.USER_LIST_ORG_LINK_OP_GT
//import market.femi.models.USER_LIST_ORG_LINK_OP_GTE
//import market.femi.models.USER_LIST_ORG_LINK_OP_LT
//import market.femi.models.USER_LIST_ORG_LINK_OP_LTE
//import market.femi.models.USER_LIST_ORG_LINK_FIELD_ID
//import market.femi.models.USER_LIST_ORG_LINK_FIELD_ORG_ID
//import market.femi.models.USER_LIST_ORG_LINK_FIELD_B_ID
//import market.femi.models.USER_LIST_ORG_LINK_FIELD_B_KIND
//import market.femi.models.UserListPersonalRef
//import market.femi.models.USER_LIST_PERSONAL_GENDER_FEMALE
//import market.femi.models.USER_LIST_PERSONAL_GENDER_MALE
//import market.femi.models.USER_LIST_PERSONAL_DATE_OF_BIRTH_YEAR_FROM
//import market.femi.models.USER_LIST_PERSONAL_SHIFT_DATE_OF_BIRTH_MONTH
//import market.femi.models.USER_LIST_PERSONAL_SHIFT_DATE_OF_BIRTH_YEAR
//import market.femi.models.USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_DAY
//import market.femi.models.USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_MONTH
//import market.femi.models.USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_YEAR
//import market.femi.models.USER_LIST_PERSONAL_OP_NONE
//import market.femi.models.USER_LIST_PERSONAL_OP_EQ
//import market.femi.models.USER_LIST_PERSONAL_OP_GT
//import market.femi.models.USER_LIST_PERSONAL_OP_GTE
//import market.femi.models.USER_LIST_PERSONAL_OP_LT
//import market.femi.models.USER_LIST_PERSONAL_OP_LTE
//import market.femi.models.USER_LIST_PERSONAL_OP_STARTS_WITH
//import market.femi.models.USER_LIST_PERSONAL_OP_CONTAINS
//import market.femi.models.USER_LIST_PERSONAL_FIELD_ID
//import market.femi.models.USER_LIST_PERSONAL_FIELD_USER_ID
//import market.femi.models.USER_LIST_PERSONAL_FIELD_DATE_OF_BIRTH
//import market.femi.models.USER_LIST_PERSONAL_FIELD_GENDER
//import market.femi.models.USER_LIST_PERSONAL_FIELD_FIRST_NAME
//import market.femi.models.USER_LIST_PERSONAL_FIELD_LAST_NAME
//import market.femi.models.UserListMetaRef
//import market.femi.models.USER_LIST_META_AVAILABILITY_MONDAY_MORNING
//import market.femi.models.USER_LIST_META_AVAILABILITY_MONDAY_LUNCH
//import market.femi.models.USER_LIST_META_AVAILABILITY_MONDAY_TEA
//import market.femi.models.USER_LIST_META_AVAILABILITY_MONDAY_EVENING
//import market.femi.models.USER_LIST_META_AVAILABILITY_MONDAY_NIGHT
//import market.femi.models.USER_LIST_META_AVAILABILITY_TUESDAY_MORNING
//import market.femi.models.USER_LIST_META_AVAILABILITY_TUESDAY_LUNCH
//import market.femi.models.USER_LIST_META_AVAILABILITY_TUESDAY_TEA
//import market.femi.models.USER_LIST_META_AVAILABILITY_TUESDAY_EVENING
//import market.femi.models.USER_LIST_META_AVAILABILITY_TUESDAY_NIGHT
//import market.femi.models.USER_LIST_META_AVAILABILITY_WEDNESDAY_MORNING
//import market.femi.models.USER_LIST_META_AVAILABILITY_WEDNESDAY_LUNCH
//import market.femi.models.USER_LIST_META_AVAILABILITY_WEDNESDAY_TEA
//import market.femi.models.USER_LIST_META_AVAILABILITY_WEDNESDAY_EVENING
//import market.femi.models.USER_LIST_META_AVAILABILITY_WEDNESDAY_NIGHT
//import market.femi.models.USER_LIST_META_AVAILABILITY_THURSDAY_MORNING
//import market.femi.models.USER_LIST_META_AVAILABILITY_THURSDAY_LUNCH
//import market.femi.models.USER_LIST_META_AVAILABILITY_THURSDAY_TEA
//import market.femi.models.USER_LIST_META_AVAILABILITY_THURSDAY_EVENING
//import market.femi.models.USER_LIST_META_AVAILABILITY_THURSDAY_NIGHT
//import market.femi.models.USER_LIST_META_AVAILABILITY_FRIDAY_MORNING
//import market.femi.models.USER_LIST_META_AVAILABILITY_FRIDAY_LUNCH
//import market.femi.models.USER_LIST_META_AVAILABILITY_FRIDAY_TEA
//import market.femi.models.USER_LIST_META_AVAILABILITY_FRIDAY_EVENING
//import market.femi.models.USER_LIST_META_AVAILABILITY_FRIDAY_NIGHT
//import market.femi.models.USER_LIST_META_AVAILABILITY_SATURDAY_MORNING
//import market.femi.models.USER_LIST_META_AVAILABILITY_SATURDAY_LUNCH
//import market.femi.models.USER_LIST_META_AVAILABILITY_SATURDAY_TEA
//import market.femi.models.USER_LIST_META_AVAILABILITY_SATURDAY_EVENING
//import market.femi.models.USER_LIST_META_AVAILABILITY_SATURDAY_NIGHT
//import market.femi.models.USER_LIST_META_AVAILABILITY_SUNDAY_MORNING
//import market.femi.models.USER_LIST_META_AVAILABILITY_SUNDAY_LUNCH
//import market.femi.models.USER_LIST_META_AVAILABILITY_SUNDAY_TEA
//import market.femi.models.USER_LIST_META_AVAILABILITY_SUNDAY_EVENING
//import market.femi.models.USER_LIST_META_AVAILABILITY_SUNDAY_NIGHT
//import market.femi.models.USER_LIST_META_AVAILABILITY_MONDAY
//import market.femi.models.USER_LIST_META_AVAILABILITY_TUESDAY
//import market.femi.models.USER_LIST_META_AVAILABILITY_WEDNESDAY
//import market.femi.models.USER_LIST_META_AVAILABILITY_THURSDAY
//import market.femi.models.USER_LIST_META_AVAILABILITY_FRIDAY
//import market.femi.models.USER_LIST_META_AVAILABILITY_SATURDAY
//import market.femi.models.USER_LIST_META_AVAILABILITY_SUNDAY
//import market.femi.models.USER_LIST_META_TRANSPORT_PUBLIC
//import market.femi.models.USER_LIST_META_OP_NONE
//import market.femi.models.USER_LIST_META_OP_EQ
//import market.femi.models.USER_LIST_META_OP_GT
//import market.femi.models.USER_LIST_META_OP_GTE
//import market.femi.models.USER_LIST_META_OP_LT
//import market.femi.models.USER_LIST_META_OP_LTE
//import market.femi.models.USER_LIST_META_OP_STARTS_WITH
//import market.femi.models.USER_LIST_META_OP_CONTAINS
//import market.femi.models.USER_LIST_META_FIELD_ID
//import market.femi.models.USER_LIST_META_FIELD_USER_ID
//import market.femi.models.USER_LIST_META_FIELD_AVAILABILITY
//import market.femi.models.USER_LIST_META_FIELD_BREAK_MINS
//import market.femi.models.USER_LIST_META_FIELD_BREAK_REQUIRED_AFTER_MINS
//import market.femi.models.USER_LIST_META_FIELD_TRANSPORT
//import market.femi.models.USER_LIST_META_FIELD_DISTINCT_STAFF_PER_DAY
//import market.femi.models.USER_LIST_META_FIELD_STAFF_CALL_PER_DAY
//import market.femi.models.USER_LIST_META_FIELD_USERNAME
//import market.femi.models.UserGetName1000Ref
//import market.femi.models.UserNameSearchRef
//
//interface UiBridge {
//    suspend fun call(name: String, namespace: String, args: Map<String, Any?>): Any?
//    fun field(ref: Any?, name: String, index: Int): Any?
//    fun size(ref: Any?): Int
//    fun fields(ref: Any?): List<String>
//    fun ops(name: String, ops: List<String>): ULong
//    fun constant(name: String): Any
//}
//
//fun createRealUiBridge(
//    care: CareService,
//    chat: ChatService,
//    geo: GeoService,
//    asset: AssetService,
//    music: MusicService,
//    graph: GraphService,
//    locale: LocaleService,
//    payment: PaymentService,
//    rota: RotaService,
//    log: LogService,
//    ui: UiService,
//    user: UserService,
//): UiBridge = RealUiBridge(
//    care,
//    chat,
//    geo,
//    asset,
//    music,
//    graph,
//    locale,
//    payment,
//    rota,
//    log,
//    ui,
//    user,
//)
//
//class RealUiBridge(
//    private val care: CareService,
//    private val chat: ChatService,
//    private val geo: GeoService,
//    private val asset: AssetService,
//    private val music: MusicService,
//    private val graph: GraphService,
//    private val locale: LocaleService,
//    private val payment: PaymentService,
//    private val rota: RotaService,
//    private val log: LogService,
//    private val ui: UiService,
//    private val user: UserService,
//) : UiBridge {
//    override suspend fun call(name: String, namespace: String, args: Map<String, Any?>): Any? = when (name) {
//        "care.list_task" -> care.listTask(namespace = namespace, id = args.long("id", 0), userId = args.long("user_id", 0), slotId = args.long("slot_id", 0), taskType = args.ubyte("task_type", 0u), ops = ops("care.list_task", args.list("ops")))
//        "care.create_list_task" -> care.createListTask(namespace = namespace, userId = args.long("user_id"), slotId = args.long("slot_id"), taskType = args.ubyte("task_type"))
//        "care.update_list_task" -> care.updateListTask(namespace = namespace, id = args.long("id"), userId = args.long("user_id"), slotId = args.long("slot_id"), taskType = args.ubyte("task_type"))
//        "care.patch_list_task_user_id" -> care.patchListTaskUserId(namespace = namespace, id = args.long("id"), userId = args.long("user_id"))
//        "care.patch_list_task_slot_id" -> care.patchListTaskSlotId(namespace = namespace, id = args.long("id"), slotId = args.long("slot_id"))
//        "care.patch_list_task_task_type" -> care.patchListTaskTaskType(namespace = namespace, id = args.long("id"), taskType = args.ubyte("task_type"))
//        "care.list_doc" -> care.listDoc(namespace = namespace, id = args.long("id", 0), userId = args.long("user_id", 0), bId = args.long("b_id", 0), docType = args.ubyte("doc_type", 0u), ops = ops("care.list_doc", args.list("ops")))
//        "care.create_list_doc" -> care.createListDoc(namespace = namespace, userId = args.long("user_id"), bId = args.long("b_id"), docType = args.ubyte("doc_type"))
//        "care.update_list_doc" -> care.updateListDoc(namespace = namespace, id = args.long("id"), userId = args.long("user_id"), bId = args.long("b_id"), docType = args.ubyte("doc_type"))
//        "care.patch_list_doc_user_id" -> care.patchListDocUserId(namespace = namespace, id = args.long("id"), userId = args.long("user_id"))
//        "care.patch_list_doc_b_id" -> care.patchListDocBId(namespace = namespace, id = args.long("id"), bId = args.long("b_id"))
//        "care.patch_list_doc_doc_type" -> care.patchListDocDocType(namespace = namespace, id = args.long("id"), docType = args.ubyte("doc_type"))
//        "care.list_rota" -> care.listRota(namespace = namespace, id = args.long("id", 0), userId = args.long("user_id", 0), timestamp = args.ulong("timestamp", 0uL), ops = ops("care.list_rota", args.list("ops")))
//        "care.create_list_rota" -> care.createListRota(namespace = namespace, userId = args.long("user_id"), timestamp = args.ulong("timestamp"))
//        "care.update_list_rota" -> care.updateListRota(namespace = namespace, id = args.long("id"), userId = args.long("user_id"), timestamp = args.ulong("timestamp"))
//        "care.patch_list_rota_user_id" -> care.patchListRotaUserId(namespace = namespace, id = args.long("id"), userId = args.long("user_id"))
//        "care.patch_list_rota_timestamp" -> care.patchListRotaTimestamp(namespace = namespace, id = args.long("id"), timestamp = args.ulong("timestamp"))
//        "care.list_whitelist" -> care.listWhitelist(namespace = namespace, id = args.long("id", 0), staffId = args.long("staff_id", 0), bId = args.long("b_id", 0), bKind = args.ubyte("b_kind", 0u), ops = ops("care.list_whitelist", args.list("ops")))
//        "care.create_list_whitelist" -> care.createListWhitelist(namespace = namespace, staffId = args.long("staff_id"), bId = args.long("b_id"), bKind = args.ubyte("b_kind"))
//        "care.update_list_whitelist" -> care.updateListWhitelist(namespace = namespace, id = args.long("id"), staffId = args.long("staff_id"), bId = args.long("b_id"), bKind = args.ubyte("b_kind"))
//        "care.patch_list_whitelist_staff_id" -> care.patchListWhitelistStaffId(namespace = namespace, id = args.long("id"), staffId = args.long("staff_id"))
//        "care.patch_list_whitelist_b_id" -> care.patchListWhitelistBId(namespace = namespace, id = args.long("id"), bId = args.long("b_id"))
//        "care.patch_list_whitelist_b_kind" -> care.patchListWhitelistBKind(namespace = namespace, id = args.long("id"), bKind = args.ubyte("b_kind"))
//        "care.list_holiday" -> care.listHoliday(namespace = namespace, id = args.long("id", 0), staffId = args.long("staff_id", 0), availability = args.ubyte("availability", 0u), isOn = args.ubyte("is_on", 0u), reason = args.text("reason", ""), ops = ops("care.list_holiday", args.list("ops")))
//        "care.create_list_holiday" -> care.createListHoliday(namespace = namespace, staffId = args.long("staff_id"), availability = args.ubyte("availability"), isOn = args.ubyte("is_on"), reason = args.text("reason"))
//        "care.update_list_holiday" -> care.updateListHoliday(namespace = namespace, id = args.long("id"), staffId = args.long("staff_id"), availability = args.ubyte("availability"), isOn = args.ubyte("is_on"), reason = args.text("reason"))
//        "care.patch_list_holiday_staff_id" -> care.patchListHolidayStaffId(namespace = namespace, id = args.long("id"), staffId = args.long("staff_id"))
//        "care.patch_list_holiday_availability" -> care.patchListHolidayAvailability(namespace = namespace, id = args.long("id"), availability = args.ubyte("availability"))
//        "care.patch_list_holiday_is_on" -> care.patchListHolidayIsOn(namespace = namespace, id = args.long("id"), isOn = args.ubyte("is_on"))
//        "care.patch_list_holiday_reason" -> care.patchListHolidayReason(namespace = namespace, id = args.long("id"), reason = args.text("reason"))
//        "care.list_slot" -> care.listSlot(namespace = namespace, id = args.long("id", 0), userId = args.long("user_id", 0), startTime = args.ushort("start_time", 0u), endTime = args.ushort("end_time", 0u), durationMins = args.ushort("duration_mins", 0u), earliestStart = args.ushort("earliest_start", 0u), latestStart = args.ushort("latest_start", 0u), idealStart = args.ushort("ideal_start", 0u), permissionedFrom = args.ushort("permissioned_from", 0u), permissionedTo = args.ushort("permissioned_to", 0u), weight = args.ubyte("weight", 0u), maxLateMins = args.ubyte("max_late_mins", 0u), maxEarlyLeaveMin = args.ubyte("max_early_leave_min", 0u), staffsEarlyLeaveCount = args.ubyte("staffs_early_leave_count", 0u), staffsRequired = args.ubyte("staffs_required", 0u), availability = args.ubyte("availability", 0u), slotType = args.ubyte("slot_type", 0u), gender = args.ubyte("gender", 0u), ops = ops("care.list_slot", args.list("ops")))
//        "care.create_list_slot" -> care.createListSlot(namespace = namespace, userId = args.long("user_id"), startTime = args.ushort("start_time"), endTime = args.ushort("end_time"), durationMins = args.ushort("duration_mins"), earliestStart = args.ushort("earliest_start"), latestStart = args.ushort("latest_start"), idealStart = args.ushort("ideal_start"), permissionedFrom = args.ushort("permissioned_from"), permissionedTo = args.ushort("permissioned_to"), weight = args.ubyte("weight"), maxLateMins = args.ubyte("max_late_mins"), maxEarlyLeaveMin = args.ubyte("max_early_leave_min"), staffsEarlyLeaveCount = args.ubyte("staffs_early_leave_count"), staffsRequired = args.ubyte("staffs_required"), availability = args.ubyte("availability"), slotType = args.ubyte("slot_type"), gender = args.ubyte("gender"))
//        "care.update_list_slot" -> care.updateListSlot(namespace = namespace, id = args.long("id"), userId = args.long("user_id"), startTime = args.ushort("start_time"), endTime = args.ushort("end_time"), durationMins = args.ushort("duration_mins"), earliestStart = args.ushort("earliest_start"), latestStart = args.ushort("latest_start"), idealStart = args.ushort("ideal_start"), permissionedFrom = args.ushort("permissioned_from"), permissionedTo = args.ushort("permissioned_to"), weight = args.ubyte("weight"), maxLateMins = args.ubyte("max_late_mins"), maxEarlyLeaveMin = args.ubyte("max_early_leave_min"), staffsEarlyLeaveCount = args.ubyte("staffs_early_leave_count"), staffsRequired = args.ubyte("staffs_required"), availability = args.ubyte("availability"), slotType = args.ubyte("slot_type"), gender = args.ubyte("gender"))
//        "care.patch_list_slot_user_id" -> care.patchListSlotUserId(namespace = namespace, id = args.long("id"), userId = args.long("user_id"))
//        "care.patch_list_slot_start_time" -> care.patchListSlotStartTime(namespace = namespace, id = args.long("id"), startTime = args.ushort("start_time"))
//        "care.patch_list_slot_end_time" -> care.patchListSlotEndTime(namespace = namespace, id = args.long("id"), endTime = args.ushort("end_time"))
//        "care.patch_list_slot_duration_mins" -> care.patchListSlotDurationMins(namespace = namespace, id = args.long("id"), durationMins = args.ushort("duration_mins"))
//        "care.patch_list_slot_earliest_start" -> care.patchListSlotEarliestStart(namespace = namespace, id = args.long("id"), earliestStart = args.ushort("earliest_start"))
//        "care.patch_list_slot_latest_start" -> care.patchListSlotLatestStart(namespace = namespace, id = args.long("id"), latestStart = args.ushort("latest_start"))
//        "care.patch_list_slot_ideal_start" -> care.patchListSlotIdealStart(namespace = namespace, id = args.long("id"), idealStart = args.ushort("ideal_start"))
//        "care.patch_list_slot_permissioned_from" -> care.patchListSlotPermissionedFrom(namespace = namespace, id = args.long("id"), permissionedFrom = args.ushort("permissioned_from"))
//        "care.patch_list_slot_permissioned_to" -> care.patchListSlotPermissionedTo(namespace = namespace, id = args.long("id"), permissionedTo = args.ushort("permissioned_to"))
//        "care.patch_list_slot_weight" -> care.patchListSlotWeight(namespace = namespace, id = args.long("id"), weight = args.ubyte("weight"))
//        "care.patch_list_slot_max_late_mins" -> care.patchListSlotMaxLateMins(namespace = namespace, id = args.long("id"), maxLateMins = args.ubyte("max_late_mins"))
//        "care.patch_list_slot_max_early_leave_min" -> care.patchListSlotMaxEarlyLeaveMin(namespace = namespace, id = args.long("id"), maxEarlyLeaveMin = args.ubyte("max_early_leave_min"))
//        "care.patch_list_slot_staffs_early_leave_count" -> care.patchListSlotStaffsEarlyLeaveCount(namespace = namespace, id = args.long("id"), staffsEarlyLeaveCount = args.ubyte("staffs_early_leave_count"))
//        "care.patch_list_slot_staffs_required" -> care.patchListSlotStaffsRequired(namespace = namespace, id = args.long("id"), staffsRequired = args.ubyte("staffs_required"))
//        "care.patch_list_slot_availability" -> care.patchListSlotAvailability(namespace = namespace, id = args.long("id"), availability = args.ubyte("availability"))
//        "care.patch_list_slot_slot_type" -> care.patchListSlotSlotType(namespace = namespace, id = args.long("id"), slotType = args.ubyte("slot_type"))
//        "care.patch_list_slot_gender" -> care.patchListSlotGender(namespace = namespace, id = args.long("id"), gender = args.ubyte("gender"))
//        "care.list_weight" -> care.listWeight(namespace = namespace, id = args.long("id", 0), weightPenaltyUncoveredHighPriorityMultiplier = args.double("weight_penalty_uncovered_high_priority_multiplier", 0.0), weightMinSameClientGapMins = args.int("weight_min_same_client_gap_mins", 0), weightPenaltyNonPreferredWorker = args.int("weight_penalty_non_preferred_worker", 0), weightPenaltyPartialDoubleUp = args.int("weight_penalty_partial_double_up", 0), weightPenaltyPerMinuteEarlyLeave = args.int("weight_penalty_per_minute_early_leave", 0), weightPenaltyPerMinuteLate = args.int("weight_penalty_per_minute_late", 0), weightPenaltyPerMinutePermissionedStretch = args.int("weight_penalty_per_minute_permissioned_stretch", 0), weightPenaltyPerMinuteStartMoved = args.int("weight_penalty_per_minute_start_moved", 0), weightPenaltyPerMinuteTravel = args.int("weight_penalty_per_minute_travel", 0), weightPenaltyPerTaxiJourney = args.int("weight_penalty_per_taxi_journey", 0), weightPenaltyUncoveredVisit = args.int("weight_penalty_uncovered_visit", 0), ops = ops("care.list_weight", args.list("ops")))
//        "care.create_list_weight" -> care.createListWeight(namespace = namespace, weightPenaltyUncoveredHighPriorityMultiplier = args.double("weight_penalty_uncovered_high_priority_multiplier"), weightMinSameClientGapMins = args.int("weight_min_same_client_gap_mins"), weightPenaltyNonPreferredWorker = args.int("weight_penalty_non_preferred_worker"), weightPenaltyPartialDoubleUp = args.int("weight_penalty_partial_double_up"), weightPenaltyPerMinuteEarlyLeave = args.int("weight_penalty_per_minute_early_leave"), weightPenaltyPerMinuteLate = args.int("weight_penalty_per_minute_late"), weightPenaltyPerMinutePermissionedStretch = args.int("weight_penalty_per_minute_permissioned_stretch"), weightPenaltyPerMinuteStartMoved = args.int("weight_penalty_per_minute_start_moved"), weightPenaltyPerMinuteTravel = args.int("weight_penalty_per_minute_travel"), weightPenaltyPerTaxiJourney = args.int("weight_penalty_per_taxi_journey"), weightPenaltyUncoveredVisit = args.int("weight_penalty_uncovered_visit"))
//        "care.update_list_weight" -> care.updateListWeight(namespace = namespace, id = args.long("id"), weightPenaltyUncoveredHighPriorityMultiplier = args.double("weight_penalty_uncovered_high_priority_multiplier"), weightMinSameClientGapMins = args.int("weight_min_same_client_gap_mins"), weightPenaltyNonPreferredWorker = args.int("weight_penalty_non_preferred_worker"), weightPenaltyPartialDoubleUp = args.int("weight_penalty_partial_double_up"), weightPenaltyPerMinuteEarlyLeave = args.int("weight_penalty_per_minute_early_leave"), weightPenaltyPerMinuteLate = args.int("weight_penalty_per_minute_late"), weightPenaltyPerMinutePermissionedStretch = args.int("weight_penalty_per_minute_permissioned_stretch"), weightPenaltyPerMinuteStartMoved = args.int("weight_penalty_per_minute_start_moved"), weightPenaltyPerMinuteTravel = args.int("weight_penalty_per_minute_travel"), weightPenaltyPerTaxiJourney = args.int("weight_penalty_per_taxi_journey"), weightPenaltyUncoveredVisit = args.int("weight_penalty_uncovered_visit"))
//        "care.patch_list_weight_weight_penalty_uncovered_high_priority_multiplier" -> care.patchListWeightWeightPenaltyUncoveredHighPriorityMultiplier(namespace = namespace, id = args.long("id"), weightPenaltyUncoveredHighPriorityMultiplier = args.double("weight_penalty_uncovered_high_priority_multiplier"))
//        "care.patch_list_weight_weight_min_same_client_gap_mins" -> care.patchListWeightWeightMinSameClientGapMins(namespace = namespace, id = args.long("id"), weightMinSameClientGapMins = args.int("weight_min_same_client_gap_mins"))
//        "care.patch_list_weight_weight_penalty_non_preferred_worker" -> care.patchListWeightWeightPenaltyNonPreferredWorker(namespace = namespace, id = args.long("id"), weightPenaltyNonPreferredWorker = args.int("weight_penalty_non_preferred_worker"))
//        "care.patch_list_weight_weight_penalty_partial_double_up" -> care.patchListWeightWeightPenaltyPartialDoubleUp(namespace = namespace, id = args.long("id"), weightPenaltyPartialDoubleUp = args.int("weight_penalty_partial_double_up"))
//        "care.patch_list_weight_weight_penalty_per_minute_early_leave" -> care.patchListWeightWeightPenaltyPerMinuteEarlyLeave(namespace = namespace, id = args.long("id"), weightPenaltyPerMinuteEarlyLeave = args.int("weight_penalty_per_minute_early_leave"))
//        "care.patch_list_weight_weight_penalty_per_minute_late" -> care.patchListWeightWeightPenaltyPerMinuteLate(namespace = namespace, id = args.long("id"), weightPenaltyPerMinuteLate = args.int("weight_penalty_per_minute_late"))
//        "care.patch_list_weight_weight_penalty_per_minute_permissioned_stretch" -> care.patchListWeightWeightPenaltyPerMinutePermissionedStretch(namespace = namespace, id = args.long("id"), weightPenaltyPerMinutePermissionedStretch = args.int("weight_penalty_per_minute_permissioned_stretch"))
//        "care.patch_list_weight_weight_penalty_per_minute_start_moved" -> care.patchListWeightWeightPenaltyPerMinuteStartMoved(namespace = namespace, id = args.long("id"), weightPenaltyPerMinuteStartMoved = args.int("weight_penalty_per_minute_start_moved"))
//        "care.patch_list_weight_weight_penalty_per_minute_travel" -> care.patchListWeightWeightPenaltyPerMinuteTravel(namespace = namespace, id = args.long("id"), weightPenaltyPerMinuteTravel = args.int("weight_penalty_per_minute_travel"))
//        "care.patch_list_weight_weight_penalty_per_taxi_journey" -> care.patchListWeightWeightPenaltyPerTaxiJourney(namespace = namespace, id = args.long("id"), weightPenaltyPerTaxiJourney = args.int("weight_penalty_per_taxi_journey"))
//        "care.patch_list_weight_weight_penalty_uncovered_visit" -> care.patchListWeightWeightPenaltyUncoveredVisit(namespace = namespace, id = args.long("id"), weightPenaltyUncoveredVisit = args.int("weight_penalty_uncovered_visit"))
//        "care.list_shift" -> care.listShift(namespace = namespace, id = args.long("id", 0), rotaId = args.long("rota_id", 0), staffId = args.long("staff_id", 0), slotId = args.long("slot_id", 0), startTime = args.uint("start_time", 0u), endTime = args.uint("end_time", 0u), status = args.ubyte("status", 0u), clockIn = args.uint("clock_in", 0u), clockOut = args.uint("clock_out", 0u), rating = args.ubyte("rating", 0u), ops = ops("care.list_shift", args.list("ops")))
//        "care.create_list_shift" -> care.createListShift(namespace = namespace, rotaId = args.long("rota_id"), staffId = args.long("staff_id"), slotId = args.long("slot_id"), startTime = args.uint("start_time"), endTime = args.uint("end_time"), status = args.ubyte("status"), clockIn = args.uint("clock_in"), clockOut = args.uint("clock_out"), rating = args.ubyte("rating"))
//        "care.update_list_shift" -> care.updateListShift(namespace = namespace, id = args.long("id"), rotaId = args.long("rota_id"), staffId = args.long("staff_id"), slotId = args.long("slot_id"), startTime = args.uint("start_time"), endTime = args.uint("end_time"), status = args.ubyte("status"), clockIn = args.uint("clock_in"), clockOut = args.uint("clock_out"), rating = args.ubyte("rating"))
//        "care.patch_list_shift_rota_id" -> care.patchListShiftRotaId(namespace = namespace, id = args.long("id"), rotaId = args.long("rota_id"))
//        "care.patch_list_shift_staff_id" -> care.patchListShiftStaffId(namespace = namespace, id = args.long("id"), staffId = args.long("staff_id"))
//        "care.patch_list_shift_slot_id" -> care.patchListShiftSlotId(namespace = namespace, id = args.long("id"), slotId = args.long("slot_id"))
//        "care.patch_list_shift_start_time" -> care.patchListShiftStartTime(namespace = namespace, id = args.long("id"), startTime = args.uint("start_time"))
//        "care.patch_list_shift_end_time" -> care.patchListShiftEndTime(namespace = namespace, id = args.long("id"), endTime = args.uint("end_time"))
//        "care.patch_list_shift_status" -> care.patchListShiftStatus(namespace = namespace, id = args.long("id"), status = args.ubyte("status"))
//        "care.patch_list_shift_clock_in" -> care.patchListShiftClockIn(namespace = namespace, id = args.long("id"), clockIn = args.uint("clock_in"))
//        "care.patch_list_shift_clock_out" -> care.patchListShiftClockOut(namespace = namespace, id = args.long("id"), clockOut = args.uint("clock_out"))
//        "care.patch_list_shift_rating" -> care.patchListShiftRating(namespace = namespace, id = args.long("id"), rating = args.ubyte("rating"))
//        "care.list_travel" -> care.listTravel(namespace = namespace, id = args.long("id", 0), fromUserId = args.long("from_user_id", 0), toUserId = args.long("to_user_id", 0), car = args.ubyte("car", 0u), bike = args.ubyte("bike", 0u), walk = args.ubyte("walk", 0u), transit = args.ubyte("transit", 0u), ops = ops("care.list_travel", args.list("ops")))
//        "care.create_list_travel" -> care.createListTravel(namespace = namespace, fromUserId = args.long("from_user_id"), toUserId = args.long("to_user_id"), car = args.ubyte("car"), bike = args.ubyte("bike"), walk = args.ubyte("walk"), transit = args.ubyte("transit"))
//        "care.update_list_travel" -> care.updateListTravel(namespace = namespace, id = args.long("id"), fromUserId = args.long("from_user_id"), toUserId = args.long("to_user_id"), car = args.ubyte("car"), bike = args.ubyte("bike"), walk = args.ubyte("walk"), transit = args.ubyte("transit"))
//        "care.patch_list_travel_from_user_id" -> care.patchListTravelFromUserId(namespace = namespace, id = args.long("id"), fromUserId = args.long("from_user_id"))
//        "care.patch_list_travel_to_user_id" -> care.patchListTravelToUserId(namespace = namespace, id = args.long("id"), toUserId = args.long("to_user_id"))
//        "care.patch_list_travel_car" -> care.patchListTravelCar(namespace = namespace, id = args.long("id"), car = args.ubyte("car"))
//        "care.patch_list_travel_bike" -> care.patchListTravelBike(namespace = namespace, id = args.long("id"), bike = args.ubyte("bike"))
//        "care.patch_list_travel_walk" -> care.patchListTravelWalk(namespace = namespace, id = args.long("id"), walk = args.ubyte("walk"))
//        "care.patch_list_travel_transit" -> care.patchListTravelTransit(namespace = namespace, id = args.long("id"), transit = args.ubyte("transit"))
//        "care.list_nearby_shift" -> care.listNearbyShift(namespace = namespace, id = args.long("id"), min = args.uint("min"), max = args.uint("max"), postcode = args.text("postcode"))
//        "care.validate_rota" -> care.validateRota(namespace = namespace, save = args.ubyte("save"))
//        "care.ai_rota" -> care.aiRota(namespace = namespace, assetId = args.long("asset_id"), rotaId = args.long("rota_id"), availability = args.ubyte("availability"))
//        "care.ai_clock_in" -> care.aiClockIn(namespace = namespace, postId = args.long("post_id"), shiftId = args.long("shift_id"), lat = args.double("lat"), lon = args.double("lon"), photoAssetId = args.long("photo_asset_id"))
//        "care.ai_clock_out" -> care.aiClockOut(namespace = namespace, postId = args.long("post_id"), shiftId = args.long("shift_id"), lat = args.double("lat"), lon = args.double("lon"), photoAssetId = args.long("photo_asset_id"))
//        "chat.list_post" -> chat.listPost(namespace = namespace, id = args.long("id", 0), userId = args.long("user_id", 0), postType = args.ubyte("post_type", 0u), timestamp = args.ulong("timestamp", 0uL), ops = ops("chat.list_post", args.list("ops")))
//        "chat.create_list_post" -> chat.createListPost(namespace = namespace, userId = args.long("user_id"), postType = args.ubyte("post_type"), timestamp = args.ulong("timestamp"))
//        "chat.update_list_post" -> chat.updateListPost(namespace = namespace, id = args.long("id"), userId = args.long("user_id"), postType = args.ubyte("post_type"), timestamp = args.ulong("timestamp"))
//        "chat.patch_list_post_user_id" -> chat.patchListPostUserId(namespace = namespace, id = args.long("id"), userId = args.long("user_id"))
//        "chat.patch_list_post_post_type" -> chat.patchListPostPostType(namespace = namespace, id = args.long("id"), postType = args.ubyte("post_type"))
//        "chat.patch_list_post_timestamp" -> chat.patchListPostTimestamp(namespace = namespace, id = args.long("id"), timestamp = args.ulong("timestamp"))
//        "chat.list_reply" -> chat.listReply(namespace = namespace, id = args.long("id", 0), postId = args.long("post_id", 0), userId = args.long("user_id", 0), assetId = args.long("asset_id", 0), ops = ops("chat.list_reply", args.list("ops")))
//        "chat.create_list_reply" -> chat.createListReply(namespace = namespace, postId = args.long("post_id"), userId = args.long("user_id"), assetId = args.long("asset_id"))
//        "chat.update_list_reply" -> chat.updateListReply(namespace = namespace, id = args.long("id"), postId = args.long("post_id"), userId = args.long("user_id"), assetId = args.long("asset_id"))
//        "chat.patch_list_reply_post_id" -> chat.patchListReplyPostId(namespace = namespace, id = args.long("id"), postId = args.long("post_id"))
//        "chat.patch_list_reply_user_id" -> chat.patchListReplyUserId(namespace = namespace, id = args.long("id"), userId = args.long("user_id"))
//        "chat.patch_list_reply_asset_id" -> chat.patchListReplyAssetId(namespace = namespace, id = args.long("id"), assetId = args.long("asset_id"))
//        "chat.list_read" -> chat.listRead(namespace = namespace, id = args.long("id", 0), userId = args.long("user_id", 0), postId = args.long("post_id", 0), timestamp = args.ulong("timestamp", 0uL), ops = ops("chat.list_read", args.list("ops")))
//        "chat.create_list_read" -> chat.createListRead(namespace = namespace, userId = args.long("user_id"), postId = args.long("post_id"), timestamp = args.ulong("timestamp"))
//        "chat.update_list_read" -> chat.updateListRead(namespace = namespace, id = args.long("id"), userId = args.long("user_id"), postId = args.long("post_id"), timestamp = args.ulong("timestamp"))
//        "chat.patch_list_read_user_id" -> chat.patchListReadUserId(namespace = namespace, id = args.long("id"), userId = args.long("user_id"))
//        "chat.patch_list_read_post_id" -> chat.patchListReadPostId(namespace = namespace, id = args.long("id"), postId = args.long("post_id"))
//        "chat.patch_list_read_timestamp" -> chat.patchListReadTimestamp(namespace = namespace, id = args.long("id"), timestamp = args.ulong("timestamp"))
//        "chat.pin" -> chat.pin(namespace = namespace, id = args.long("id", 0), userId = args.long("user_id", 0), postId = args.long("post_id", 0), pinned = args.ubyte("pinned", 0u), ops = ops("chat.pin", args.list("ops")))
//        "chat.create_pin" -> chat.createPin(namespace = namespace, userId = args.long("user_id"), postId = args.long("post_id"), pinned = args.ubyte("pinned"))
//        "chat.update_pin" -> chat.updatePin(namespace = namespace, id = args.long("id"), userId = args.long("user_id"), postId = args.long("post_id"), pinned = args.ubyte("pinned"))
//        "chat.patch_pin_user_id" -> chat.patchPinUserId(namespace = namespace, id = args.long("id"), userId = args.long("user_id"))
//        "chat.patch_pin_post_id" -> chat.patchPinPostId(namespace = namespace, id = args.long("id"), postId = args.long("post_id"))
//        "chat.patch_pin_pinned" -> chat.patchPinPinned(namespace = namespace, id = args.long("id"), pinned = args.ubyte("pinned"))
//        "chat.reply" -> chat.reply(namespace = namespace, postId = args.long("post_id"), linkType = args.ubyte("link_type"), bytes = args.bytes("bytes"))
//        "chat.list_post_filter" -> chat.listPostFilter(namespace = namespace, bytes = args.bytes("bytes"))
//        "geo.list_geo" -> geo.listGeo(namespace = namespace, id = args.long("id", 0), lat = args.double("lat", 0.0), long = args.double("long", 0.0), country = args.text("country", ""), postcode = args.text("postcode", ""), ops = ops("geo.list_geo", args.list("ops")))
//        "geo.create_list_geo" -> geo.createListGeo(namespace = namespace, lat = args.double("lat"), long = args.double("long"), country = args.text("country"), postcode = args.text("postcode"))
//        "geo.update_list_geo" -> geo.updateListGeo(namespace = namespace, id = args.long("id"), lat = args.double("lat"), long = args.double("long"), country = args.text("country"), postcode = args.text("postcode"))
//        "geo.patch_list_geo_lat" -> geo.patchListGeoLat(namespace = namespace, id = args.long("id"), lat = args.double("lat"))
//        "geo.patch_list_geo_long" -> geo.patchListGeoLong(namespace = namespace, id = args.long("id"), long = args.double("long"))
//        "geo.patch_list_geo_country" -> geo.patchListGeoCountry(namespace = namespace, id = args.long("id"), country = args.text("country"))
//        "geo.patch_list_geo_postcode" -> geo.patchListGeoPostcode(namespace = namespace, id = args.long("id"), postcode = args.text("postcode"))
//        "geo.list_tracker" -> geo.listTracker(namespace = namespace, id = args.long("id", 0), userId = args.long("user_id", 0), lat = args.double("lat", 0.0), long = args.double("long", 0.0), timestamp = args.long("timestamp", 0), ops = ops("geo.list_tracker", args.list("ops")))
//        "geo.create_list_tracker" -> geo.createListTracker(namespace = namespace, userId = args.long("user_id"), lat = args.double("lat"), long = args.double("long"), timestamp = args.long("timestamp"))
//        "geo.update_list_tracker" -> geo.updateListTracker(namespace = namespace, id = args.long("id"), userId = args.long("user_id"), lat = args.double("lat"), long = args.double("long"), timestamp = args.long("timestamp"))
//        "geo.patch_list_tracker_user_id" -> geo.patchListTrackerUserId(namespace = namespace, id = args.long("id"), userId = args.long("user_id"))
//        "geo.patch_list_tracker_lat" -> geo.patchListTrackerLat(namespace = namespace, id = args.long("id"), lat = args.double("lat"))
//        "geo.patch_list_tracker_long" -> geo.patchListTrackerLong(namespace = namespace, id = args.long("id"), long = args.double("long"))
//        "geo.patch_list_tracker_timestamp" -> geo.patchListTrackerTimestamp(namespace = namespace, id = args.long("id"), timestamp = args.long("timestamp"))
//        "asset.list_file" -> asset.listFile(namespace = namespace, id = args.long("id", 0), userId = args.long("user_id", 0), assetType = args.ubyte("asset_type", 0u), mime = args.ubyte("mime", 0u), permission = args.ubyte("permission", 0u), ops = ops("asset.list_file", args.list("ops")))
//        "asset.create_list_file" -> asset.createListFile(namespace = namespace, bytes = args.bytes("bytes"), password = if (args.containsKey("password")) args.text("password") else null)
//        "asset.update_list_file" -> asset.updateListFile(namespace = namespace, id = args.long("id"), bytes = args.bytes("bytes"))
//        "asset.patch_list_file_user_id" -> asset.patchListFileUserId(namespace = namespace, id = args.long("id"), userId = args.long("user_id"))
//        "asset.patch_list_file_asset_type" -> asset.patchListFileAssetType(namespace = namespace, id = args.long("id"), assetType = args.ubyte("asset_type"))
//        "asset.patch_list_file_mime" -> asset.patchListFileMime(namespace = namespace, id = args.long("id"), mime = args.ubyte("mime"))
//        "asset.patch_list_file_permission" -> asset.patchListFilePermission(namespace = namespace, id = args.long("id"), permission = args.ubyte("permission"))
//        "music.list_line" -> music.listLine(namespace = namespace, id = args.long("id", 0), assetId = args.long("asset_id", 0), ops = ops("music.list_line", args.list("ops")))
//        "music.create_list_line" -> music.createListLine(namespace = namespace, assetId = args.long("asset_id"))
//        "music.update_list_line" -> music.updateListLine(namespace = namespace, id = args.long("id"), assetId = args.long("asset_id"))
//        "music.patch_list_line_asset_id" -> music.patchListLineAssetId(namespace = namespace, id = args.long("id"), assetId = args.long("asset_id"))
//        "music.list_part" -> music.listPart(namespace = namespace, id = args.long("id", 0), lineId = args.long("line_id", 0), wordId = args.long("word_id", 0), sort = args.ulong("sort", 0uL), start = args.double("start", 0.0), end = args.double("end", 0.0), ops = ops("music.list_part", args.list("ops")))
//        "music.create_list_part" -> music.createListPart(namespace = namespace, lineId = args.long("line_id"), wordId = args.long("word_id"), sort = args.ulong("sort"), start = args.double("start"), end = args.double("end"))
//        "music.update_list_part" -> music.updateListPart(namespace = namespace, id = args.long("id"), lineId = args.long("line_id"), wordId = args.long("word_id"), sort = args.ulong("sort"), start = args.double("start"), end = args.double("end"))
//        "music.patch_list_part_line_id" -> music.patchListPartLineId(namespace = namespace, id = args.long("id"), lineId = args.long("line_id"))
//        "music.patch_list_part_word_id" -> music.patchListPartWordId(namespace = namespace, id = args.long("id"), wordId = args.long("word_id"))
//        "music.patch_list_part_sort" -> music.patchListPartSort(namespace = namespace, id = args.long("id"), sort = args.ulong("sort"))
//        "music.patch_list_part_start" -> music.patchListPartStart(namespace = namespace, id = args.long("id"), start = args.double("start"))
//        "music.patch_list_part_end" -> music.patchListPartEnd(namespace = namespace, id = args.long("id"), end = args.double("end"))
//        "music.list_annotation" -> music.listAnnotation(namespace = namespace, id = args.long("id", 0), lineId = args.long("line_id", 0), annotationType = args.ubyte("annotation_type", 0u), value = args.text("value", ""), ops = ops("music.list_annotation", args.list("ops")))
//        "music.create_list_annotation" -> music.createListAnnotation(namespace = namespace, lineId = args.long("line_id"), annotationType = args.ubyte("annotation_type"), value = args.text("value"))
//        "music.update_list_annotation" -> music.updateListAnnotation(namespace = namespace, id = args.long("id"), lineId = args.long("line_id"), annotationType = args.ubyte("annotation_type"), value = args.text("value"))
//        "music.patch_list_annotation_line_id" -> music.patchListAnnotationLineId(namespace = namespace, id = args.long("id"), lineId = args.long("line_id"))
//        "music.patch_list_annotation_annotation_type" -> music.patchListAnnotationAnnotationType(namespace = namespace, id = args.long("id"), annotationType = args.ubyte("annotation_type"))
//        "music.patch_list_annotation_value" -> music.patchListAnnotationValue(namespace = namespace, id = args.long("id"), value = args.text("value"))
//        "music.list_genre" -> music.listGenre(namespace = namespace, id = args.long("id", 0), value = args.text("value", ""), ops = ops("music.list_genre", args.list("ops")))
//        "music.create_list_genre" -> music.createListGenre(namespace = namespace, value = args.text("value"))
//        "music.update_list_genre" -> music.updateListGenre(namespace = namespace, id = args.long("id"), value = args.text("value"))
//        "music.patch_list_genre_value" -> music.patchListGenreValue(namespace = namespace, id = args.long("id"), value = args.text("value"))
//        "music.extract_asset" -> music.extractAsset(namespace = namespace, assetId = args.long("asset_id"), extractType = args.ubyte("extract_type"))
//        "graph.list_link" -> graph.listLink(namespace = namespace, id = args.long("id", 0), aId = args.long("a_id", 0), bId = args.long("b_id", 0), linkType = args.ubyte("link_type", 0u), ops = ops("graph.list_link", args.list("ops")))
//        "graph.create_list_link" -> graph.createListLink(namespace = namespace, aId = args.long("a_id"), bId = args.long("b_id"), linkType = args.ubyte("link_type"))
//        "graph.update_list_link" -> graph.updateListLink(namespace = namespace, id = args.long("id"), aId = args.long("a_id"), bId = args.long("b_id"), linkType = args.ubyte("link_type"))
//        "graph.patch_list_link_a_id" -> graph.patchListLinkAId(namespace = namespace, id = args.long("id"), aId = args.long("a_id"))
//        "graph.patch_list_link_b_id" -> graph.patchListLinkBId(namespace = namespace, id = args.long("id"), bId = args.long("b_id"))
//        "graph.patch_list_link_link_type" -> graph.patchListLinkLinkType(namespace = namespace, id = args.long("id"), linkType = args.ubyte("link_type"))
//        "graph.list_group" -> graph.listGroup(namespace = namespace, id = args.long("id", 0), name = args.text("name", ""), ops = ops("graph.list_group", args.list("ops")))
//        "graph.create_list_group" -> graph.createListGroup(namespace = namespace, name = args.text("name"))
//        "graph.update_list_group" -> graph.updateListGroup(namespace = namespace, id = args.long("id"), name = args.text("name"))
//        "graph.patch_list_group_name" -> graph.patchListGroupName(namespace = namespace, id = args.long("id"), name = args.text("name"))
//        "locale.list_lang" -> locale.listLang(namespace = namespace, id = args.long("id", 0), code2 = args.text("code2", ""), ops = ops("locale.list_lang", args.list("ops")))
//        "locale.create_list_lang" -> locale.createListLang(namespace = namespace, code2 = args.text("code2"))
//        "locale.update_list_lang" -> locale.updateListLang(namespace = namespace, id = args.long("id"), code2 = args.text("code2"))
//        "locale.patch_list_lang_code2" -> locale.patchListLangCode2(namespace = namespace, id = args.long("id"), code2 = args.text("code2"))
//        "locale.list_word" -> locale.listWord(namespace = namespace, id = args.long("id", 0), langId = args.long("lang_id", 0), text = args.text("text", ""), ops = ops("locale.list_word", args.list("ops")))
//        "locale.create_list_word" -> locale.createListWord(namespace = namespace, langId = args.long("lang_id"), text = args.text("text"))
//        "locale.update_list_word" -> locale.updateListWord(namespace = namespace, id = args.long("id"), langId = args.long("lang_id"), text = args.text("text"))
//        "locale.patch_list_word_lang_id" -> locale.patchListWordLangId(namespace = namespace, id = args.long("id"), langId = args.long("lang_id"))
//        "locale.patch_list_word_text" -> locale.patchListWordText(namespace = namespace, id = args.long("id"), text = args.text("text"))
//        "payment.list_payment" -> payment.listPayment(namespace = namespace, id = args.long("id", 0), userId = args.long("user_id", 0), bId = args.long("b_id", 0), pence = args.ulong("pence", 0uL), timestamp = args.ulong("timestamp", 0uL), until = args.ulong("until", 0uL), ops = ops("payment.list_payment", args.list("ops")))
//        "payment.create_list_payment" -> payment.createListPayment(namespace = namespace, userId = args.long("user_id"), bId = args.long("b_id"), pence = args.ulong("pence"), timestamp = args.ulong("timestamp"), until = args.ulong("until"))
//        "payment.update_list_payment" -> payment.updateListPayment(namespace = namespace, id = args.long("id"), userId = args.long("user_id"), bId = args.long("b_id"), pence = args.ulong("pence"), timestamp = args.ulong("timestamp"), until = args.ulong("until"))
//        "payment.patch_list_payment_user_id" -> payment.patchListPaymentUserId(namespace = namespace, id = args.long("id"), userId = args.long("user_id"))
//        "payment.patch_list_payment_b_id" -> payment.patchListPaymentBId(namespace = namespace, id = args.long("id"), bId = args.long("b_id"))
//        "payment.patch_list_payment_pence" -> payment.patchListPaymentPence(namespace = namespace, id = args.long("id"), pence = args.ulong("pence"))
//        "payment.patch_list_payment_timestamp" -> payment.patchListPaymentTimestamp(namespace = namespace, id = args.long("id"), timestamp = args.ulong("timestamp"))
//        "payment.patch_list_payment_until" -> payment.patchListPaymentUntil(namespace = namespace, id = args.long("id"), until = args.ulong("until"))
//        "rota.ai_rules" -> rota.aiRules(namespace = namespace, postId = args.long("post_id"))
//        "rota.generate" -> rota.generate(namespace = namespace, postId = args.long("post_id"), recordsTextId = args.long("records_text_id"), strictness = args.ubyte("strictness"), favor = args.ubyte("favor"), lawless = args.ubyte("lawless"), compute = args.ubyte("compute"))
//        "log.list_log" -> log.listLog(namespace = namespace, id = args.long("id", 0), assetId = args.long("asset_id", 0), password = args.text("password", ""), timestamp = args.long("timestamp", 0), ops = ops("log.list_log", args.list("ops")))
//        "log.create_list_log" -> log.createListLog(namespace = namespace, assetId = args.long("asset_id"), password = args.text("password"), timestamp = args.long("timestamp"))
//        "log.update_list_log" -> log.updateListLog(namespace = namespace, id = args.long("id"), assetId = args.long("asset_id"), password = args.text("password"), timestamp = args.long("timestamp"))
//        "log.patch_list_log_asset_id" -> log.patchListLogAssetId(namespace = namespace, id = args.long("id"), assetId = args.long("asset_id"))
//        "log.patch_list_log_password" -> log.patchListLogPassword(namespace = namespace, id = args.long("id"), password = args.text("password"))
//        "log.patch_list_log_timestamp" -> log.patchListLogTimestamp(namespace = namespace, id = args.long("id"), timestamp = args.long("timestamp"))
//        "log.read_entry" -> log.readEntry(namespace = namespace, logId = args.long("log_id"), skip = args.ulong("skip"), count = args.ulong("count"))
//        "ui.list_instance" -> ui.listInstance(namespace = namespace, id = args.long("id", 0), userId = args.long("user_id", 0), screenId = args.long("screen_id", 0), argA = args.ulong("arg_a", 0uL), assetId = args.long("asset_id", 0), ops = ops("ui.list_instance", args.list("ops")))
//        "ui.create_list_instance" -> ui.createListInstance(namespace = namespace, userId = args.long("user_id"), screenId = args.long("screen_id"), argA = args.ulong("arg_a"), assetId = args.long("asset_id"))
//        "ui.update_list_instance" -> ui.updateListInstance(namespace = namespace, id = args.long("id"), userId = args.long("user_id"), screenId = args.long("screen_id"), argA = args.ulong("arg_a"), assetId = args.long("asset_id"))
//        "ui.patch_list_instance_user_id" -> ui.patchListInstanceUserId(namespace = namespace, id = args.long("id"), userId = args.long("user_id"))
//        "ui.patch_list_instance_screen_id" -> ui.patchListInstanceScreenId(namespace = namespace, id = args.long("id"), screenId = args.long("screen_id"))
//        "ui.patch_list_instance_arg_a" -> ui.patchListInstanceArgA(namespace = namespace, id = args.long("id"), argA = args.ulong("arg_a"))
//        "ui.patch_list_instance_asset_id" -> ui.patchListInstanceAssetId(namespace = namespace, id = args.long("id"), assetId = args.long("asset_id"))
//        "ui.hcl_to_ast" -> ui.hclToAst(namespace = namespace, bytes = args.bytes("bytes"))
//        "ui.ast_to_hcl" -> ui.astToHcl(namespace = namespace, bytes = args.bytes("bytes"))
//        "user.list_org" -> user.listOrg(namespace = namespace, id = args.long("id", 0), name = args.text("name", ""), ops = ops("user.list_org", args.list("ops")))
//        "user.create_list_org" -> user.createListOrg(namespace = namespace, name = args.text("name"))
//        "user.update_list_org" -> user.updateListOrg(namespace = namespace, id = args.long("id"), name = args.text("name"))
//        "user.patch_list_org_name" -> user.patchListOrgName(namespace = namespace, id = args.long("id"), name = args.text("name"))
//        "user.list_id" -> user.listId(namespace = namespace, id = args.long("id", 0), userType = args.ubyte("user_type", 0u), password = args.text("password", ""), assetId = args.long("asset_id", 0), ops = ops("user.list_id", args.list("ops")))
//        "user.create_list_id" -> user.createListId(namespace = namespace, userType = args.ubyte("user_type"), password = args.text("password"), assetId = args.long("asset_id"))
//        "user.update_list_id" -> user.updateListId(namespace = namespace, id = args.long("id"), userType = args.ubyte("user_type"), password = args.text("password"), assetId = args.long("asset_id"))
//        "user.patch_list_id_user_type" -> user.patchListIdUserType(namespace = namespace, id = args.long("id"), userType = args.ubyte("user_type"))
//        "user.patch_list_id_password" -> user.patchListIdPassword(namespace = namespace, id = args.long("id"), password = args.text("password"))
//        "user.patch_list_id_asset_id" -> user.patchListIdAssetId(namespace = namespace, id = args.long("id"), assetId = args.long("asset_id"))
//        "user.list_org_link" -> user.listOrgLink(namespace = namespace, id = args.long("id", 0), orgId = args.long("org_id", 0), bId = args.long("b_id", 0), bKind = args.ubyte("b_kind", 0u), ops = ops("user.list_org_link", args.list("ops")))
//        "user.create_list_org_link" -> user.createListOrgLink(namespace = namespace, orgId = args.long("org_id"), bId = args.long("b_id"), bKind = args.ubyte("b_kind"))
//        "user.update_list_org_link" -> user.updateListOrgLink(namespace = namespace, id = args.long("id"), orgId = args.long("org_id"), bId = args.long("b_id"), bKind = args.ubyte("b_kind"))
//        "user.patch_list_org_link_org_id" -> user.patchListOrgLinkOrgId(namespace = namespace, id = args.long("id"), orgId = args.long("org_id"))
//        "user.patch_list_org_link_b_id" -> user.patchListOrgLinkBId(namespace = namespace, id = args.long("id"), bId = args.long("b_id"))
//        "user.patch_list_org_link_b_kind" -> user.patchListOrgLinkBKind(namespace = namespace, id = args.long("id"), bKind = args.ubyte("b_kind"))
//        "user.list_personal" -> user.listPersonal(namespace = namespace, id = args.long("id", 0), userId = args.long("user_id", 0), dateOfBirth = args.ushort("date_of_birth", 0u), gender = args.ubyte("gender", 0u), firstName = args.text("first_name", ""), lastName = args.text("last_name", ""), ops = ops("user.list_personal", args.list("ops")))
//        "user.create_list_personal" -> user.createListPersonal(namespace = namespace, userId = args.long("user_id"), dateOfBirth = args.ushort("date_of_birth"), gender = args.ubyte("gender"), firstName = args.text("first_name"), lastName = args.text("last_name"))
//        "user.update_list_personal" -> user.updateListPersonal(namespace = namespace, id = args.long("id"), userId = args.long("user_id"), dateOfBirth = args.ushort("date_of_birth"), gender = args.ubyte("gender"), firstName = args.text("first_name"), lastName = args.text("last_name"))
//        "user.patch_list_personal_user_id" -> user.patchListPersonalUserId(namespace = namespace, id = args.long("id"), userId = args.long("user_id"))
//        "user.patch_list_personal_date_of_birth" -> user.patchListPersonalDateOfBirth(namespace = namespace, id = args.long("id"), dateOfBirth = args.ushort("date_of_birth"))
//        "user.patch_list_personal_gender" -> user.patchListPersonalGender(namespace = namespace, id = args.long("id"), gender = args.ubyte("gender"))
//        "user.patch_list_personal_first_name" -> user.patchListPersonalFirstName(namespace = namespace, id = args.long("id"), firstName = args.text("first_name"))
//        "user.patch_list_personal_last_name" -> user.patchListPersonalLastName(namespace = namespace, id = args.long("id"), lastName = args.text("last_name"))
//        "user.list_meta" -> user.listMeta(namespace = namespace, id = args.long("id", 0), userId = args.long("user_id", 0), availability = args.ulong("availability", 0uL), breakMins = args.ushort("break_mins", 0u), breakRequiredAfterMins = args.ushort("break_required_after_mins", 0u), transport = args.ubyte("transport", 0u), distinctStaffPerDay = args.ubyte("distinct_staff_per_day", 0u), staffCallPerDay = args.ubyte("staff_call_per_day", 0u), username = args.text("username", ""), ops = ops("user.list_meta", args.list("ops")))
//        "user.create_list_meta" -> user.createListMeta(namespace = namespace, userId = args.long("user_id"), availability = args.ulong("availability"), breakMins = args.ushort("break_mins"), breakRequiredAfterMins = args.ushort("break_required_after_mins"), transport = args.ubyte("transport"), distinctStaffPerDay = args.ubyte("distinct_staff_per_day"), staffCallPerDay = args.ubyte("staff_call_per_day"), username = args.text("username"))
//        "user.update_list_meta" -> user.updateListMeta(namespace = namespace, id = args.long("id"), userId = args.long("user_id"), availability = args.ulong("availability"), breakMins = args.ushort("break_mins"), breakRequiredAfterMins = args.ushort("break_required_after_mins"), transport = args.ubyte("transport"), distinctStaffPerDay = args.ubyte("distinct_staff_per_day"), staffCallPerDay = args.ubyte("staff_call_per_day"), username = args.text("username"))
//        "user.patch_list_meta_user_id" -> user.patchListMetaUserId(namespace = namespace, id = args.long("id"), userId = args.long("user_id"))
//        "user.patch_list_meta_availability" -> user.patchListMetaAvailability(namespace = namespace, id = args.long("id"), availability = args.ulong("availability"))
//        "user.patch_list_meta_break_mins" -> user.patchListMetaBreakMins(namespace = namespace, id = args.long("id"), breakMins = args.ushort("break_mins"))
//        "user.patch_list_meta_break_required_after_mins" -> user.patchListMetaBreakRequiredAfterMins(namespace = namespace, id = args.long("id"), breakRequiredAfterMins = args.ushort("break_required_after_mins"))
//        "user.patch_list_meta_transport" -> user.patchListMetaTransport(namespace = namespace, id = args.long("id"), transport = args.ubyte("transport"))
//        "user.patch_list_meta_distinct_staff_per_day" -> user.patchListMetaDistinctStaffPerDay(namespace = namespace, id = args.long("id"), distinctStaffPerDay = args.ubyte("distinct_staff_per_day"))
//        "user.patch_list_meta_staff_call_per_day" -> user.patchListMetaStaffCallPerDay(namespace = namespace, id = args.long("id"), staffCallPerDay = args.ubyte("staff_call_per_day"))
//        "user.patch_list_meta_username" -> user.patchListMetaUsername(namespace = namespace, id = args.long("id"), username = args.text("username"))
//        "user.get_name1000" -> user.getName1000(namespace = namespace, bytes = args.bytes("bytes"))
//        "user.name_search" -> user.nameSearch(namespace = namespace, bytes = args.bytes("bytes"))
//        else -> error("no service call named $name")
//    }
//
//    override fun field(ref: Any?, name: String, index: Int): Any? = when (ref) {
//        is CareListTaskRef -> when (name) {
//            "id" -> ref.id(index)
//            "user_id" -> ref.userId(index)
//            "slot_id" -> ref.slotId(index)
//            "task_type" -> ref.taskType(index)
//            else -> error("no field $name on CareListTaskRef")
//        }
//        is CareListDocRef -> when (name) {
//            "id" -> ref.id(index)
//            "user_id" -> ref.userId(index)
//            "b_id" -> ref.bId(index)
//            "doc_type" -> ref.docType(index)
//            else -> error("no field $name on CareListDocRef")
//        }
//        is CareListRotaRef -> when (name) {
//            "id" -> ref.id(index)
//            "user_id" -> ref.userId(index)
//            "timestamp" -> ref.timestamp(index)
//            else -> error("no field $name on CareListRotaRef")
//        }
//        is CareListWhitelistRef -> when (name) {
//            "id" -> ref.id(index)
//            "staff_id" -> ref.staffId(index)
//            "b_id" -> ref.bId(index)
//            "b_kind" -> ref.bKind(index)
//            else -> error("no field $name on CareListWhitelistRef")
//        }
//        is CareListHolidayRef -> when (name) {
//            "id" -> ref.id(index)
//            "staff_id" -> ref.staffId(index)
//            "availability" -> ref.availability(index)
//            "is_on" -> ref.isOn(index)
//            "reason" -> ref.reason(index)
//            else -> error("no field $name on CareListHolidayRef")
//        }
//        is CareListSlotRef -> when (name) {
//            "id" -> ref.id(index)
//            "user_id" -> ref.userId(index)
//            "start_time" -> ref.startTime(index)
//            "end_time" -> ref.endTime(index)
//            "duration_mins" -> ref.durationMins(index)
//            "earliest_start" -> ref.earliestStart(index)
//            "latest_start" -> ref.latestStart(index)
//            "ideal_start" -> ref.idealStart(index)
//            "permissioned_from" -> ref.permissionedFrom(index)
//            "permissioned_to" -> ref.permissionedTo(index)
//            "weight" -> ref.weight(index)
//            "max_late_mins" -> ref.maxLateMins(index)
//            "max_early_leave_min" -> ref.maxEarlyLeaveMin(index)
//            "staffs_early_leave_count" -> ref.staffsEarlyLeaveCount(index)
//            "staffs_required" -> ref.staffsRequired(index)
//            "availability" -> ref.availability(index)
//            "slot_type" -> ref.slotType(index)
//            "gender" -> ref.gender(index)
//            else -> error("no field $name on CareListSlotRef")
//        }
//        is CareListWeightRef -> when (name) {
//            "id" -> ref.id(index)
//            "weight_penalty_uncovered_high_priority_multiplier" -> ref.weightPenaltyUncoveredHighPriorityMultiplier(index)
//            "weight_min_same_client_gap_mins" -> ref.weightMinSameClientGapMins(index)
//            "weight_penalty_non_preferred_worker" -> ref.weightPenaltyNonPreferredWorker(index)
//            "weight_penalty_partial_double_up" -> ref.weightPenaltyPartialDoubleUp(index)
//            "weight_penalty_per_minute_early_leave" -> ref.weightPenaltyPerMinuteEarlyLeave(index)
//            "weight_penalty_per_minute_late" -> ref.weightPenaltyPerMinuteLate(index)
//            "weight_penalty_per_minute_permissioned_stretch" -> ref.weightPenaltyPerMinutePermissionedStretch(index)
//            "weight_penalty_per_minute_start_moved" -> ref.weightPenaltyPerMinuteStartMoved(index)
//            "weight_penalty_per_minute_travel" -> ref.weightPenaltyPerMinuteTravel(index)
//            "weight_penalty_per_taxi_journey" -> ref.weightPenaltyPerTaxiJourney(index)
//            "weight_penalty_uncovered_visit" -> ref.weightPenaltyUncoveredVisit(index)
//            else -> error("no field $name on CareListWeightRef")
//        }
//        is CareListShiftRef -> when (name) {
//            "id" -> ref.id(index)
//            "rota_id" -> ref.rotaId(index)
//            "staff_id" -> ref.staffId(index)
//            "slot_id" -> ref.slotId(index)
//            "start_time" -> ref.startTime(index)
//            "end_time" -> ref.endTime(index)
//            "status" -> ref.status(index)
//            "clock_in" -> ref.clockIn(index)
//            "clock_out" -> ref.clockOut(index)
//            "rating" -> ref.rating(index)
//            else -> error("no field $name on CareListShiftRef")
//        }
//        is CareListTravelRef -> when (name) {
//            "id" -> ref.id(index)
//            "from_user_id" -> ref.fromUserId(index)
//            "to_user_id" -> ref.toUserId(index)
//            "car" -> ref.car(index)
//            "bike" -> ref.bike(index)
//            "walk" -> ref.walk(index)
//            "transit" -> ref.transit(index)
//            else -> error("no field $name on CareListTravelRef")
//        }
//        is CareListNearbyShiftRef -> when (name) {
//            "id" -> ref.id(index)
//            "min" -> ref.min(index)
//            "max" -> ref.max(index)
//            "postcode" -> ref.postcode(index)
//            else -> error("no field $name on CareListNearbyShiftRef")
//        }
//        is CareValidateRotaRef -> when (name) {
//            "save" -> ref.save(index)
//            else -> error("no field $name on CareValidateRotaRef")
//        }
//        is CareAiRotaRef -> when (name) {
//            "asset_id" -> ref.assetId(index)
//            "rota_id" -> ref.rotaId(index)
//            "availability" -> ref.availability(index)
//            else -> error("no field $name on CareAiRotaRef")
//        }
//        is CareAiClockInRef -> when (name) {
//            "post_id" -> ref.postId(index)
//            "shift_id" -> ref.shiftId(index)
//            "lat" -> ref.lat(index)
//            "lon" -> ref.lon(index)
//            "photo_asset_id" -> ref.photoAssetId(index)
//            else -> error("no field $name on CareAiClockInRef")
//        }
//        is CareAiClockOutRef -> when (name) {
//            "post_id" -> ref.postId(index)
//            "shift_id" -> ref.shiftId(index)
//            "lat" -> ref.lat(index)
//            "lon" -> ref.lon(index)
//            "photo_asset_id" -> ref.photoAssetId(index)
//            else -> error("no field $name on CareAiClockOutRef")
//        }
//        is ChatListPostRef -> when (name) {
//            "id" -> ref.id(index)
//            "user_id" -> ref.userId(index)
//            "post_type" -> ref.postType(index)
//            "timestamp" -> ref.timestamp(index)
//            else -> error("no field $name on ChatListPostRef")
//        }
//        is ChatListReplyRef -> when (name) {
//            "id" -> ref.id(index)
//            "post_id" -> ref.postId(index)
//            "user_id" -> ref.userId(index)
//            "asset_id" -> ref.assetId(index)
//            else -> error("no field $name on ChatListReplyRef")
//        }
//        is ChatListReadRef -> when (name) {
//            "id" -> ref.id(index)
//            "user_id" -> ref.userId(index)
//            "post_id" -> ref.postId(index)
//            "timestamp" -> ref.timestamp(index)
//            else -> error("no field $name on ChatListReadRef")
//        }
//        is ChatPinRef -> when (name) {
//            "id" -> ref.id(index)
//            "user_id" -> ref.userId(index)
//            "post_id" -> ref.postId(index)
//            "pinned" -> ref.pinned(index)
//            else -> error("no field $name on ChatPinRef")
//        }
//        is ChatReplyRef -> when (name) {
//            "post_id" -> ref.postId(index)
//            "link_type" -> ref.linkType(index)
//            else -> error("no field $name on ChatReplyRef")
//        }
//        is ChatListPostFilterRef -> when (name) {
//            else -> error("no field $name on ChatListPostFilterRef")
//        }
//        is GeoListGeoRef -> when (name) {
//            "id" -> ref.id(index)
//            "lat" -> ref.lat(index)
//            "long" -> ref.long(index)
//            "country" -> ref.country(index)
//            "postcode" -> ref.postcode(index)
//            else -> error("no field $name on GeoListGeoRef")
//        }
//        is GeoListTrackerRef -> when (name) {
//            "id" -> ref.id(index)
//            "user_id" -> ref.userId(index)
//            "lat" -> ref.lat(index)
//            "long" -> ref.long(index)
//            "timestamp" -> ref.timestamp(index)
//            else -> error("no field $name on GeoListTrackerRef")
//        }
//        is AssetListFileRef -> when (name) {
//            "id" -> ref.id(index)
//            "user_id" -> ref.userId(index)
//            "asset_type" -> ref.assetType(index)
//            "mime" -> ref.mime(index)
//            "permission" -> ref.permission(index)
//            else -> error("no field $name on AssetListFileRef")
//        }
//        is MusicListLineRef -> when (name) {
//            "id" -> ref.id(index)
//            "asset_id" -> ref.assetId(index)
//            else -> error("no field $name on MusicListLineRef")
//        }
//        is MusicListPartRef -> when (name) {
//            "id" -> ref.id(index)
//            "line_id" -> ref.lineId(index)
//            "word_id" -> ref.wordId(index)
//            "sort" -> ref.sort(index)
//            "start" -> ref.start(index)
//            "end" -> ref.end(index)
//            else -> error("no field $name on MusicListPartRef")
//        }
//        is MusicListAnnotationRef -> when (name) {
//            "id" -> ref.id(index)
//            "line_id" -> ref.lineId(index)
//            "annotation_type" -> ref.annotationType(index)
//            "value" -> ref.value(index)
//            else -> error("no field $name on MusicListAnnotationRef")
//        }
//        is MusicListGenreRef -> when (name) {
//            "id" -> ref.id(index)
//            "value" -> ref.value(index)
//            else -> error("no field $name on MusicListGenreRef")
//        }
//        is MusicExtractAssetRef -> when (name) {
//            "asset_id" -> ref.assetId(index)
//            "extract_type" -> ref.extractType(index)
//            else -> error("no field $name on MusicExtractAssetRef")
//        }
//        is GraphListLinkRef -> when (name) {
//            "id" -> ref.id(index)
//            "a_id" -> ref.aId(index)
//            "b_id" -> ref.bId(index)
//            "link_type" -> ref.linkType(index)
//            else -> error("no field $name on GraphListLinkRef")
//        }
//        is GraphListGroupRef -> when (name) {
//            "id" -> ref.id(index)
//            "name" -> ref.name(index)
//            else -> error("no field $name on GraphListGroupRef")
//        }
//        is LocaleListLangRef -> when (name) {
//            "id" -> ref.id(index)
//            "code2" -> ref.code2(index)
//            else -> error("no field $name on LocaleListLangRef")
//        }
//        is LocaleListWordRef -> when (name) {
//            "id" -> ref.id(index)
//            "lang_id" -> ref.langId(index)
//            "text" -> ref.text(index)
//            else -> error("no field $name on LocaleListWordRef")
//        }
//        is PaymentListPaymentRef -> when (name) {
//            "id" -> ref.id(index)
//            "user_id" -> ref.userId(index)
//            "b_id" -> ref.bId(index)
//            "pence" -> ref.pence(index)
//            "timestamp" -> ref.timestamp(index)
//            "until" -> ref.until(index)
//            else -> error("no field $name on PaymentListPaymentRef")
//        }
//        is RotaAiRulesRef -> when (name) {
//            "post_id" -> ref.postId(index)
//            else -> error("no field $name on RotaAiRulesRef")
//        }
//        is RotaGenerateRef -> when (name) {
//            "post_id" -> ref.postId(index)
//            "records_text_id" -> ref.recordsTextId(index)
//            "strictness" -> ref.strictness(index)
//            "favor" -> ref.favor(index)
//            "lawless" -> ref.lawless(index)
//            "compute" -> ref.compute(index)
//            else -> error("no field $name on RotaGenerateRef")
//        }
//        is LogListLogRef -> when (name) {
//            "id" -> ref.id(index)
//            "asset_id" -> ref.assetId(index)
//            "password" -> ref.password(index)
//            "timestamp" -> ref.timestamp(index)
//            else -> error("no field $name on LogListLogRef")
//        }
//        is LogReadEntryRef -> when (name) {
//            "log_id" -> ref.logId(index)
//            "skip" -> ref.skip(index)
//            "count" -> ref.count(index)
//            else -> error("no field $name on LogReadEntryRef")
//        }
//        is UiListInstanceRef -> when (name) {
//            "id" -> ref.id(index)
//            "user_id" -> ref.userId(index)
//            "screen_id" -> ref.screenId(index)
//            "arg_a" -> ref.argA(index)
//            "asset_id" -> ref.assetId(index)
//            else -> error("no field $name on UiListInstanceRef")
//        }
//        is UiHclToAstRef -> when (name) {
//            else -> error("no field $name on UiHclToAstRef")
//        }
//        is UiAstToHclRef -> when (name) {
//            else -> error("no field $name on UiAstToHclRef")
//        }
//        is UserListOrgRef -> when (name) {
//            "id" -> ref.id(index)
//            "name" -> ref.name(index)
//            else -> error("no field $name on UserListOrgRef")
//        }
//        is UserListIdRef -> when (name) {
//            "id" -> ref.id(index)
//            "user_type" -> ref.userType(index)
//            "password" -> ref.password(index)
//            "asset_id" -> ref.assetId(index)
//            else -> error("no field $name on UserListIdRef")
//        }
//        is UserListOrgLinkRef -> when (name) {
//            "id" -> ref.id(index)
//            "org_id" -> ref.orgId(index)
//            "b_id" -> ref.bId(index)
//            "b_kind" -> ref.bKind(index)
//            else -> error("no field $name on UserListOrgLinkRef")
//        }
//        is UserListPersonalRef -> when (name) {
//            "id" -> ref.id(index)
//            "user_id" -> ref.userId(index)
//            "date_of_birth" -> ref.dateOfBirth(index)
//            "gender" -> ref.gender(index)
//            "first_name" -> ref.firstName(index)
//            "last_name" -> ref.lastName(index)
//            else -> error("no field $name on UserListPersonalRef")
//        }
//        is UserListMetaRef -> when (name) {
//            "id" -> ref.id(index)
//            "user_id" -> ref.userId(index)
//            "availability" -> ref.availability(index)
//            "break_mins" -> ref.breakMins(index)
//            "break_required_after_mins" -> ref.breakRequiredAfterMins(index)
//            "transport" -> ref.transport(index)
//            "distinct_staff_per_day" -> ref.distinctStaffPerDay(index)
//            "staff_call_per_day" -> ref.staffCallPerDay(index)
//            "username" -> ref.username(index)
//            else -> error("no field $name on UserListMetaRef")
//        }
//        is UserGetName1000Ref -> when (name) {
//            else -> error("no field $name on UserGetName1000Ref")
//        }
//        is UserNameSearchRef -> when (name) {
//            else -> error("no field $name on UserNameSearchRef")
//        }
//        else -> error("not a ref: $ref")
//    }
//
//    override fun size(ref: Any?): Int = when (ref) {
//        is CareListTaskRef -> ref.size
//        is CareListDocRef -> ref.size
//        is CareListRotaRef -> ref.size
//        is CareListWhitelistRef -> ref.size
//        is CareListHolidayRef -> ref.size
//        is CareListSlotRef -> ref.size
//        is CareListWeightRef -> ref.size
//        is CareListShiftRef -> ref.size
//        is CareListTravelRef -> ref.size
//        is CareListNearbyShiftRef -> ref.size
//        is CareValidateRotaRef -> ref.size
//        is CareAiRotaRef -> ref.size
//        is CareAiClockInRef -> ref.size
//        is CareAiClockOutRef -> ref.size
//        is ChatListPostRef -> ref.size
//        is ChatListReplyRef -> ref.size
//        is ChatListReadRef -> ref.size
//        is ChatPinRef -> ref.size
//        is ChatReplyRef -> ref.size
//        is ChatListPostFilterRef -> ref.size
//        is GeoListGeoRef -> ref.size
//        is GeoListTrackerRef -> ref.size
//        is AssetListFileRef -> ref.size
//        is MusicListLineRef -> ref.size
//        is MusicListPartRef -> ref.size
//        is MusicListAnnotationRef -> ref.size
//        is MusicListGenreRef -> ref.size
//        is MusicExtractAssetRef -> ref.size
//        is GraphListLinkRef -> ref.size
//        is GraphListGroupRef -> ref.size
//        is LocaleListLangRef -> ref.size
//        is LocaleListWordRef -> ref.size
//        is PaymentListPaymentRef -> ref.size
//        is RotaAiRulesRef -> ref.size
//        is RotaGenerateRef -> ref.size
//        is LogListLogRef -> ref.size
//        is LogReadEntryRef -> ref.size
//        is UiListInstanceRef -> ref.size
//        is UiHclToAstRef -> ref.size
//        is UiAstToHclRef -> ref.size
//        is UserListOrgRef -> ref.size
//        is UserListIdRef -> ref.size
//        is UserListOrgLinkRef -> ref.size
//        is UserListPersonalRef -> ref.size
//        is UserListMetaRef -> ref.size
//        is UserGetName1000Ref -> ref.size
//        is UserNameSearchRef -> ref.size
//        else -> error("not a ref: $ref")
//    }
//
//    override fun fields(ref: Any?): List<String> = when (ref) {
//        is CareListTaskRef -> listOf("id", "user_id", "slot_id", "task_type")
//        is CareListDocRef -> listOf("id", "user_id", "b_id", "doc_type")
//        is CareListRotaRef -> listOf("id", "user_id", "timestamp")
//        is CareListWhitelistRef -> listOf("id", "staff_id", "b_id", "b_kind")
//        is CareListHolidayRef -> listOf("id", "staff_id", "availability", "is_on", "reason")
//        is CareListSlotRef -> listOf("id", "user_id", "start_time", "end_time", "duration_mins", "earliest_start", "latest_start", "ideal_start", "permissioned_from", "permissioned_to", "weight", "max_late_mins", "max_early_leave_min", "staffs_early_leave_count", "staffs_required", "availability", "slot_type", "gender")
//        is CareListWeightRef -> listOf("id", "weight_penalty_uncovered_high_priority_multiplier", "weight_min_same_client_gap_mins", "weight_penalty_non_preferred_worker", "weight_penalty_partial_double_up", "weight_penalty_per_minute_early_leave", "weight_penalty_per_minute_late", "weight_penalty_per_minute_permissioned_stretch", "weight_penalty_per_minute_start_moved", "weight_penalty_per_minute_travel", "weight_penalty_per_taxi_journey", "weight_penalty_uncovered_visit")
//        is CareListShiftRef -> listOf("id", "rota_id", "staff_id", "slot_id", "start_time", "end_time", "status", "clock_in", "clock_out", "rating")
//        is CareListTravelRef -> listOf("id", "from_user_id", "to_user_id", "car", "bike", "walk", "transit")
//        is CareListNearbyShiftRef -> listOf("id", "min", "max", "postcode")
//        is CareValidateRotaRef -> listOf("save")
//        is CareAiRotaRef -> listOf("asset_id", "rota_id", "availability")
//        is CareAiClockInRef -> listOf("post_id", "shift_id", "lat", "lon", "photo_asset_id")
//        is CareAiClockOutRef -> listOf("post_id", "shift_id", "lat", "lon", "photo_asset_id")
//        is ChatListPostRef -> listOf("id", "user_id", "post_type", "timestamp")
//        is ChatListReplyRef -> listOf("id", "post_id", "user_id", "asset_id")
//        is ChatListReadRef -> listOf("id", "user_id", "post_id", "timestamp")
//        is ChatPinRef -> listOf("id", "user_id", "post_id", "pinned")
//        is ChatReplyRef -> listOf("post_id", "link_type")
//        is ChatListPostFilterRef -> listOf()
//        is GeoListGeoRef -> listOf("id", "lat", "long", "country", "postcode")
//        is GeoListTrackerRef -> listOf("id", "user_id", "lat", "long", "timestamp")
//        is AssetListFileRef -> listOf("id", "user_id", "asset_type", "mime", "permission")
//        is MusicListLineRef -> listOf("id", "asset_id")
//        is MusicListPartRef -> listOf("id", "line_id", "word_id", "sort", "start", "end")
//        is MusicListAnnotationRef -> listOf("id", "line_id", "annotation_type", "value")
//        is MusicListGenreRef -> listOf("id", "value")
//        is MusicExtractAssetRef -> listOf("asset_id", "extract_type")
//        is GraphListLinkRef -> listOf("id", "a_id", "b_id", "link_type")
//        is GraphListGroupRef -> listOf("id", "name")
//        is LocaleListLangRef -> listOf("id", "code2")
//        is LocaleListWordRef -> listOf("id", "lang_id", "text")
//        is PaymentListPaymentRef -> listOf("id", "user_id", "b_id", "pence", "timestamp", "until")
//        is RotaAiRulesRef -> listOf("post_id")
//        is RotaGenerateRef -> listOf("post_id", "records_text_id", "strictness", "favor", "lawless", "compute")
//        is LogListLogRef -> listOf("id", "asset_id", "password", "timestamp")
//        is LogReadEntryRef -> listOf("log_id", "skip", "count")
//        is UiListInstanceRef -> listOf("id", "user_id", "screen_id", "arg_a", "asset_id")
//        is UiHclToAstRef -> listOf()
//        is UiAstToHclRef -> listOf()
//        is UserListOrgRef -> listOf("id", "name")
//        is UserListIdRef -> listOf("id", "user_type", "password", "asset_id")
//        is UserListOrgLinkRef -> listOf("id", "org_id", "b_id", "b_kind")
//        is UserListPersonalRef -> listOf("id", "user_id", "date_of_birth", "gender", "first_name", "last_name")
//        is UserListMetaRef -> listOf("id", "user_id", "availability", "break_mins", "break_required_after_mins", "transport", "distinct_staff_per_day", "staff_call_per_day", "username")
//        is UserGetName1000Ref -> listOf()
//        is UserNameSearchRef -> listOf()
//        else -> error("not a ref: $ref")
//    }
//
//    override fun ops(name: String, ops: List<String>): ULong = when (name) {
//        "care.list_task" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> CareService.ListTask.OPS_ID_EQ
//            "id_gt" -> CareService.ListTask.OPS_ID_GT
//            "id_gte" -> CareService.ListTask.OPS_ID_GTE
//            "id_lt" -> CareService.ListTask.OPS_ID_LT
//            "id_lte" -> CareService.ListTask.OPS_ID_LTE
//            "user_id_eq" -> CareService.ListTask.OPS_USER_ID_EQ
//            "user_id_gt" -> CareService.ListTask.OPS_USER_ID_GT
//            "user_id_gte" -> CareService.ListTask.OPS_USER_ID_GTE
//            "user_id_lt" -> CareService.ListTask.OPS_USER_ID_LT
//            "user_id_lte" -> CareService.ListTask.OPS_USER_ID_LTE
//            "slot_id_eq" -> CareService.ListTask.OPS_SLOT_ID_EQ
//            "slot_id_gt" -> CareService.ListTask.OPS_SLOT_ID_GT
//            "slot_id_gte" -> CareService.ListTask.OPS_SLOT_ID_GTE
//            "slot_id_lt" -> CareService.ListTask.OPS_SLOT_ID_LT
//            "slot_id_lte" -> CareService.ListTask.OPS_SLOT_ID_LTE
//            "task_type_eq" -> CareService.ListTask.OPS_TASK_TYPE_EQ
//            "task_type_gt" -> CareService.ListTask.OPS_TASK_TYPE_GT
//            "task_type_gte" -> CareService.ListTask.OPS_TASK_TYPE_GTE
//            "task_type_lt" -> CareService.ListTask.OPS_TASK_TYPE_LT
//            "task_type_lte" -> CareService.ListTask.OPS_TASK_TYPE_LTE
//            else -> error("no op $op on care.list_task")
//        } }
//        "care.list_doc" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> CareService.ListDoc.OPS_ID_EQ
//            "id_gt" -> CareService.ListDoc.OPS_ID_GT
//            "id_gte" -> CareService.ListDoc.OPS_ID_GTE
//            "id_lt" -> CareService.ListDoc.OPS_ID_LT
//            "id_lte" -> CareService.ListDoc.OPS_ID_LTE
//            "user_id_eq" -> CareService.ListDoc.OPS_USER_ID_EQ
//            "user_id_gt" -> CareService.ListDoc.OPS_USER_ID_GT
//            "user_id_gte" -> CareService.ListDoc.OPS_USER_ID_GTE
//            "user_id_lt" -> CareService.ListDoc.OPS_USER_ID_LT
//            "user_id_lte" -> CareService.ListDoc.OPS_USER_ID_LTE
//            "b_id_eq" -> CareService.ListDoc.OPS_B_ID_EQ
//            "b_id_gt" -> CareService.ListDoc.OPS_B_ID_GT
//            "b_id_gte" -> CareService.ListDoc.OPS_B_ID_GTE
//            "b_id_lt" -> CareService.ListDoc.OPS_B_ID_LT
//            "b_id_lte" -> CareService.ListDoc.OPS_B_ID_LTE
//            "doc_type_eq" -> CareService.ListDoc.OPS_DOC_TYPE_EQ
//            "doc_type_gt" -> CareService.ListDoc.OPS_DOC_TYPE_GT
//            "doc_type_gte" -> CareService.ListDoc.OPS_DOC_TYPE_GTE
//            "doc_type_lt" -> CareService.ListDoc.OPS_DOC_TYPE_LT
//            "doc_type_lte" -> CareService.ListDoc.OPS_DOC_TYPE_LTE
//            else -> error("no op $op on care.list_doc")
//        } }
//        "care.list_rota" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> CareService.ListRota.OPS_ID_EQ
//            "id_gt" -> CareService.ListRota.OPS_ID_GT
//            "id_gte" -> CareService.ListRota.OPS_ID_GTE
//            "id_lt" -> CareService.ListRota.OPS_ID_LT
//            "id_lte" -> CareService.ListRota.OPS_ID_LTE
//            "user_id_eq" -> CareService.ListRota.OPS_USER_ID_EQ
//            "user_id_gt" -> CareService.ListRota.OPS_USER_ID_GT
//            "user_id_gte" -> CareService.ListRota.OPS_USER_ID_GTE
//            "user_id_lt" -> CareService.ListRota.OPS_USER_ID_LT
//            "user_id_lte" -> CareService.ListRota.OPS_USER_ID_LTE
//            "timestamp_eq" -> CareService.ListRota.OPS_TIMESTAMP_EQ
//            "timestamp_gt" -> CareService.ListRota.OPS_TIMESTAMP_GT
//            "timestamp_gte" -> CareService.ListRota.OPS_TIMESTAMP_GTE
//            "timestamp_lt" -> CareService.ListRota.OPS_TIMESTAMP_LT
//            "timestamp_lte" -> CareService.ListRota.OPS_TIMESTAMP_LTE
//            else -> error("no op $op on care.list_rota")
//        } }
//        "care.list_whitelist" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> CareService.ListWhitelist.OPS_ID_EQ
//            "id_gt" -> CareService.ListWhitelist.OPS_ID_GT
//            "id_gte" -> CareService.ListWhitelist.OPS_ID_GTE
//            "id_lt" -> CareService.ListWhitelist.OPS_ID_LT
//            "id_lte" -> CareService.ListWhitelist.OPS_ID_LTE
//            "staff_id_eq" -> CareService.ListWhitelist.OPS_STAFF_ID_EQ
//            "staff_id_gt" -> CareService.ListWhitelist.OPS_STAFF_ID_GT
//            "staff_id_gte" -> CareService.ListWhitelist.OPS_STAFF_ID_GTE
//            "staff_id_lt" -> CareService.ListWhitelist.OPS_STAFF_ID_LT
//            "staff_id_lte" -> CareService.ListWhitelist.OPS_STAFF_ID_LTE
//            "b_id_eq" -> CareService.ListWhitelist.OPS_B_ID_EQ
//            "b_id_gt" -> CareService.ListWhitelist.OPS_B_ID_GT
//            "b_id_gte" -> CareService.ListWhitelist.OPS_B_ID_GTE
//            "b_id_lt" -> CareService.ListWhitelist.OPS_B_ID_LT
//            "b_id_lte" -> CareService.ListWhitelist.OPS_B_ID_LTE
//            "b_kind_eq" -> CareService.ListWhitelist.OPS_B_KIND_EQ
//            "b_kind_gt" -> CareService.ListWhitelist.OPS_B_KIND_GT
//            "b_kind_gte" -> CareService.ListWhitelist.OPS_B_KIND_GTE
//            "b_kind_lt" -> CareService.ListWhitelist.OPS_B_KIND_LT
//            "b_kind_lte" -> CareService.ListWhitelist.OPS_B_KIND_LTE
//            else -> error("no op $op on care.list_whitelist")
//        } }
//        "care.list_holiday" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> CareService.ListHoliday.OPS_ID_EQ
//            "id_gt" -> CareService.ListHoliday.OPS_ID_GT
//            "id_gte" -> CareService.ListHoliday.OPS_ID_GTE
//            "id_lt" -> CareService.ListHoliday.OPS_ID_LT
//            "id_lte" -> CareService.ListHoliday.OPS_ID_LTE
//            "staff_id_eq" -> CareService.ListHoliday.OPS_STAFF_ID_EQ
//            "staff_id_gt" -> CareService.ListHoliday.OPS_STAFF_ID_GT
//            "staff_id_gte" -> CareService.ListHoliday.OPS_STAFF_ID_GTE
//            "staff_id_lt" -> CareService.ListHoliday.OPS_STAFF_ID_LT
//            "staff_id_lte" -> CareService.ListHoliday.OPS_STAFF_ID_LTE
//            "availability_eq" -> CareService.ListHoliday.OPS_AVAILABILITY_EQ
//            "availability_gt" -> CareService.ListHoliday.OPS_AVAILABILITY_GT
//            "availability_gte" -> CareService.ListHoliday.OPS_AVAILABILITY_GTE
//            "availability_lt" -> CareService.ListHoliday.OPS_AVAILABILITY_LT
//            "availability_lte" -> CareService.ListHoliday.OPS_AVAILABILITY_LTE
//            "is_on_eq" -> CareService.ListHoliday.OPS_IS_ON_EQ
//            "is_on_gt" -> CareService.ListHoliday.OPS_IS_ON_GT
//            "is_on_gte" -> CareService.ListHoliday.OPS_IS_ON_GTE
//            "is_on_lt" -> CareService.ListHoliday.OPS_IS_ON_LT
//            "is_on_lte" -> CareService.ListHoliday.OPS_IS_ON_LTE
//            "reason_eq" -> CareService.ListHoliday.OPS_REASON_EQ
//            "reason_starts_with" -> CareService.ListHoliday.OPS_REASON_STARTS_WITH
//            "reason_contains" -> CareService.ListHoliday.OPS_REASON_CONTAINS
//            else -> error("no op $op on care.list_holiday")
//        } }
//        "care.list_slot" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> CareService.ListSlot.OPS_ID_EQ
//            "id_gt" -> CareService.ListSlot.OPS_ID_GT
//            "id_gte" -> CareService.ListSlot.OPS_ID_GTE
//            "id_lt" -> CareService.ListSlot.OPS_ID_LT
//            "id_lte" -> CareService.ListSlot.OPS_ID_LTE
//            "user_id_eq" -> CareService.ListSlot.OPS_USER_ID_EQ
//            "user_id_gt" -> CareService.ListSlot.OPS_USER_ID_GT
//            "user_id_gte" -> CareService.ListSlot.OPS_USER_ID_GTE
//            "user_id_lt" -> CareService.ListSlot.OPS_USER_ID_LT
//            "user_id_lte" -> CareService.ListSlot.OPS_USER_ID_LTE
//            "start_time_eq" -> CareService.ListSlot.OPS_START_TIME_EQ
//            "start_time_gt" -> CareService.ListSlot.OPS_START_TIME_GT
//            "start_time_gte" -> CareService.ListSlot.OPS_START_TIME_GTE
//            "start_time_lt" -> CareService.ListSlot.OPS_START_TIME_LT
//            "start_time_lte" -> CareService.ListSlot.OPS_START_TIME_LTE
//            "end_time_eq" -> CareService.ListSlot.OPS_END_TIME_EQ
//            "end_time_gt" -> CareService.ListSlot.OPS_END_TIME_GT
//            "end_time_gte" -> CareService.ListSlot.OPS_END_TIME_GTE
//            "end_time_lt" -> CareService.ListSlot.OPS_END_TIME_LT
//            "end_time_lte" -> CareService.ListSlot.OPS_END_TIME_LTE
//            "duration_mins_eq" -> CareService.ListSlot.OPS_DURATION_MINS_EQ
//            "duration_mins_gt" -> CareService.ListSlot.OPS_DURATION_MINS_GT
//            "duration_mins_gte" -> CareService.ListSlot.OPS_DURATION_MINS_GTE
//            "duration_mins_lt" -> CareService.ListSlot.OPS_DURATION_MINS_LT
//            "duration_mins_lte" -> CareService.ListSlot.OPS_DURATION_MINS_LTE
//            "earliest_start_eq" -> CareService.ListSlot.OPS_EARLIEST_START_EQ
//            "earliest_start_gt" -> CareService.ListSlot.OPS_EARLIEST_START_GT
//            "earliest_start_gte" -> CareService.ListSlot.OPS_EARLIEST_START_GTE
//            "earliest_start_lt" -> CareService.ListSlot.OPS_EARLIEST_START_LT
//            "earliest_start_lte" -> CareService.ListSlot.OPS_EARLIEST_START_LTE
//            "latest_start_eq" -> CareService.ListSlot.OPS_LATEST_START_EQ
//            "latest_start_gt" -> CareService.ListSlot.OPS_LATEST_START_GT
//            "latest_start_gte" -> CareService.ListSlot.OPS_LATEST_START_GTE
//            "latest_start_lt" -> CareService.ListSlot.OPS_LATEST_START_LT
//            "latest_start_lte" -> CareService.ListSlot.OPS_LATEST_START_LTE
//            "ideal_start_eq" -> CareService.ListSlot.OPS_IDEAL_START_EQ
//            "ideal_start_gt" -> CareService.ListSlot.OPS_IDEAL_START_GT
//            "ideal_start_gte" -> CareService.ListSlot.OPS_IDEAL_START_GTE
//            "ideal_start_lt" -> CareService.ListSlot.OPS_IDEAL_START_LT
//            "ideal_start_lte" -> CareService.ListSlot.OPS_IDEAL_START_LTE
//            "permissioned_from_eq" -> CareService.ListSlot.OPS_PERMISSIONED_FROM_EQ
//            "permissioned_from_gt" -> CareService.ListSlot.OPS_PERMISSIONED_FROM_GT
//            "permissioned_from_gte" -> CareService.ListSlot.OPS_PERMISSIONED_FROM_GTE
//            "permissioned_from_lt" -> CareService.ListSlot.OPS_PERMISSIONED_FROM_LT
//            "permissioned_from_lte" -> CareService.ListSlot.OPS_PERMISSIONED_FROM_LTE
//            "permissioned_to_eq" -> CareService.ListSlot.OPS_PERMISSIONED_TO_EQ
//            "permissioned_to_gt" -> CareService.ListSlot.OPS_PERMISSIONED_TO_GT
//            "permissioned_to_gte" -> CareService.ListSlot.OPS_PERMISSIONED_TO_GTE
//            "permissioned_to_lt" -> CareService.ListSlot.OPS_PERMISSIONED_TO_LT
//            "permissioned_to_lte" -> CareService.ListSlot.OPS_PERMISSIONED_TO_LTE
//            "weight_eq" -> CareService.ListSlot.OPS_WEIGHT_EQ
//            "weight_gt" -> CareService.ListSlot.OPS_WEIGHT_GT
//            "weight_gte" -> CareService.ListSlot.OPS_WEIGHT_GTE
//            "weight_lt" -> CareService.ListSlot.OPS_WEIGHT_LT
//            "weight_lte" -> CareService.ListSlot.OPS_WEIGHT_LTE
//            "max_late_mins_eq" -> CareService.ListSlot.OPS_MAX_LATE_MINS_EQ
//            "max_late_mins_gt" -> CareService.ListSlot.OPS_MAX_LATE_MINS_GT
//            "max_late_mins_gte" -> CareService.ListSlot.OPS_MAX_LATE_MINS_GTE
//            "max_late_mins_lt" -> CareService.ListSlot.OPS_MAX_LATE_MINS_LT
//            "max_late_mins_lte" -> CareService.ListSlot.OPS_MAX_LATE_MINS_LTE
//            "max_early_leave_min_eq" -> CareService.ListSlot.OPS_MAX_EARLY_LEAVE_MIN_EQ
//            "max_early_leave_min_gt" -> CareService.ListSlot.OPS_MAX_EARLY_LEAVE_MIN_GT
//            "max_early_leave_min_gte" -> CareService.ListSlot.OPS_MAX_EARLY_LEAVE_MIN_GTE
//            "max_early_leave_min_lt" -> CareService.ListSlot.OPS_MAX_EARLY_LEAVE_MIN_LT
//            "max_early_leave_min_lte" -> CareService.ListSlot.OPS_MAX_EARLY_LEAVE_MIN_LTE
//            "staffs_early_leave_count_eq" -> CareService.ListSlot.OPS_STAFFS_EARLY_LEAVE_COUNT_EQ
//            "staffs_early_leave_count_gt" -> CareService.ListSlot.OPS_STAFFS_EARLY_LEAVE_COUNT_GT
//            "staffs_early_leave_count_gte" -> CareService.ListSlot.OPS_STAFFS_EARLY_LEAVE_COUNT_GTE
//            "staffs_early_leave_count_lt" -> CareService.ListSlot.OPS_STAFFS_EARLY_LEAVE_COUNT_LT
//            "staffs_early_leave_count_lte" -> CareService.ListSlot.OPS_STAFFS_EARLY_LEAVE_COUNT_LTE
//            "staffs_required_eq" -> CareService.ListSlot.OPS_STAFFS_REQUIRED_EQ
//            "staffs_required_gt" -> CareService.ListSlot.OPS_STAFFS_REQUIRED_GT
//            "staffs_required_gte" -> CareService.ListSlot.OPS_STAFFS_REQUIRED_GTE
//            "staffs_required_lt" -> CareService.ListSlot.OPS_STAFFS_REQUIRED_LT
//            "staffs_required_lte" -> CareService.ListSlot.OPS_STAFFS_REQUIRED_LTE
//            "availability_eq" -> CareService.ListSlot.OPS_AVAILABILITY_EQ
//            "availability_gt" -> CareService.ListSlot.OPS_AVAILABILITY_GT
//            "availability_gte" -> CareService.ListSlot.OPS_AVAILABILITY_GTE
//            "availability_lt" -> CareService.ListSlot.OPS_AVAILABILITY_LT
//            "availability_lte" -> CareService.ListSlot.OPS_AVAILABILITY_LTE
//            "slot_type_eq" -> CareService.ListSlot.OPS_SLOT_TYPE_EQ
//            "slot_type_gt" -> CareService.ListSlot.OPS_SLOT_TYPE_GT
//            "slot_type_gte" -> CareService.ListSlot.OPS_SLOT_TYPE_GTE
//            "slot_type_lt" -> CareService.ListSlot.OPS_SLOT_TYPE_LT
//            "slot_type_lte" -> CareService.ListSlot.OPS_SLOT_TYPE_LTE
//            "gender_eq" -> CareService.ListSlot.OPS_GENDER_EQ
//            "gender_gt" -> CareService.ListSlot.OPS_GENDER_GT
//            "gender_gte" -> CareService.ListSlot.OPS_GENDER_GTE
//            "gender_lt" -> CareService.ListSlot.OPS_GENDER_LT
//            "gender_lte" -> CareService.ListSlot.OPS_GENDER_LTE
//            else -> error("no op $op on care.list_slot")
//        } }
//        "care.list_weight" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> CareService.ListWeight.OPS_ID_EQ
//            "id_gt" -> CareService.ListWeight.OPS_ID_GT
//            "id_gte" -> CareService.ListWeight.OPS_ID_GTE
//            "id_lt" -> CareService.ListWeight.OPS_ID_LT
//            "id_lte" -> CareService.ListWeight.OPS_ID_LTE
//            "weight_penalty_uncovered_high_priority_multiplier_eq" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_UNCOVERED_HIGH_PRIORITY_MULTIPLIER_EQ
//            "weight_penalty_uncovered_high_priority_multiplier_gt" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_UNCOVERED_HIGH_PRIORITY_MULTIPLIER_GT
//            "weight_penalty_uncovered_high_priority_multiplier_gte" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_UNCOVERED_HIGH_PRIORITY_MULTIPLIER_GTE
//            "weight_penalty_uncovered_high_priority_multiplier_lt" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_UNCOVERED_HIGH_PRIORITY_MULTIPLIER_LT
//            "weight_penalty_uncovered_high_priority_multiplier_lte" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_UNCOVERED_HIGH_PRIORITY_MULTIPLIER_LTE
//            "weight_min_same_client_gap_mins_eq" -> CareService.ListWeight.OPS_WEIGHT_MIN_SAME_CLIENT_GAP_MINS_EQ
//            "weight_min_same_client_gap_mins_gt" -> CareService.ListWeight.OPS_WEIGHT_MIN_SAME_CLIENT_GAP_MINS_GT
//            "weight_min_same_client_gap_mins_gte" -> CareService.ListWeight.OPS_WEIGHT_MIN_SAME_CLIENT_GAP_MINS_GTE
//            "weight_min_same_client_gap_mins_lt" -> CareService.ListWeight.OPS_WEIGHT_MIN_SAME_CLIENT_GAP_MINS_LT
//            "weight_min_same_client_gap_mins_lte" -> CareService.ListWeight.OPS_WEIGHT_MIN_SAME_CLIENT_GAP_MINS_LTE
//            "weight_penalty_non_preferred_worker_eq" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_NON_PREFERRED_WORKER_EQ
//            "weight_penalty_non_preferred_worker_gt" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_NON_PREFERRED_WORKER_GT
//            "weight_penalty_non_preferred_worker_gte" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_NON_PREFERRED_WORKER_GTE
//            "weight_penalty_non_preferred_worker_lt" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_NON_PREFERRED_WORKER_LT
//            "weight_penalty_non_preferred_worker_lte" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_NON_PREFERRED_WORKER_LTE
//            "weight_penalty_partial_double_up_eq" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PARTIAL_DOUBLE_UP_EQ
//            "weight_penalty_partial_double_up_gt" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PARTIAL_DOUBLE_UP_GT
//            "weight_penalty_partial_double_up_gte" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PARTIAL_DOUBLE_UP_GTE
//            "weight_penalty_partial_double_up_lt" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PARTIAL_DOUBLE_UP_LT
//            "weight_penalty_partial_double_up_lte" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PARTIAL_DOUBLE_UP_LTE
//            "weight_penalty_per_minute_early_leave_eq" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_MINUTE_EARLY_LEAVE_EQ
//            "weight_penalty_per_minute_early_leave_gt" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_MINUTE_EARLY_LEAVE_GT
//            "weight_penalty_per_minute_early_leave_gte" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_MINUTE_EARLY_LEAVE_GTE
//            "weight_penalty_per_minute_early_leave_lt" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_MINUTE_EARLY_LEAVE_LT
//            "weight_penalty_per_minute_early_leave_lte" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_MINUTE_EARLY_LEAVE_LTE
//            "weight_penalty_per_minute_late_eq" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_MINUTE_LATE_EQ
//            "weight_penalty_per_minute_late_gt" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_MINUTE_LATE_GT
//            "weight_penalty_per_minute_late_gte" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_MINUTE_LATE_GTE
//            "weight_penalty_per_minute_late_lt" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_MINUTE_LATE_LT
//            "weight_penalty_per_minute_late_lte" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_MINUTE_LATE_LTE
//            "weight_penalty_per_minute_permissioned_stretch_eq" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_MINUTE_PERMISSIONED_STRETCH_EQ
//            "weight_penalty_per_minute_permissioned_stretch_gt" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_MINUTE_PERMISSIONED_STRETCH_GT
//            "weight_penalty_per_minute_permissioned_stretch_gte" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_MINUTE_PERMISSIONED_STRETCH_GTE
//            "weight_penalty_per_minute_permissioned_stretch_lt" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_MINUTE_PERMISSIONED_STRETCH_LT
//            "weight_penalty_per_minute_permissioned_stretch_lte" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_MINUTE_PERMISSIONED_STRETCH_LTE
//            "weight_penalty_per_minute_start_moved_eq" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_MINUTE_START_MOVED_EQ
//            "weight_penalty_per_minute_start_moved_gt" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_MINUTE_START_MOVED_GT
//            "weight_penalty_per_minute_start_moved_gte" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_MINUTE_START_MOVED_GTE
//            "weight_penalty_per_minute_start_moved_lt" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_MINUTE_START_MOVED_LT
//            "weight_penalty_per_minute_start_moved_lte" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_MINUTE_START_MOVED_LTE
//            "weight_penalty_per_minute_travel_eq" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_MINUTE_TRAVEL_EQ
//            "weight_penalty_per_minute_travel_gt" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_MINUTE_TRAVEL_GT
//            "weight_penalty_per_minute_travel_gte" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_MINUTE_TRAVEL_GTE
//            "weight_penalty_per_minute_travel_lt" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_MINUTE_TRAVEL_LT
//            "weight_penalty_per_minute_travel_lte" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_MINUTE_TRAVEL_LTE
//            "weight_penalty_per_taxi_journey_eq" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_TAXI_JOURNEY_EQ
//            "weight_penalty_per_taxi_journey_gt" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_TAXI_JOURNEY_GT
//            "weight_penalty_per_taxi_journey_gte" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_TAXI_JOURNEY_GTE
//            "weight_penalty_per_taxi_journey_lt" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_TAXI_JOURNEY_LT
//            "weight_penalty_per_taxi_journey_lte" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_PER_TAXI_JOURNEY_LTE
//            "weight_penalty_uncovered_visit_eq" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_UNCOVERED_VISIT_EQ
//            "weight_penalty_uncovered_visit_gt" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_UNCOVERED_VISIT_GT
//            "weight_penalty_uncovered_visit_gte" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_UNCOVERED_VISIT_GTE
//            "weight_penalty_uncovered_visit_lt" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_UNCOVERED_VISIT_LT
//            "weight_penalty_uncovered_visit_lte" -> CareService.ListWeight.OPS_WEIGHT_PENALTY_UNCOVERED_VISIT_LTE
//            else -> error("no op $op on care.list_weight")
//        } }
//        "care.list_shift" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> CareService.ListShift.OPS_ID_EQ
//            "id_gt" -> CareService.ListShift.OPS_ID_GT
//            "id_gte" -> CareService.ListShift.OPS_ID_GTE
//            "id_lt" -> CareService.ListShift.OPS_ID_LT
//            "id_lte" -> CareService.ListShift.OPS_ID_LTE
//            "rota_id_eq" -> CareService.ListShift.OPS_ROTA_ID_EQ
//            "rota_id_gt" -> CareService.ListShift.OPS_ROTA_ID_GT
//            "rota_id_gte" -> CareService.ListShift.OPS_ROTA_ID_GTE
//            "rota_id_lt" -> CareService.ListShift.OPS_ROTA_ID_LT
//            "rota_id_lte" -> CareService.ListShift.OPS_ROTA_ID_LTE
//            "staff_id_eq" -> CareService.ListShift.OPS_STAFF_ID_EQ
//            "staff_id_gt" -> CareService.ListShift.OPS_STAFF_ID_GT
//            "staff_id_gte" -> CareService.ListShift.OPS_STAFF_ID_GTE
//            "staff_id_lt" -> CareService.ListShift.OPS_STAFF_ID_LT
//            "staff_id_lte" -> CareService.ListShift.OPS_STAFF_ID_LTE
//            "slot_id_eq" -> CareService.ListShift.OPS_SLOT_ID_EQ
//            "slot_id_gt" -> CareService.ListShift.OPS_SLOT_ID_GT
//            "slot_id_gte" -> CareService.ListShift.OPS_SLOT_ID_GTE
//            "slot_id_lt" -> CareService.ListShift.OPS_SLOT_ID_LT
//            "slot_id_lte" -> CareService.ListShift.OPS_SLOT_ID_LTE
//            "start_time_eq" -> CareService.ListShift.OPS_START_TIME_EQ
//            "start_time_gt" -> CareService.ListShift.OPS_START_TIME_GT
//            "start_time_gte" -> CareService.ListShift.OPS_START_TIME_GTE
//            "start_time_lt" -> CareService.ListShift.OPS_START_TIME_LT
//            "start_time_lte" -> CareService.ListShift.OPS_START_TIME_LTE
//            "end_time_eq" -> CareService.ListShift.OPS_END_TIME_EQ
//            "end_time_gt" -> CareService.ListShift.OPS_END_TIME_GT
//            "end_time_gte" -> CareService.ListShift.OPS_END_TIME_GTE
//            "end_time_lt" -> CareService.ListShift.OPS_END_TIME_LT
//            "end_time_lte" -> CareService.ListShift.OPS_END_TIME_LTE
//            "status_eq" -> CareService.ListShift.OPS_STATUS_EQ
//            "status_gt" -> CareService.ListShift.OPS_STATUS_GT
//            "status_gte" -> CareService.ListShift.OPS_STATUS_GTE
//            "status_lt" -> CareService.ListShift.OPS_STATUS_LT
//            "status_lte" -> CareService.ListShift.OPS_STATUS_LTE
//            "clock_in_eq" -> CareService.ListShift.OPS_CLOCK_IN_EQ
//            "clock_in_gt" -> CareService.ListShift.OPS_CLOCK_IN_GT
//            "clock_in_gte" -> CareService.ListShift.OPS_CLOCK_IN_GTE
//            "clock_in_lt" -> CareService.ListShift.OPS_CLOCK_IN_LT
//            "clock_in_lte" -> CareService.ListShift.OPS_CLOCK_IN_LTE
//            "clock_out_eq" -> CareService.ListShift.OPS_CLOCK_OUT_EQ
//            "clock_out_gt" -> CareService.ListShift.OPS_CLOCK_OUT_GT
//            "clock_out_gte" -> CareService.ListShift.OPS_CLOCK_OUT_GTE
//            "clock_out_lt" -> CareService.ListShift.OPS_CLOCK_OUT_LT
//            "clock_out_lte" -> CareService.ListShift.OPS_CLOCK_OUT_LTE
//            "rating_eq" -> CareService.ListShift.OPS_RATING_EQ
//            "rating_gt" -> CareService.ListShift.OPS_RATING_GT
//            "rating_gte" -> CareService.ListShift.OPS_RATING_GTE
//            "rating_lt" -> CareService.ListShift.OPS_RATING_LT
//            "rating_lte" -> CareService.ListShift.OPS_RATING_LTE
//            else -> error("no op $op on care.list_shift")
//        } }
//        "care.list_travel" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> CareService.ListTravel.OPS_ID_EQ
//            "id_gt" -> CareService.ListTravel.OPS_ID_GT
//            "id_gte" -> CareService.ListTravel.OPS_ID_GTE
//            "id_lt" -> CareService.ListTravel.OPS_ID_LT
//            "id_lte" -> CareService.ListTravel.OPS_ID_LTE
//            "from_user_id_eq" -> CareService.ListTravel.OPS_FROM_USER_ID_EQ
//            "from_user_id_gt" -> CareService.ListTravel.OPS_FROM_USER_ID_GT
//            "from_user_id_gte" -> CareService.ListTravel.OPS_FROM_USER_ID_GTE
//            "from_user_id_lt" -> CareService.ListTravel.OPS_FROM_USER_ID_LT
//            "from_user_id_lte" -> CareService.ListTravel.OPS_FROM_USER_ID_LTE
//            "to_user_id_eq" -> CareService.ListTravel.OPS_TO_USER_ID_EQ
//            "to_user_id_gt" -> CareService.ListTravel.OPS_TO_USER_ID_GT
//            "to_user_id_gte" -> CareService.ListTravel.OPS_TO_USER_ID_GTE
//            "to_user_id_lt" -> CareService.ListTravel.OPS_TO_USER_ID_LT
//            "to_user_id_lte" -> CareService.ListTravel.OPS_TO_USER_ID_LTE
//            "car_eq" -> CareService.ListTravel.OPS_CAR_EQ
//            "car_gt" -> CareService.ListTravel.OPS_CAR_GT
//            "car_gte" -> CareService.ListTravel.OPS_CAR_GTE
//            "car_lt" -> CareService.ListTravel.OPS_CAR_LT
//            "car_lte" -> CareService.ListTravel.OPS_CAR_LTE
//            "bike_eq" -> CareService.ListTravel.OPS_BIKE_EQ
//            "bike_gt" -> CareService.ListTravel.OPS_BIKE_GT
//            "bike_gte" -> CareService.ListTravel.OPS_BIKE_GTE
//            "bike_lt" -> CareService.ListTravel.OPS_BIKE_LT
//            "bike_lte" -> CareService.ListTravel.OPS_BIKE_LTE
//            "walk_eq" -> CareService.ListTravel.OPS_WALK_EQ
//            "walk_gt" -> CareService.ListTravel.OPS_WALK_GT
//            "walk_gte" -> CareService.ListTravel.OPS_WALK_GTE
//            "walk_lt" -> CareService.ListTravel.OPS_WALK_LT
//            "walk_lte" -> CareService.ListTravel.OPS_WALK_LTE
//            "transit_eq" -> CareService.ListTravel.OPS_TRANSIT_EQ
//            "transit_gt" -> CareService.ListTravel.OPS_TRANSIT_GT
//            "transit_gte" -> CareService.ListTravel.OPS_TRANSIT_GTE
//            "transit_lt" -> CareService.ListTravel.OPS_TRANSIT_LT
//            "transit_lte" -> CareService.ListTravel.OPS_TRANSIT_LTE
//            else -> error("no op $op on care.list_travel")
//        } }
//        "chat.list_post" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> ChatService.ListPost.OPS_ID_EQ
//            "id_gt" -> ChatService.ListPost.OPS_ID_GT
//            "id_gte" -> ChatService.ListPost.OPS_ID_GTE
//            "id_lt" -> ChatService.ListPost.OPS_ID_LT
//            "id_lte" -> ChatService.ListPost.OPS_ID_LTE
//            "user_id_eq" -> ChatService.ListPost.OPS_USER_ID_EQ
//            "user_id_gt" -> ChatService.ListPost.OPS_USER_ID_GT
//            "user_id_gte" -> ChatService.ListPost.OPS_USER_ID_GTE
//            "user_id_lt" -> ChatService.ListPost.OPS_USER_ID_LT
//            "user_id_lte" -> ChatService.ListPost.OPS_USER_ID_LTE
//            "post_type_eq" -> ChatService.ListPost.OPS_POST_TYPE_EQ
//            "post_type_gt" -> ChatService.ListPost.OPS_POST_TYPE_GT
//            "post_type_gte" -> ChatService.ListPost.OPS_POST_TYPE_GTE
//            "post_type_lt" -> ChatService.ListPost.OPS_POST_TYPE_LT
//            "post_type_lte" -> ChatService.ListPost.OPS_POST_TYPE_LTE
//            "timestamp_eq" -> ChatService.ListPost.OPS_TIMESTAMP_EQ
//            "timestamp_gt" -> ChatService.ListPost.OPS_TIMESTAMP_GT
//            "timestamp_gte" -> ChatService.ListPost.OPS_TIMESTAMP_GTE
//            "timestamp_lt" -> ChatService.ListPost.OPS_TIMESTAMP_LT
//            "timestamp_lte" -> ChatService.ListPost.OPS_TIMESTAMP_LTE
//            else -> error("no op $op on chat.list_post")
//        } }
//        "chat.list_reply" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> ChatService.ListReply.OPS_ID_EQ
//            "id_gt" -> ChatService.ListReply.OPS_ID_GT
//            "id_gte" -> ChatService.ListReply.OPS_ID_GTE
//            "id_lt" -> ChatService.ListReply.OPS_ID_LT
//            "id_lte" -> ChatService.ListReply.OPS_ID_LTE
//            "post_id_eq" -> ChatService.ListReply.OPS_POST_ID_EQ
//            "post_id_gt" -> ChatService.ListReply.OPS_POST_ID_GT
//            "post_id_gte" -> ChatService.ListReply.OPS_POST_ID_GTE
//            "post_id_lt" -> ChatService.ListReply.OPS_POST_ID_LT
//            "post_id_lte" -> ChatService.ListReply.OPS_POST_ID_LTE
//            "user_id_eq" -> ChatService.ListReply.OPS_USER_ID_EQ
//            "user_id_gt" -> ChatService.ListReply.OPS_USER_ID_GT
//            "user_id_gte" -> ChatService.ListReply.OPS_USER_ID_GTE
//            "user_id_lt" -> ChatService.ListReply.OPS_USER_ID_LT
//            "user_id_lte" -> ChatService.ListReply.OPS_USER_ID_LTE
//            "asset_id_eq" -> ChatService.ListReply.OPS_ASSET_ID_EQ
//            "asset_id_gt" -> ChatService.ListReply.OPS_ASSET_ID_GT
//            "asset_id_gte" -> ChatService.ListReply.OPS_ASSET_ID_GTE
//            "asset_id_lt" -> ChatService.ListReply.OPS_ASSET_ID_LT
//            "asset_id_lte" -> ChatService.ListReply.OPS_ASSET_ID_LTE
//            else -> error("no op $op on chat.list_reply")
//        } }
//        "chat.list_read" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> ChatService.ListRead.OPS_ID_EQ
//            "id_gt" -> ChatService.ListRead.OPS_ID_GT
//            "id_gte" -> ChatService.ListRead.OPS_ID_GTE
//            "id_lt" -> ChatService.ListRead.OPS_ID_LT
//            "id_lte" -> ChatService.ListRead.OPS_ID_LTE
//            "user_id_eq" -> ChatService.ListRead.OPS_USER_ID_EQ
//            "user_id_gt" -> ChatService.ListRead.OPS_USER_ID_GT
//            "user_id_gte" -> ChatService.ListRead.OPS_USER_ID_GTE
//            "user_id_lt" -> ChatService.ListRead.OPS_USER_ID_LT
//            "user_id_lte" -> ChatService.ListRead.OPS_USER_ID_LTE
//            "post_id_eq" -> ChatService.ListRead.OPS_POST_ID_EQ
//            "post_id_gt" -> ChatService.ListRead.OPS_POST_ID_GT
//            "post_id_gte" -> ChatService.ListRead.OPS_POST_ID_GTE
//            "post_id_lt" -> ChatService.ListRead.OPS_POST_ID_LT
//            "post_id_lte" -> ChatService.ListRead.OPS_POST_ID_LTE
//            "timestamp_eq" -> ChatService.ListRead.OPS_TIMESTAMP_EQ
//            "timestamp_gt" -> ChatService.ListRead.OPS_TIMESTAMP_GT
//            "timestamp_gte" -> ChatService.ListRead.OPS_TIMESTAMP_GTE
//            "timestamp_lt" -> ChatService.ListRead.OPS_TIMESTAMP_LT
//            "timestamp_lte" -> ChatService.ListRead.OPS_TIMESTAMP_LTE
//            else -> error("no op $op on chat.list_read")
//        } }
//        "chat.pin" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> ChatService.Pin.OPS_ID_EQ
//            "id_gt" -> ChatService.Pin.OPS_ID_GT
//            "id_gte" -> ChatService.Pin.OPS_ID_GTE
//            "id_lt" -> ChatService.Pin.OPS_ID_LT
//            "id_lte" -> ChatService.Pin.OPS_ID_LTE
//            "user_id_eq" -> ChatService.Pin.OPS_USER_ID_EQ
//            "user_id_gt" -> ChatService.Pin.OPS_USER_ID_GT
//            "user_id_gte" -> ChatService.Pin.OPS_USER_ID_GTE
//            "user_id_lt" -> ChatService.Pin.OPS_USER_ID_LT
//            "user_id_lte" -> ChatService.Pin.OPS_USER_ID_LTE
//            "post_id_eq" -> ChatService.Pin.OPS_POST_ID_EQ
//            "post_id_gt" -> ChatService.Pin.OPS_POST_ID_GT
//            "post_id_gte" -> ChatService.Pin.OPS_POST_ID_GTE
//            "post_id_lt" -> ChatService.Pin.OPS_POST_ID_LT
//            "post_id_lte" -> ChatService.Pin.OPS_POST_ID_LTE
//            "pinned_eq" -> ChatService.Pin.OPS_PINNED_EQ
//            "pinned_gt" -> ChatService.Pin.OPS_PINNED_GT
//            "pinned_gte" -> ChatService.Pin.OPS_PINNED_GTE
//            "pinned_lt" -> ChatService.Pin.OPS_PINNED_LT
//            "pinned_lte" -> ChatService.Pin.OPS_PINNED_LTE
//            else -> error("no op $op on chat.pin")
//        } }
//        "geo.list_geo" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> GeoService.ListGeo.OPS_ID_EQ
//            "id_gt" -> GeoService.ListGeo.OPS_ID_GT
//            "id_gte" -> GeoService.ListGeo.OPS_ID_GTE
//            "id_lt" -> GeoService.ListGeo.OPS_ID_LT
//            "id_lte" -> GeoService.ListGeo.OPS_ID_LTE
//            "lat_eq" -> GeoService.ListGeo.OPS_LAT_EQ
//            "lat_gt" -> GeoService.ListGeo.OPS_LAT_GT
//            "lat_gte" -> GeoService.ListGeo.OPS_LAT_GTE
//            "lat_lt" -> GeoService.ListGeo.OPS_LAT_LT
//            "lat_lte" -> GeoService.ListGeo.OPS_LAT_LTE
//            "long_eq" -> GeoService.ListGeo.OPS_LONG_EQ
//            "long_gt" -> GeoService.ListGeo.OPS_LONG_GT
//            "long_gte" -> GeoService.ListGeo.OPS_LONG_GTE
//            "long_lt" -> GeoService.ListGeo.OPS_LONG_LT
//            "long_lte" -> GeoService.ListGeo.OPS_LONG_LTE
//            "country_eq" -> GeoService.ListGeo.OPS_COUNTRY_EQ
//            "country_starts_with" -> GeoService.ListGeo.OPS_COUNTRY_STARTS_WITH
//            "country_contains" -> GeoService.ListGeo.OPS_COUNTRY_CONTAINS
//            "postcode_eq" -> GeoService.ListGeo.OPS_POSTCODE_EQ
//            "postcode_starts_with" -> GeoService.ListGeo.OPS_POSTCODE_STARTS_WITH
//            "postcode_contains" -> GeoService.ListGeo.OPS_POSTCODE_CONTAINS
//            else -> error("no op $op on geo.list_geo")
//        } }
//        "geo.list_tracker" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> GeoService.ListTracker.OPS_ID_EQ
//            "id_gt" -> GeoService.ListTracker.OPS_ID_GT
//            "id_gte" -> GeoService.ListTracker.OPS_ID_GTE
//            "id_lt" -> GeoService.ListTracker.OPS_ID_LT
//            "id_lte" -> GeoService.ListTracker.OPS_ID_LTE
//            "user_id_eq" -> GeoService.ListTracker.OPS_USER_ID_EQ
//            "user_id_gt" -> GeoService.ListTracker.OPS_USER_ID_GT
//            "user_id_gte" -> GeoService.ListTracker.OPS_USER_ID_GTE
//            "user_id_lt" -> GeoService.ListTracker.OPS_USER_ID_LT
//            "user_id_lte" -> GeoService.ListTracker.OPS_USER_ID_LTE
//            "lat_eq" -> GeoService.ListTracker.OPS_LAT_EQ
//            "lat_gt" -> GeoService.ListTracker.OPS_LAT_GT
//            "lat_gte" -> GeoService.ListTracker.OPS_LAT_GTE
//            "lat_lt" -> GeoService.ListTracker.OPS_LAT_LT
//            "lat_lte" -> GeoService.ListTracker.OPS_LAT_LTE
//            "long_eq" -> GeoService.ListTracker.OPS_LONG_EQ
//            "long_gt" -> GeoService.ListTracker.OPS_LONG_GT
//            "long_gte" -> GeoService.ListTracker.OPS_LONG_GTE
//            "long_lt" -> GeoService.ListTracker.OPS_LONG_LT
//            "long_lte" -> GeoService.ListTracker.OPS_LONG_LTE
//            "timestamp_eq" -> GeoService.ListTracker.OPS_TIMESTAMP_EQ
//            "timestamp_gt" -> GeoService.ListTracker.OPS_TIMESTAMP_GT
//            "timestamp_gte" -> GeoService.ListTracker.OPS_TIMESTAMP_GTE
//            "timestamp_lt" -> GeoService.ListTracker.OPS_TIMESTAMP_LT
//            "timestamp_lte" -> GeoService.ListTracker.OPS_TIMESTAMP_LTE
//            else -> error("no op $op on geo.list_tracker")
//        } }
//        "asset.list_file" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> AssetService.ListFile.OPS_ID_EQ
//            "id_gt" -> AssetService.ListFile.OPS_ID_GT
//            "id_gte" -> AssetService.ListFile.OPS_ID_GTE
//            "id_lt" -> AssetService.ListFile.OPS_ID_LT
//            "id_lte" -> AssetService.ListFile.OPS_ID_LTE
//            "user_id_eq" -> AssetService.ListFile.OPS_USER_ID_EQ
//            "user_id_gt" -> AssetService.ListFile.OPS_USER_ID_GT
//            "user_id_gte" -> AssetService.ListFile.OPS_USER_ID_GTE
//            "user_id_lt" -> AssetService.ListFile.OPS_USER_ID_LT
//            "user_id_lte" -> AssetService.ListFile.OPS_USER_ID_LTE
//            "asset_type_eq" -> AssetService.ListFile.OPS_ASSET_TYPE_EQ
//            "asset_type_gt" -> AssetService.ListFile.OPS_ASSET_TYPE_GT
//            "asset_type_gte" -> AssetService.ListFile.OPS_ASSET_TYPE_GTE
//            "asset_type_lt" -> AssetService.ListFile.OPS_ASSET_TYPE_LT
//            "asset_type_lte" -> AssetService.ListFile.OPS_ASSET_TYPE_LTE
//            "mime_eq" -> AssetService.ListFile.OPS_MIME_EQ
//            "mime_gt" -> AssetService.ListFile.OPS_MIME_GT
//            "mime_gte" -> AssetService.ListFile.OPS_MIME_GTE
//            "mime_lt" -> AssetService.ListFile.OPS_MIME_LT
//            "mime_lte" -> AssetService.ListFile.OPS_MIME_LTE
//            "permission_eq" -> AssetService.ListFile.OPS_PERMISSION_EQ
//            "permission_gt" -> AssetService.ListFile.OPS_PERMISSION_GT
//            "permission_gte" -> AssetService.ListFile.OPS_PERMISSION_GTE
//            "permission_lt" -> AssetService.ListFile.OPS_PERMISSION_LT
//            "permission_lte" -> AssetService.ListFile.OPS_PERMISSION_LTE
//            else -> error("no op $op on asset.list_file")
//        } }
//        "music.list_line" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> MusicService.ListLine.OPS_ID_EQ
//            "id_gt" -> MusicService.ListLine.OPS_ID_GT
//            "id_gte" -> MusicService.ListLine.OPS_ID_GTE
//            "id_lt" -> MusicService.ListLine.OPS_ID_LT
//            "id_lte" -> MusicService.ListLine.OPS_ID_LTE
//            "asset_id_eq" -> MusicService.ListLine.OPS_ASSET_ID_EQ
//            "asset_id_gt" -> MusicService.ListLine.OPS_ASSET_ID_GT
//            "asset_id_gte" -> MusicService.ListLine.OPS_ASSET_ID_GTE
//            "asset_id_lt" -> MusicService.ListLine.OPS_ASSET_ID_LT
//            "asset_id_lte" -> MusicService.ListLine.OPS_ASSET_ID_LTE
//            else -> error("no op $op on music.list_line")
//        } }
//        "music.list_part" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> MusicService.ListPart.OPS_ID_EQ
//            "id_gt" -> MusicService.ListPart.OPS_ID_GT
//            "id_gte" -> MusicService.ListPart.OPS_ID_GTE
//            "id_lt" -> MusicService.ListPart.OPS_ID_LT
//            "id_lte" -> MusicService.ListPart.OPS_ID_LTE
//            "line_id_eq" -> MusicService.ListPart.OPS_LINE_ID_EQ
//            "line_id_gt" -> MusicService.ListPart.OPS_LINE_ID_GT
//            "line_id_gte" -> MusicService.ListPart.OPS_LINE_ID_GTE
//            "line_id_lt" -> MusicService.ListPart.OPS_LINE_ID_LT
//            "line_id_lte" -> MusicService.ListPart.OPS_LINE_ID_LTE
//            "word_id_eq" -> MusicService.ListPart.OPS_WORD_ID_EQ
//            "word_id_gt" -> MusicService.ListPart.OPS_WORD_ID_GT
//            "word_id_gte" -> MusicService.ListPart.OPS_WORD_ID_GTE
//            "word_id_lt" -> MusicService.ListPart.OPS_WORD_ID_LT
//            "word_id_lte" -> MusicService.ListPart.OPS_WORD_ID_LTE
//            "sort_eq" -> MusicService.ListPart.OPS_SORT_EQ
//            "sort_gt" -> MusicService.ListPart.OPS_SORT_GT
//            "sort_gte" -> MusicService.ListPart.OPS_SORT_GTE
//            "sort_lt" -> MusicService.ListPart.OPS_SORT_LT
//            "sort_lte" -> MusicService.ListPart.OPS_SORT_LTE
//            "start_eq" -> MusicService.ListPart.OPS_START_EQ
//            "start_gt" -> MusicService.ListPart.OPS_START_GT
//            "start_gte" -> MusicService.ListPart.OPS_START_GTE
//            "start_lt" -> MusicService.ListPart.OPS_START_LT
//            "start_lte" -> MusicService.ListPart.OPS_START_LTE
//            "end_eq" -> MusicService.ListPart.OPS_END_EQ
//            "end_gt" -> MusicService.ListPart.OPS_END_GT
//            "end_gte" -> MusicService.ListPart.OPS_END_GTE
//            "end_lt" -> MusicService.ListPart.OPS_END_LT
//            "end_lte" -> MusicService.ListPart.OPS_END_LTE
//            else -> error("no op $op on music.list_part")
//        } }
//        "music.list_annotation" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> MusicService.ListAnnotation.OPS_ID_EQ
//            "id_gt" -> MusicService.ListAnnotation.OPS_ID_GT
//            "id_gte" -> MusicService.ListAnnotation.OPS_ID_GTE
//            "id_lt" -> MusicService.ListAnnotation.OPS_ID_LT
//            "id_lte" -> MusicService.ListAnnotation.OPS_ID_LTE
//            "line_id_eq" -> MusicService.ListAnnotation.OPS_LINE_ID_EQ
//            "line_id_gt" -> MusicService.ListAnnotation.OPS_LINE_ID_GT
//            "line_id_gte" -> MusicService.ListAnnotation.OPS_LINE_ID_GTE
//            "line_id_lt" -> MusicService.ListAnnotation.OPS_LINE_ID_LT
//            "line_id_lte" -> MusicService.ListAnnotation.OPS_LINE_ID_LTE
//            "annotation_type_eq" -> MusicService.ListAnnotation.OPS_ANNOTATION_TYPE_EQ
//            "annotation_type_gt" -> MusicService.ListAnnotation.OPS_ANNOTATION_TYPE_GT
//            "annotation_type_gte" -> MusicService.ListAnnotation.OPS_ANNOTATION_TYPE_GTE
//            "annotation_type_lt" -> MusicService.ListAnnotation.OPS_ANNOTATION_TYPE_LT
//            "annotation_type_lte" -> MusicService.ListAnnotation.OPS_ANNOTATION_TYPE_LTE
//            "value_eq" -> MusicService.ListAnnotation.OPS_VALUE_EQ
//            "value_starts_with" -> MusicService.ListAnnotation.OPS_VALUE_STARTS_WITH
//            "value_contains" -> MusicService.ListAnnotation.OPS_VALUE_CONTAINS
//            else -> error("no op $op on music.list_annotation")
//        } }
//        "music.list_genre" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> MusicService.ListGenre.OPS_ID_EQ
//            "id_gt" -> MusicService.ListGenre.OPS_ID_GT
//            "id_gte" -> MusicService.ListGenre.OPS_ID_GTE
//            "id_lt" -> MusicService.ListGenre.OPS_ID_LT
//            "id_lte" -> MusicService.ListGenre.OPS_ID_LTE
//            "value_eq" -> MusicService.ListGenre.OPS_VALUE_EQ
//            "value_starts_with" -> MusicService.ListGenre.OPS_VALUE_STARTS_WITH
//            "value_contains" -> MusicService.ListGenre.OPS_VALUE_CONTAINS
//            else -> error("no op $op on music.list_genre")
//        } }
//        "graph.list_link" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> GraphService.ListLink.OPS_ID_EQ
//            "id_gt" -> GraphService.ListLink.OPS_ID_GT
//            "id_gte" -> GraphService.ListLink.OPS_ID_GTE
//            "id_lt" -> GraphService.ListLink.OPS_ID_LT
//            "id_lte" -> GraphService.ListLink.OPS_ID_LTE
//            "a_id_eq" -> GraphService.ListLink.OPS_A_ID_EQ
//            "a_id_gt" -> GraphService.ListLink.OPS_A_ID_GT
//            "a_id_gte" -> GraphService.ListLink.OPS_A_ID_GTE
//            "a_id_lt" -> GraphService.ListLink.OPS_A_ID_LT
//            "a_id_lte" -> GraphService.ListLink.OPS_A_ID_LTE
//            "b_id_eq" -> GraphService.ListLink.OPS_B_ID_EQ
//            "b_id_gt" -> GraphService.ListLink.OPS_B_ID_GT
//            "b_id_gte" -> GraphService.ListLink.OPS_B_ID_GTE
//            "b_id_lt" -> GraphService.ListLink.OPS_B_ID_LT
//            "b_id_lte" -> GraphService.ListLink.OPS_B_ID_LTE
//            "link_type_eq" -> GraphService.ListLink.OPS_LINK_TYPE_EQ
//            "link_type_gt" -> GraphService.ListLink.OPS_LINK_TYPE_GT
//            "link_type_gte" -> GraphService.ListLink.OPS_LINK_TYPE_GTE
//            "link_type_lt" -> GraphService.ListLink.OPS_LINK_TYPE_LT
//            "link_type_lte" -> GraphService.ListLink.OPS_LINK_TYPE_LTE
//            else -> error("no op $op on graph.list_link")
//        } }
//        "graph.list_group" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> GraphService.ListGroup.OPS_ID_EQ
//            "id_gt" -> GraphService.ListGroup.OPS_ID_GT
//            "id_gte" -> GraphService.ListGroup.OPS_ID_GTE
//            "id_lt" -> GraphService.ListGroup.OPS_ID_LT
//            "id_lte" -> GraphService.ListGroup.OPS_ID_LTE
//            "name_eq" -> GraphService.ListGroup.OPS_NAME_EQ
//            "name_starts_with" -> GraphService.ListGroup.OPS_NAME_STARTS_WITH
//            "name_contains" -> GraphService.ListGroup.OPS_NAME_CONTAINS
//            else -> error("no op $op on graph.list_group")
//        } }
//        "locale.list_lang" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> LocaleService.ListLang.OPS_ID_EQ
//            "id_gt" -> LocaleService.ListLang.OPS_ID_GT
//            "id_gte" -> LocaleService.ListLang.OPS_ID_GTE
//            "id_lt" -> LocaleService.ListLang.OPS_ID_LT
//            "id_lte" -> LocaleService.ListLang.OPS_ID_LTE
//            "code2_eq" -> LocaleService.ListLang.OPS_CODE2_EQ
//            "code2_starts_with" -> LocaleService.ListLang.OPS_CODE2_STARTS_WITH
//            "code2_contains" -> LocaleService.ListLang.OPS_CODE2_CONTAINS
//            else -> error("no op $op on locale.list_lang")
//        } }
//        "locale.list_word" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> LocaleService.ListWord.OPS_ID_EQ
//            "id_gt" -> LocaleService.ListWord.OPS_ID_GT
//            "id_gte" -> LocaleService.ListWord.OPS_ID_GTE
//            "id_lt" -> LocaleService.ListWord.OPS_ID_LT
//            "id_lte" -> LocaleService.ListWord.OPS_ID_LTE
//            "lang_id_eq" -> LocaleService.ListWord.OPS_LANG_ID_EQ
//            "lang_id_gt" -> LocaleService.ListWord.OPS_LANG_ID_GT
//            "lang_id_gte" -> LocaleService.ListWord.OPS_LANG_ID_GTE
//            "lang_id_lt" -> LocaleService.ListWord.OPS_LANG_ID_LT
//            "lang_id_lte" -> LocaleService.ListWord.OPS_LANG_ID_LTE
//            "text_eq" -> LocaleService.ListWord.OPS_TEXT_EQ
//            "text_starts_with" -> LocaleService.ListWord.OPS_TEXT_STARTS_WITH
//            "text_contains" -> LocaleService.ListWord.OPS_TEXT_CONTAINS
//            else -> error("no op $op on locale.list_word")
//        } }
//        "payment.list_payment" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> PaymentService.ListPayment.OPS_ID_EQ
//            "id_gt" -> PaymentService.ListPayment.OPS_ID_GT
//            "id_gte" -> PaymentService.ListPayment.OPS_ID_GTE
//            "id_lt" -> PaymentService.ListPayment.OPS_ID_LT
//            "id_lte" -> PaymentService.ListPayment.OPS_ID_LTE
//            "user_id_eq" -> PaymentService.ListPayment.OPS_USER_ID_EQ
//            "user_id_gt" -> PaymentService.ListPayment.OPS_USER_ID_GT
//            "user_id_gte" -> PaymentService.ListPayment.OPS_USER_ID_GTE
//            "user_id_lt" -> PaymentService.ListPayment.OPS_USER_ID_LT
//            "user_id_lte" -> PaymentService.ListPayment.OPS_USER_ID_LTE
//            "b_id_eq" -> PaymentService.ListPayment.OPS_B_ID_EQ
//            "b_id_gt" -> PaymentService.ListPayment.OPS_B_ID_GT
//            "b_id_gte" -> PaymentService.ListPayment.OPS_B_ID_GTE
//            "b_id_lt" -> PaymentService.ListPayment.OPS_B_ID_LT
//            "b_id_lte" -> PaymentService.ListPayment.OPS_B_ID_LTE
//            "pence_eq" -> PaymentService.ListPayment.OPS_PENCE_EQ
//            "pence_gt" -> PaymentService.ListPayment.OPS_PENCE_GT
//            "pence_gte" -> PaymentService.ListPayment.OPS_PENCE_GTE
//            "pence_lt" -> PaymentService.ListPayment.OPS_PENCE_LT
//            "pence_lte" -> PaymentService.ListPayment.OPS_PENCE_LTE
//            "timestamp_eq" -> PaymentService.ListPayment.OPS_TIMESTAMP_EQ
//            "timestamp_gt" -> PaymentService.ListPayment.OPS_TIMESTAMP_GT
//            "timestamp_gte" -> PaymentService.ListPayment.OPS_TIMESTAMP_GTE
//            "timestamp_lt" -> PaymentService.ListPayment.OPS_TIMESTAMP_LT
//            "timestamp_lte" -> PaymentService.ListPayment.OPS_TIMESTAMP_LTE
//            "until_eq" -> PaymentService.ListPayment.OPS_UNTIL_EQ
//            "until_gt" -> PaymentService.ListPayment.OPS_UNTIL_GT
//            "until_gte" -> PaymentService.ListPayment.OPS_UNTIL_GTE
//            "until_lt" -> PaymentService.ListPayment.OPS_UNTIL_LT
//            "until_lte" -> PaymentService.ListPayment.OPS_UNTIL_LTE
//            else -> error("no op $op on payment.list_payment")
//        } }
//        "log.list_log" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> LogService.ListLog.OPS_ID_EQ
//            "id_gt" -> LogService.ListLog.OPS_ID_GT
//            "id_gte" -> LogService.ListLog.OPS_ID_GTE
//            "id_lt" -> LogService.ListLog.OPS_ID_LT
//            "id_lte" -> LogService.ListLog.OPS_ID_LTE
//            "asset_id_eq" -> LogService.ListLog.OPS_ASSET_ID_EQ
//            "asset_id_gt" -> LogService.ListLog.OPS_ASSET_ID_GT
//            "asset_id_gte" -> LogService.ListLog.OPS_ASSET_ID_GTE
//            "asset_id_lt" -> LogService.ListLog.OPS_ASSET_ID_LT
//            "asset_id_lte" -> LogService.ListLog.OPS_ASSET_ID_LTE
//            "password_eq" -> LogService.ListLog.OPS_PASSWORD_EQ
//            "password_starts_with" -> LogService.ListLog.OPS_PASSWORD_STARTS_WITH
//            "password_contains" -> LogService.ListLog.OPS_PASSWORD_CONTAINS
//            "timestamp_eq" -> LogService.ListLog.OPS_TIMESTAMP_EQ
//            "timestamp_gt" -> LogService.ListLog.OPS_TIMESTAMP_GT
//            "timestamp_gte" -> LogService.ListLog.OPS_TIMESTAMP_GTE
//            "timestamp_lt" -> LogService.ListLog.OPS_TIMESTAMP_LT
//            "timestamp_lte" -> LogService.ListLog.OPS_TIMESTAMP_LTE
//            else -> error("no op $op on log.list_log")
//        } }
//        "ui.list_instance" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> UiService.ListInstance.OPS_ID_EQ
//            "id_gt" -> UiService.ListInstance.OPS_ID_GT
//            "id_gte" -> UiService.ListInstance.OPS_ID_GTE
//            "id_lt" -> UiService.ListInstance.OPS_ID_LT
//            "id_lte" -> UiService.ListInstance.OPS_ID_LTE
//            "user_id_eq" -> UiService.ListInstance.OPS_USER_ID_EQ
//            "user_id_gt" -> UiService.ListInstance.OPS_USER_ID_GT
//            "user_id_gte" -> UiService.ListInstance.OPS_USER_ID_GTE
//            "user_id_lt" -> UiService.ListInstance.OPS_USER_ID_LT
//            "user_id_lte" -> UiService.ListInstance.OPS_USER_ID_LTE
//            "screen_id_eq" -> UiService.ListInstance.OPS_SCREEN_ID_EQ
//            "screen_id_gt" -> UiService.ListInstance.OPS_SCREEN_ID_GT
//            "screen_id_gte" -> UiService.ListInstance.OPS_SCREEN_ID_GTE
//            "screen_id_lt" -> UiService.ListInstance.OPS_SCREEN_ID_LT
//            "screen_id_lte" -> UiService.ListInstance.OPS_SCREEN_ID_LTE
//            "arg_a_eq" -> UiService.ListInstance.OPS_ARG_A_EQ
//            "arg_a_gt" -> UiService.ListInstance.OPS_ARG_A_GT
//            "arg_a_gte" -> UiService.ListInstance.OPS_ARG_A_GTE
//            "arg_a_lt" -> UiService.ListInstance.OPS_ARG_A_LT
//            "arg_a_lte" -> UiService.ListInstance.OPS_ARG_A_LTE
//            "asset_id_eq" -> UiService.ListInstance.OPS_ASSET_ID_EQ
//            "asset_id_gt" -> UiService.ListInstance.OPS_ASSET_ID_GT
//            "asset_id_gte" -> UiService.ListInstance.OPS_ASSET_ID_GTE
//            "asset_id_lt" -> UiService.ListInstance.OPS_ASSET_ID_LT
//            "asset_id_lte" -> UiService.ListInstance.OPS_ASSET_ID_LTE
//            else -> error("no op $op on ui.list_instance")
//        } }
//        "user.list_org" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> UserService.ListOrg.OPS_ID_EQ
//            "id_gt" -> UserService.ListOrg.OPS_ID_GT
//            "id_gte" -> UserService.ListOrg.OPS_ID_GTE
//            "id_lt" -> UserService.ListOrg.OPS_ID_LT
//            "id_lte" -> UserService.ListOrg.OPS_ID_LTE
//            "name_eq" -> UserService.ListOrg.OPS_NAME_EQ
//            "name_starts_with" -> UserService.ListOrg.OPS_NAME_STARTS_WITH
//            "name_contains" -> UserService.ListOrg.OPS_NAME_CONTAINS
//            else -> error("no op $op on user.list_org")
//        } }
//        "user.list_id" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> UserService.ListId.OPS_ID_EQ
//            "id_gt" -> UserService.ListId.OPS_ID_GT
//            "id_gte" -> UserService.ListId.OPS_ID_GTE
//            "id_lt" -> UserService.ListId.OPS_ID_LT
//            "id_lte" -> UserService.ListId.OPS_ID_LTE
//            "user_type_eq" -> UserService.ListId.OPS_USER_TYPE_EQ
//            "user_type_gt" -> UserService.ListId.OPS_USER_TYPE_GT
//            "user_type_gte" -> UserService.ListId.OPS_USER_TYPE_GTE
//            "user_type_lt" -> UserService.ListId.OPS_USER_TYPE_LT
//            "user_type_lte" -> UserService.ListId.OPS_USER_TYPE_LTE
//            "password_eq" -> UserService.ListId.OPS_PASSWORD_EQ
//            "password_starts_with" -> UserService.ListId.OPS_PASSWORD_STARTS_WITH
//            "password_contains" -> UserService.ListId.OPS_PASSWORD_CONTAINS
//            "asset_id_eq" -> UserService.ListId.OPS_ASSET_ID_EQ
//            "asset_id_gt" -> UserService.ListId.OPS_ASSET_ID_GT
//            "asset_id_gte" -> UserService.ListId.OPS_ASSET_ID_GTE
//            "asset_id_lt" -> UserService.ListId.OPS_ASSET_ID_LT
//            "asset_id_lte" -> UserService.ListId.OPS_ASSET_ID_LTE
//            else -> error("no op $op on user.list_id")
//        } }
//        "user.list_org_link" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> UserService.ListOrgLink.OPS_ID_EQ
//            "id_gt" -> UserService.ListOrgLink.OPS_ID_GT
//            "id_gte" -> UserService.ListOrgLink.OPS_ID_GTE
//            "id_lt" -> UserService.ListOrgLink.OPS_ID_LT
//            "id_lte" -> UserService.ListOrgLink.OPS_ID_LTE
//            "org_id_eq" -> UserService.ListOrgLink.OPS_ORG_ID_EQ
//            "org_id_gt" -> UserService.ListOrgLink.OPS_ORG_ID_GT
//            "org_id_gte" -> UserService.ListOrgLink.OPS_ORG_ID_GTE
//            "org_id_lt" -> UserService.ListOrgLink.OPS_ORG_ID_LT
//            "org_id_lte" -> UserService.ListOrgLink.OPS_ORG_ID_LTE
//            "b_id_eq" -> UserService.ListOrgLink.OPS_B_ID_EQ
//            "b_id_gt" -> UserService.ListOrgLink.OPS_B_ID_GT
//            "b_id_gte" -> UserService.ListOrgLink.OPS_B_ID_GTE
//            "b_id_lt" -> UserService.ListOrgLink.OPS_B_ID_LT
//            "b_id_lte" -> UserService.ListOrgLink.OPS_B_ID_LTE
//            "b_kind_eq" -> UserService.ListOrgLink.OPS_B_KIND_EQ
//            "b_kind_gt" -> UserService.ListOrgLink.OPS_B_KIND_GT
//            "b_kind_gte" -> UserService.ListOrgLink.OPS_B_KIND_GTE
//            "b_kind_lt" -> UserService.ListOrgLink.OPS_B_KIND_LT
//            "b_kind_lte" -> UserService.ListOrgLink.OPS_B_KIND_LTE
//            else -> error("no op $op on user.list_org_link")
//        } }
//        "user.list_personal" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> UserService.ListPersonal.OPS_ID_EQ
//            "id_gt" -> UserService.ListPersonal.OPS_ID_GT
//            "id_gte" -> UserService.ListPersonal.OPS_ID_GTE
//            "id_lt" -> UserService.ListPersonal.OPS_ID_LT
//            "id_lte" -> UserService.ListPersonal.OPS_ID_LTE
//            "user_id_eq" -> UserService.ListPersonal.OPS_USER_ID_EQ
//            "user_id_gt" -> UserService.ListPersonal.OPS_USER_ID_GT
//            "user_id_gte" -> UserService.ListPersonal.OPS_USER_ID_GTE
//            "user_id_lt" -> UserService.ListPersonal.OPS_USER_ID_LT
//            "user_id_lte" -> UserService.ListPersonal.OPS_USER_ID_LTE
//            "date_of_birth_eq" -> UserService.ListPersonal.OPS_DATE_OF_BIRTH_EQ
//            "date_of_birth_gt" -> UserService.ListPersonal.OPS_DATE_OF_BIRTH_GT
//            "date_of_birth_gte" -> UserService.ListPersonal.OPS_DATE_OF_BIRTH_GTE
//            "date_of_birth_lt" -> UserService.ListPersonal.OPS_DATE_OF_BIRTH_LT
//            "date_of_birth_lte" -> UserService.ListPersonal.OPS_DATE_OF_BIRTH_LTE
//            "gender_eq" -> UserService.ListPersonal.OPS_GENDER_EQ
//            "gender_gt" -> UserService.ListPersonal.OPS_GENDER_GT
//            "gender_gte" -> UserService.ListPersonal.OPS_GENDER_GTE
//            "gender_lt" -> UserService.ListPersonal.OPS_GENDER_LT
//            "gender_lte" -> UserService.ListPersonal.OPS_GENDER_LTE
//            "first_name_eq" -> UserService.ListPersonal.OPS_FIRST_NAME_EQ
//            "first_name_starts_with" -> UserService.ListPersonal.OPS_FIRST_NAME_STARTS_WITH
//            "first_name_contains" -> UserService.ListPersonal.OPS_FIRST_NAME_CONTAINS
//            "last_name_eq" -> UserService.ListPersonal.OPS_LAST_NAME_EQ
//            "last_name_starts_with" -> UserService.ListPersonal.OPS_LAST_NAME_STARTS_WITH
//            "last_name_contains" -> UserService.ListPersonal.OPS_LAST_NAME_CONTAINS
//            else -> error("no op $op on user.list_personal")
//        } }
//        "user.list_meta" -> ops.fold(0uL) { acc, op -> acc or when (op) {
//            "id_eq" -> UserService.ListMeta.OPS_ID_EQ
//            "id_gt" -> UserService.ListMeta.OPS_ID_GT
//            "id_gte" -> UserService.ListMeta.OPS_ID_GTE
//            "id_lt" -> UserService.ListMeta.OPS_ID_LT
//            "id_lte" -> UserService.ListMeta.OPS_ID_LTE
//            "user_id_eq" -> UserService.ListMeta.OPS_USER_ID_EQ
//            "user_id_gt" -> UserService.ListMeta.OPS_USER_ID_GT
//            "user_id_gte" -> UserService.ListMeta.OPS_USER_ID_GTE
//            "user_id_lt" -> UserService.ListMeta.OPS_USER_ID_LT
//            "user_id_lte" -> UserService.ListMeta.OPS_USER_ID_LTE
//            "availability_eq" -> UserService.ListMeta.OPS_AVAILABILITY_EQ
//            "availability_gt" -> UserService.ListMeta.OPS_AVAILABILITY_GT
//            "availability_gte" -> UserService.ListMeta.OPS_AVAILABILITY_GTE
//            "availability_lt" -> UserService.ListMeta.OPS_AVAILABILITY_LT
//            "availability_lte" -> UserService.ListMeta.OPS_AVAILABILITY_LTE
//            "break_mins_eq" -> UserService.ListMeta.OPS_BREAK_MINS_EQ
//            "break_mins_gt" -> UserService.ListMeta.OPS_BREAK_MINS_GT
//            "break_mins_gte" -> UserService.ListMeta.OPS_BREAK_MINS_GTE
//            "break_mins_lt" -> UserService.ListMeta.OPS_BREAK_MINS_LT
//            "break_mins_lte" -> UserService.ListMeta.OPS_BREAK_MINS_LTE
//            "break_required_after_mins_eq" -> UserService.ListMeta.OPS_BREAK_REQUIRED_AFTER_MINS_EQ
//            "break_required_after_mins_gt" -> UserService.ListMeta.OPS_BREAK_REQUIRED_AFTER_MINS_GT
//            "break_required_after_mins_gte" -> UserService.ListMeta.OPS_BREAK_REQUIRED_AFTER_MINS_GTE
//            "break_required_after_mins_lt" -> UserService.ListMeta.OPS_BREAK_REQUIRED_AFTER_MINS_LT
//            "break_required_after_mins_lte" -> UserService.ListMeta.OPS_BREAK_REQUIRED_AFTER_MINS_LTE
//            "transport_eq" -> UserService.ListMeta.OPS_TRANSPORT_EQ
//            "transport_gt" -> UserService.ListMeta.OPS_TRANSPORT_GT
//            "transport_gte" -> UserService.ListMeta.OPS_TRANSPORT_GTE
//            "transport_lt" -> UserService.ListMeta.OPS_TRANSPORT_LT
//            "transport_lte" -> UserService.ListMeta.OPS_TRANSPORT_LTE
//            "distinct_staff_per_day_eq" -> UserService.ListMeta.OPS_DISTINCT_STAFF_PER_DAY_EQ
//            "distinct_staff_per_day_gt" -> UserService.ListMeta.OPS_DISTINCT_STAFF_PER_DAY_GT
//            "distinct_staff_per_day_gte" -> UserService.ListMeta.OPS_DISTINCT_STAFF_PER_DAY_GTE
//            "distinct_staff_per_day_lt" -> UserService.ListMeta.OPS_DISTINCT_STAFF_PER_DAY_LT
//            "distinct_staff_per_day_lte" -> UserService.ListMeta.OPS_DISTINCT_STAFF_PER_DAY_LTE
//            "staff_call_per_day_eq" -> UserService.ListMeta.OPS_STAFF_CALL_PER_DAY_EQ
//            "staff_call_per_day_gt" -> UserService.ListMeta.OPS_STAFF_CALL_PER_DAY_GT
//            "staff_call_per_day_gte" -> UserService.ListMeta.OPS_STAFF_CALL_PER_DAY_GTE
//            "staff_call_per_day_lt" -> UserService.ListMeta.OPS_STAFF_CALL_PER_DAY_LT
//            "staff_call_per_day_lte" -> UserService.ListMeta.OPS_STAFF_CALL_PER_DAY_LTE
//            "username_eq" -> UserService.ListMeta.OPS_USERNAME_EQ
//            "username_starts_with" -> UserService.ListMeta.OPS_USERNAME_STARTS_WITH
//            "username_contains" -> UserService.ListMeta.OPS_USERNAME_CONTAINS
//            else -> error("no op $op on user.list_meta")
//        } }
//        else -> error("no ops for $name")
//    }
//
//    override fun constant(name: String): Any = when (name) {
//        "CARE_LIST_TASK_TASK_TYPE_CETRIZINE_10MG_TABS" -> CARE_LIST_TASK_TASK_TYPE_CETRIZINE_10MG_TABS
//        "CARE_LIST_TASK_TASK_TYPE_THIAMINE_100MG" -> CARE_LIST_TASK_TASK_TYPE_THIAMINE_100MG
//        "CARE_LIST_TASK_TASK_TYPE_LANSOPRAZOLE_30MG" -> CARE_LIST_TASK_TASK_TYPE_LANSOPRAZOLE_30MG
//        "CARE_LIST_TASK_TASK_TYPE_CODYDRAMOL" -> CARE_LIST_TASK_TASK_TYPE_CODYDRAMOL
//        "CARE_LIST_TASK_TASK_TYPE_LAMOTRIGINE" -> CARE_LIST_TASK_TASK_TYPE_LAMOTRIGINE
//        "CARE_LIST_TASK_TASK_TYPE_VALACICLOVIR_500MG" -> CARE_LIST_TASK_TASK_TYPE_VALACICLOVIR_500MG
//        "CARE_LIST_TASK_OP_NONE" -> CARE_LIST_TASK_OP_NONE
//        "CARE_LIST_TASK_OP_EQ" -> CARE_LIST_TASK_OP_EQ
//        "CARE_LIST_TASK_OP_GT" -> CARE_LIST_TASK_OP_GT
//        "CARE_LIST_TASK_OP_GTE" -> CARE_LIST_TASK_OP_GTE
//        "CARE_LIST_TASK_OP_LT" -> CARE_LIST_TASK_OP_LT
//        "CARE_LIST_TASK_OP_LTE" -> CARE_LIST_TASK_OP_LTE
//        "CARE_LIST_TASK_FIELD_ID" -> CARE_LIST_TASK_FIELD_ID
//        "CARE_LIST_TASK_FIELD_USER_ID" -> CARE_LIST_TASK_FIELD_USER_ID
//        "CARE_LIST_TASK_FIELD_SLOT_ID" -> CARE_LIST_TASK_FIELD_SLOT_ID
//        "CARE_LIST_TASK_FIELD_TASK_TYPE" -> CARE_LIST_TASK_FIELD_TASK_TYPE
//        "CARE_LIST_DOC_DOC_TYPE_SLOT" -> CARE_LIST_DOC_DOC_TYPE_SLOT
//        "CARE_LIST_DOC_OP_NONE" -> CARE_LIST_DOC_OP_NONE
//        "CARE_LIST_DOC_OP_EQ" -> CARE_LIST_DOC_OP_EQ
//        "CARE_LIST_DOC_OP_GT" -> CARE_LIST_DOC_OP_GT
//        "CARE_LIST_DOC_OP_GTE" -> CARE_LIST_DOC_OP_GTE
//        "CARE_LIST_DOC_OP_LT" -> CARE_LIST_DOC_OP_LT
//        "CARE_LIST_DOC_OP_LTE" -> CARE_LIST_DOC_OP_LTE
//        "CARE_LIST_DOC_FIELD_ID" -> CARE_LIST_DOC_FIELD_ID
//        "CARE_LIST_DOC_FIELD_USER_ID" -> CARE_LIST_DOC_FIELD_USER_ID
//        "CARE_LIST_DOC_FIELD_B_ID" -> CARE_LIST_DOC_FIELD_B_ID
//        "CARE_LIST_DOC_FIELD_DOC_TYPE" -> CARE_LIST_DOC_FIELD_DOC_TYPE
//        "CARE_LIST_ROTA_OP_NONE" -> CARE_LIST_ROTA_OP_NONE
//        "CARE_LIST_ROTA_OP_EQ" -> CARE_LIST_ROTA_OP_EQ
//        "CARE_LIST_ROTA_OP_GT" -> CARE_LIST_ROTA_OP_GT
//        "CARE_LIST_ROTA_OP_GTE" -> CARE_LIST_ROTA_OP_GTE
//        "CARE_LIST_ROTA_OP_LT" -> CARE_LIST_ROTA_OP_LT
//        "CARE_LIST_ROTA_OP_LTE" -> CARE_LIST_ROTA_OP_LTE
//        "CARE_LIST_ROTA_FIELD_ID" -> CARE_LIST_ROTA_FIELD_ID
//        "CARE_LIST_ROTA_FIELD_USER_ID" -> CARE_LIST_ROTA_FIELD_USER_ID
//        "CARE_LIST_ROTA_FIELD_TIMESTAMP" -> CARE_LIST_ROTA_FIELD_TIMESTAMP
//        "CARE_LIST_WHITELIST_B_KIND_SHIFT" -> CARE_LIST_WHITELIST_B_KIND_SHIFT
//        "CARE_LIST_WHITELIST_B_KIND_STAFF" -> CARE_LIST_WHITELIST_B_KIND_STAFF
//        "CARE_LIST_WHITELIST_OP_NONE" -> CARE_LIST_WHITELIST_OP_NONE
//        "CARE_LIST_WHITELIST_OP_EQ" -> CARE_LIST_WHITELIST_OP_EQ
//        "CARE_LIST_WHITELIST_OP_GT" -> CARE_LIST_WHITELIST_OP_GT
//        "CARE_LIST_WHITELIST_OP_GTE" -> CARE_LIST_WHITELIST_OP_GTE
//        "CARE_LIST_WHITELIST_OP_LT" -> CARE_LIST_WHITELIST_OP_LT
//        "CARE_LIST_WHITELIST_OP_LTE" -> CARE_LIST_WHITELIST_OP_LTE
//        "CARE_LIST_WHITELIST_FIELD_ID" -> CARE_LIST_WHITELIST_FIELD_ID
//        "CARE_LIST_WHITELIST_FIELD_STAFF_ID" -> CARE_LIST_WHITELIST_FIELD_STAFF_ID
//        "CARE_LIST_WHITELIST_FIELD_B_ID" -> CARE_LIST_WHITELIST_FIELD_B_ID
//        "CARE_LIST_WHITELIST_FIELD_B_KIND" -> CARE_LIST_WHITELIST_FIELD_B_KIND
//        "CARE_LIST_HOLIDAY_AVAILABILITY_MONDAY_MORNING" -> CARE_LIST_HOLIDAY_AVAILABILITY_MONDAY_MORNING
//        "CARE_LIST_HOLIDAY_AVAILABILITY_MONDAY_LUNCH" -> CARE_LIST_HOLIDAY_AVAILABILITY_MONDAY_LUNCH
//        "CARE_LIST_HOLIDAY_AVAILABILITY_MONDAY_TEA" -> CARE_LIST_HOLIDAY_AVAILABILITY_MONDAY_TEA
//        "CARE_LIST_HOLIDAY_AVAILABILITY_MONDAY_EVENING" -> CARE_LIST_HOLIDAY_AVAILABILITY_MONDAY_EVENING
//        "CARE_LIST_HOLIDAY_AVAILABILITY_MONDAY_NIGHT" -> CARE_LIST_HOLIDAY_AVAILABILITY_MONDAY_NIGHT
//        "CARE_LIST_HOLIDAY_AVAILABILITY_TUESDAY_MORNING" -> CARE_LIST_HOLIDAY_AVAILABILITY_TUESDAY_MORNING
//        "CARE_LIST_HOLIDAY_AVAILABILITY_TUESDAY_LUNCH" -> CARE_LIST_HOLIDAY_AVAILABILITY_TUESDAY_LUNCH
//        "CARE_LIST_HOLIDAY_AVAILABILITY_TUESDAY_TEA" -> CARE_LIST_HOLIDAY_AVAILABILITY_TUESDAY_TEA
//        "CARE_LIST_HOLIDAY_AVAILABILITY_TUESDAY_EVENING" -> CARE_LIST_HOLIDAY_AVAILABILITY_TUESDAY_EVENING
//        "CARE_LIST_HOLIDAY_AVAILABILITY_TUESDAY_NIGHT" -> CARE_LIST_HOLIDAY_AVAILABILITY_TUESDAY_NIGHT
//        "CARE_LIST_HOLIDAY_AVAILABILITY_WEDNESDAY_MORNING" -> CARE_LIST_HOLIDAY_AVAILABILITY_WEDNESDAY_MORNING
//        "CARE_LIST_HOLIDAY_AVAILABILITY_WEDNESDAY_LUNCH" -> CARE_LIST_HOLIDAY_AVAILABILITY_WEDNESDAY_LUNCH
//        "CARE_LIST_HOLIDAY_AVAILABILITY_WEDNESDAY_TEA" -> CARE_LIST_HOLIDAY_AVAILABILITY_WEDNESDAY_TEA
//        "CARE_LIST_HOLIDAY_AVAILABILITY_WEDNESDAY_EVENING" -> CARE_LIST_HOLIDAY_AVAILABILITY_WEDNESDAY_EVENING
//        "CARE_LIST_HOLIDAY_AVAILABILITY_WEDNESDAY_NIGHT" -> CARE_LIST_HOLIDAY_AVAILABILITY_WEDNESDAY_NIGHT
//        "CARE_LIST_HOLIDAY_AVAILABILITY_THURSDAY_MORNING" -> CARE_LIST_HOLIDAY_AVAILABILITY_THURSDAY_MORNING
//        "CARE_LIST_HOLIDAY_AVAILABILITY_THURSDAY_LUNCH" -> CARE_LIST_HOLIDAY_AVAILABILITY_THURSDAY_LUNCH
//        "CARE_LIST_HOLIDAY_AVAILABILITY_THURSDAY_TEA" -> CARE_LIST_HOLIDAY_AVAILABILITY_THURSDAY_TEA
//        "CARE_LIST_HOLIDAY_AVAILABILITY_THURSDAY_EVENING" -> CARE_LIST_HOLIDAY_AVAILABILITY_THURSDAY_EVENING
//        "CARE_LIST_HOLIDAY_AVAILABILITY_THURSDAY_NIGHT" -> CARE_LIST_HOLIDAY_AVAILABILITY_THURSDAY_NIGHT
//        "CARE_LIST_HOLIDAY_AVAILABILITY_FRIDAY_MORNING" -> CARE_LIST_HOLIDAY_AVAILABILITY_FRIDAY_MORNING
//        "CARE_LIST_HOLIDAY_AVAILABILITY_FRIDAY_LUNCH" -> CARE_LIST_HOLIDAY_AVAILABILITY_FRIDAY_LUNCH
//        "CARE_LIST_HOLIDAY_AVAILABILITY_FRIDAY_TEA" -> CARE_LIST_HOLIDAY_AVAILABILITY_FRIDAY_TEA
//        "CARE_LIST_HOLIDAY_AVAILABILITY_FRIDAY_EVENING" -> CARE_LIST_HOLIDAY_AVAILABILITY_FRIDAY_EVENING
//        "CARE_LIST_HOLIDAY_AVAILABILITY_FRIDAY_NIGHT" -> CARE_LIST_HOLIDAY_AVAILABILITY_FRIDAY_NIGHT
//        "CARE_LIST_HOLIDAY_AVAILABILITY_SATURDAY_MORNING" -> CARE_LIST_HOLIDAY_AVAILABILITY_SATURDAY_MORNING
//        "CARE_LIST_HOLIDAY_AVAILABILITY_SATURDAY_LUNCH" -> CARE_LIST_HOLIDAY_AVAILABILITY_SATURDAY_LUNCH
//        "CARE_LIST_HOLIDAY_AVAILABILITY_SATURDAY_TEA" -> CARE_LIST_HOLIDAY_AVAILABILITY_SATURDAY_TEA
//        "CARE_LIST_HOLIDAY_AVAILABILITY_SATURDAY_EVENING" -> CARE_LIST_HOLIDAY_AVAILABILITY_SATURDAY_EVENING
//        "CARE_LIST_HOLIDAY_AVAILABILITY_SATURDAY_NIGHT" -> CARE_LIST_HOLIDAY_AVAILABILITY_SATURDAY_NIGHT
//        "CARE_LIST_HOLIDAY_AVAILABILITY_SUNDAY_MORNING" -> CARE_LIST_HOLIDAY_AVAILABILITY_SUNDAY_MORNING
//        "CARE_LIST_HOLIDAY_AVAILABILITY_SUNDAY_LUNCH" -> CARE_LIST_HOLIDAY_AVAILABILITY_SUNDAY_LUNCH
//        "CARE_LIST_HOLIDAY_AVAILABILITY_SUNDAY_TEA" -> CARE_LIST_HOLIDAY_AVAILABILITY_SUNDAY_TEA
//        "CARE_LIST_HOLIDAY_AVAILABILITY_SUNDAY_EVENING" -> CARE_LIST_HOLIDAY_AVAILABILITY_SUNDAY_EVENING
//        "CARE_LIST_HOLIDAY_AVAILABILITY_SUNDAY_NIGHT" -> CARE_LIST_HOLIDAY_AVAILABILITY_SUNDAY_NIGHT
//        "CARE_LIST_HOLIDAY_OP_NONE" -> CARE_LIST_HOLIDAY_OP_NONE
//        "CARE_LIST_HOLIDAY_OP_EQ" -> CARE_LIST_HOLIDAY_OP_EQ
//        "CARE_LIST_HOLIDAY_OP_GT" -> CARE_LIST_HOLIDAY_OP_GT
//        "CARE_LIST_HOLIDAY_OP_GTE" -> CARE_LIST_HOLIDAY_OP_GTE
//        "CARE_LIST_HOLIDAY_OP_LT" -> CARE_LIST_HOLIDAY_OP_LT
//        "CARE_LIST_HOLIDAY_OP_LTE" -> CARE_LIST_HOLIDAY_OP_LTE
//        "CARE_LIST_HOLIDAY_OP_STARTS_WITH" -> CARE_LIST_HOLIDAY_OP_STARTS_WITH
//        "CARE_LIST_HOLIDAY_OP_CONTAINS" -> CARE_LIST_HOLIDAY_OP_CONTAINS
//        "CARE_LIST_HOLIDAY_FIELD_ID" -> CARE_LIST_HOLIDAY_FIELD_ID
//        "CARE_LIST_HOLIDAY_FIELD_STAFF_ID" -> CARE_LIST_HOLIDAY_FIELD_STAFF_ID
//        "CARE_LIST_HOLIDAY_FIELD_AVAILABILITY" -> CARE_LIST_HOLIDAY_FIELD_AVAILABILITY
//        "CARE_LIST_HOLIDAY_FIELD_IS_ON" -> CARE_LIST_HOLIDAY_FIELD_IS_ON
//        "CARE_LIST_HOLIDAY_FIELD_REASON" -> CARE_LIST_HOLIDAY_FIELD_REASON
//        "CARE_LIST_SLOT_AVAILABILITY_MONDAY_MORNING" -> CARE_LIST_SLOT_AVAILABILITY_MONDAY_MORNING
//        "CARE_LIST_SLOT_AVAILABILITY_MONDAY_LUNCH" -> CARE_LIST_SLOT_AVAILABILITY_MONDAY_LUNCH
//        "CARE_LIST_SLOT_AVAILABILITY_MONDAY_TEA" -> CARE_LIST_SLOT_AVAILABILITY_MONDAY_TEA
//        "CARE_LIST_SLOT_AVAILABILITY_MONDAY_EVENING" -> CARE_LIST_SLOT_AVAILABILITY_MONDAY_EVENING
//        "CARE_LIST_SLOT_AVAILABILITY_MONDAY_NIGHT" -> CARE_LIST_SLOT_AVAILABILITY_MONDAY_NIGHT
//        "CARE_LIST_SLOT_AVAILABILITY_TUESDAY_MORNING" -> CARE_LIST_SLOT_AVAILABILITY_TUESDAY_MORNING
//        "CARE_LIST_SLOT_AVAILABILITY_TUESDAY_LUNCH" -> CARE_LIST_SLOT_AVAILABILITY_TUESDAY_LUNCH
//        "CARE_LIST_SLOT_AVAILABILITY_TUESDAY_TEA" -> CARE_LIST_SLOT_AVAILABILITY_TUESDAY_TEA
//        "CARE_LIST_SLOT_AVAILABILITY_TUESDAY_EVENING" -> CARE_LIST_SLOT_AVAILABILITY_TUESDAY_EVENING
//        "CARE_LIST_SLOT_AVAILABILITY_TUESDAY_NIGHT" -> CARE_LIST_SLOT_AVAILABILITY_TUESDAY_NIGHT
//        "CARE_LIST_SLOT_AVAILABILITY_WEDNESDAY_MORNING" -> CARE_LIST_SLOT_AVAILABILITY_WEDNESDAY_MORNING
//        "CARE_LIST_SLOT_AVAILABILITY_WEDNESDAY_LUNCH" -> CARE_LIST_SLOT_AVAILABILITY_WEDNESDAY_LUNCH
//        "CARE_LIST_SLOT_AVAILABILITY_WEDNESDAY_TEA" -> CARE_LIST_SLOT_AVAILABILITY_WEDNESDAY_TEA
//        "CARE_LIST_SLOT_AVAILABILITY_WEDNESDAY_EVENING" -> CARE_LIST_SLOT_AVAILABILITY_WEDNESDAY_EVENING
//        "CARE_LIST_SLOT_AVAILABILITY_WEDNESDAY_NIGHT" -> CARE_LIST_SLOT_AVAILABILITY_WEDNESDAY_NIGHT
//        "CARE_LIST_SLOT_AVAILABILITY_THURSDAY_MORNING" -> CARE_LIST_SLOT_AVAILABILITY_THURSDAY_MORNING
//        "CARE_LIST_SLOT_AVAILABILITY_THURSDAY_LUNCH" -> CARE_LIST_SLOT_AVAILABILITY_THURSDAY_LUNCH
//        "CARE_LIST_SLOT_AVAILABILITY_THURSDAY_TEA" -> CARE_LIST_SLOT_AVAILABILITY_THURSDAY_TEA
//        "CARE_LIST_SLOT_AVAILABILITY_THURSDAY_EVENING" -> CARE_LIST_SLOT_AVAILABILITY_THURSDAY_EVENING
//        "CARE_LIST_SLOT_AVAILABILITY_THURSDAY_NIGHT" -> CARE_LIST_SLOT_AVAILABILITY_THURSDAY_NIGHT
//        "CARE_LIST_SLOT_AVAILABILITY_FRIDAY_MORNING" -> CARE_LIST_SLOT_AVAILABILITY_FRIDAY_MORNING
//        "CARE_LIST_SLOT_AVAILABILITY_FRIDAY_LUNCH" -> CARE_LIST_SLOT_AVAILABILITY_FRIDAY_LUNCH
//        "CARE_LIST_SLOT_AVAILABILITY_FRIDAY_TEA" -> CARE_LIST_SLOT_AVAILABILITY_FRIDAY_TEA
//        "CARE_LIST_SLOT_AVAILABILITY_FRIDAY_EVENING" -> CARE_LIST_SLOT_AVAILABILITY_FRIDAY_EVENING
//        "CARE_LIST_SLOT_AVAILABILITY_FRIDAY_NIGHT" -> CARE_LIST_SLOT_AVAILABILITY_FRIDAY_NIGHT
//        "CARE_LIST_SLOT_AVAILABILITY_SATURDAY_MORNING" -> CARE_LIST_SLOT_AVAILABILITY_SATURDAY_MORNING
//        "CARE_LIST_SLOT_AVAILABILITY_SATURDAY_LUNCH" -> CARE_LIST_SLOT_AVAILABILITY_SATURDAY_LUNCH
//        "CARE_LIST_SLOT_AVAILABILITY_SATURDAY_TEA" -> CARE_LIST_SLOT_AVAILABILITY_SATURDAY_TEA
//        "CARE_LIST_SLOT_AVAILABILITY_SATURDAY_EVENING" -> CARE_LIST_SLOT_AVAILABILITY_SATURDAY_EVENING
//        "CARE_LIST_SLOT_AVAILABILITY_SATURDAY_NIGHT" -> CARE_LIST_SLOT_AVAILABILITY_SATURDAY_NIGHT
//        "CARE_LIST_SLOT_AVAILABILITY_SUNDAY_MORNING" -> CARE_LIST_SLOT_AVAILABILITY_SUNDAY_MORNING
//        "CARE_LIST_SLOT_AVAILABILITY_SUNDAY_LUNCH" -> CARE_LIST_SLOT_AVAILABILITY_SUNDAY_LUNCH
//        "CARE_LIST_SLOT_AVAILABILITY_SUNDAY_TEA" -> CARE_LIST_SLOT_AVAILABILITY_SUNDAY_TEA
//        "CARE_LIST_SLOT_AVAILABILITY_SUNDAY_EVENING" -> CARE_LIST_SLOT_AVAILABILITY_SUNDAY_EVENING
//        "CARE_LIST_SLOT_AVAILABILITY_SUNDAY_NIGHT" -> CARE_LIST_SLOT_AVAILABILITY_SUNDAY_NIGHT
//        "CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE" -> CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE
//        "CARE_LIST_SLOT_SLOT_TYPE_BREAKFAST30" -> CARE_LIST_SLOT_SLOT_TYPE_BREAKFAST30
//        "CARE_LIST_SLOT_SLOT_TYPE_BREAKFAST45" -> CARE_LIST_SLOT_SLOT_TYPE_BREAKFAST45
//        "CARE_LIST_SLOT_SLOT_TYPE_BREAKFAST60" -> CARE_LIST_SLOT_SLOT_TYPE_BREAKFAST60
//        "CARE_LIST_SLOT_SLOT_TYPE_LUNCH30" -> CARE_LIST_SLOT_SLOT_TYPE_LUNCH30
//        "CARE_LIST_SLOT_SLOT_TYPE_LUNCH45" -> CARE_LIST_SLOT_SLOT_TYPE_LUNCH45
//        "CARE_LIST_SLOT_SLOT_TYPE_LUNCH60" -> CARE_LIST_SLOT_SLOT_TYPE_LUNCH60
//        "CARE_LIST_SLOT_SLOT_TYPE_TEA30" -> CARE_LIST_SLOT_SLOT_TYPE_TEA30
//        "CARE_LIST_SLOT_SLOT_TYPE_TEA45" -> CARE_LIST_SLOT_SLOT_TYPE_TEA45
//        "CARE_LIST_SLOT_SLOT_TYPE_TEA60" -> CARE_LIST_SLOT_SLOT_TYPE_TEA60
//        "CARE_LIST_SLOT_SLOT_TYPE_BEDTIME30" -> CARE_LIST_SLOT_SLOT_TYPE_BEDTIME30
//        "CARE_LIST_SLOT_SLOT_TYPE_BEDTIME45" -> CARE_LIST_SLOT_SLOT_TYPE_BEDTIME45
//        "CARE_LIST_SLOT_SLOT_TYPE_BEDTIME60" -> CARE_LIST_SLOT_SLOT_TYPE_BEDTIME60
//        "CARE_LIST_SLOT_SLOT_TYPE_LONG_HOURS" -> CARE_LIST_SLOT_SLOT_TYPE_LONG_HOURS
//        "CARE_LIST_SLOT_SLOT_TYPE_WAKING_NIGHT" -> CARE_LIST_SLOT_SLOT_TYPE_WAKING_NIGHT
//        "CARE_LIST_SLOT_SLOT_TYPE_LIVE_IN" -> CARE_LIST_SLOT_SLOT_TYPE_LIVE_IN
//        "CARE_LIST_SLOT_GENDER_FEMALE" -> CARE_LIST_SLOT_GENDER_FEMALE
//        "CARE_LIST_SLOT_GENDER_MALE" -> CARE_LIST_SLOT_GENDER_MALE
//        "CARE_LIST_SLOT_OP_NONE" -> CARE_LIST_SLOT_OP_NONE
//        "CARE_LIST_SLOT_OP_EQ" -> CARE_LIST_SLOT_OP_EQ
//        "CARE_LIST_SLOT_OP_GT" -> CARE_LIST_SLOT_OP_GT
//        "CARE_LIST_SLOT_OP_GTE" -> CARE_LIST_SLOT_OP_GTE
//        "CARE_LIST_SLOT_OP_LT" -> CARE_LIST_SLOT_OP_LT
//        "CARE_LIST_SLOT_OP_LTE" -> CARE_LIST_SLOT_OP_LTE
//        "CARE_LIST_SLOT_FIELD_ID" -> CARE_LIST_SLOT_FIELD_ID
//        "CARE_LIST_SLOT_FIELD_USER_ID" -> CARE_LIST_SLOT_FIELD_USER_ID
//        "CARE_LIST_SLOT_FIELD_START_TIME" -> CARE_LIST_SLOT_FIELD_START_TIME
//        "CARE_LIST_SLOT_FIELD_END_TIME" -> CARE_LIST_SLOT_FIELD_END_TIME
//        "CARE_LIST_SLOT_FIELD_DURATION_MINS" -> CARE_LIST_SLOT_FIELD_DURATION_MINS
//        "CARE_LIST_SLOT_FIELD_EARLIEST_START" -> CARE_LIST_SLOT_FIELD_EARLIEST_START
//        "CARE_LIST_SLOT_FIELD_LATEST_START" -> CARE_LIST_SLOT_FIELD_LATEST_START
//        "CARE_LIST_SLOT_FIELD_IDEAL_START" -> CARE_LIST_SLOT_FIELD_IDEAL_START
//        "CARE_LIST_SLOT_FIELD_PERMISSIONED_FROM" -> CARE_LIST_SLOT_FIELD_PERMISSIONED_FROM
//        "CARE_LIST_SLOT_FIELD_PERMISSIONED_TO" -> CARE_LIST_SLOT_FIELD_PERMISSIONED_TO
//        "CARE_LIST_SLOT_FIELD_WEIGHT" -> CARE_LIST_SLOT_FIELD_WEIGHT
//        "CARE_LIST_SLOT_FIELD_MAX_LATE_MINS" -> CARE_LIST_SLOT_FIELD_MAX_LATE_MINS
//        "CARE_LIST_SLOT_FIELD_MAX_EARLY_LEAVE_MIN" -> CARE_LIST_SLOT_FIELD_MAX_EARLY_LEAVE_MIN
//        "CARE_LIST_SLOT_FIELD_STAFFS_EARLY_LEAVE_COUNT" -> CARE_LIST_SLOT_FIELD_STAFFS_EARLY_LEAVE_COUNT
//        "CARE_LIST_SLOT_FIELD_STAFFS_REQUIRED" -> CARE_LIST_SLOT_FIELD_STAFFS_REQUIRED
//        "CARE_LIST_SLOT_FIELD_AVAILABILITY" -> CARE_LIST_SLOT_FIELD_AVAILABILITY
//        "CARE_LIST_SLOT_FIELD_SLOT_TYPE" -> CARE_LIST_SLOT_FIELD_SLOT_TYPE
//        "CARE_LIST_SLOT_FIELD_GENDER" -> CARE_LIST_SLOT_FIELD_GENDER
//        "CARE_LIST_WEIGHT_OP_NONE" -> CARE_LIST_WEIGHT_OP_NONE
//        "CARE_LIST_WEIGHT_OP_EQ" -> CARE_LIST_WEIGHT_OP_EQ
//        "CARE_LIST_WEIGHT_OP_GT" -> CARE_LIST_WEIGHT_OP_GT
//        "CARE_LIST_WEIGHT_OP_GTE" -> CARE_LIST_WEIGHT_OP_GTE
//        "CARE_LIST_WEIGHT_OP_LT" -> CARE_LIST_WEIGHT_OP_LT
//        "CARE_LIST_WEIGHT_OP_LTE" -> CARE_LIST_WEIGHT_OP_LTE
//        "CARE_LIST_WEIGHT_FIELD_ID" -> CARE_LIST_WEIGHT_FIELD_ID
//        "CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_UNCOVERED_HIGH_PRIORITY_MULTIPLIER" -> CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_UNCOVERED_HIGH_PRIORITY_MULTIPLIER
//        "CARE_LIST_WEIGHT_FIELD_WEIGHT_MIN_SAME_CLIENT_GAP_MINS" -> CARE_LIST_WEIGHT_FIELD_WEIGHT_MIN_SAME_CLIENT_GAP_MINS
//        "CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_NON_PREFERRED_WORKER" -> CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_NON_PREFERRED_WORKER
//        "CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PARTIAL_DOUBLE_UP" -> CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PARTIAL_DOUBLE_UP
//        "CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PER_MINUTE_EARLY_LEAVE" -> CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PER_MINUTE_EARLY_LEAVE
//        "CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PER_MINUTE_LATE" -> CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PER_MINUTE_LATE
//        "CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PER_MINUTE_PERMISSIONED_STRETCH" -> CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PER_MINUTE_PERMISSIONED_STRETCH
//        "CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PER_MINUTE_START_MOVED" -> CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PER_MINUTE_START_MOVED
//        "CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PER_MINUTE_TRAVEL" -> CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PER_MINUTE_TRAVEL
//        "CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PER_TAXI_JOURNEY" -> CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_PER_TAXI_JOURNEY
//        "CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_UNCOVERED_VISIT" -> CARE_LIST_WEIGHT_FIELD_WEIGHT_PENALTY_UNCOVERED_VISIT
//        "CARE_LIST_SHIFT_STATUS_FALSE" -> CARE_LIST_SHIFT_STATUS_FALSE
//        "CARE_LIST_SHIFT_STATUS_TRUE" -> CARE_LIST_SHIFT_STATUS_TRUE
//        "CARE_LIST_SHIFT_OP_NONE" -> CARE_LIST_SHIFT_OP_NONE
//        "CARE_LIST_SHIFT_OP_EQ" -> CARE_LIST_SHIFT_OP_EQ
//        "CARE_LIST_SHIFT_OP_GT" -> CARE_LIST_SHIFT_OP_GT
//        "CARE_LIST_SHIFT_OP_GTE" -> CARE_LIST_SHIFT_OP_GTE
//        "CARE_LIST_SHIFT_OP_LT" -> CARE_LIST_SHIFT_OP_LT
//        "CARE_LIST_SHIFT_OP_LTE" -> CARE_LIST_SHIFT_OP_LTE
//        "CARE_LIST_SHIFT_FIELD_ID" -> CARE_LIST_SHIFT_FIELD_ID
//        "CARE_LIST_SHIFT_FIELD_ROTA_ID" -> CARE_LIST_SHIFT_FIELD_ROTA_ID
//        "CARE_LIST_SHIFT_FIELD_STAFF_ID" -> CARE_LIST_SHIFT_FIELD_STAFF_ID
//        "CARE_LIST_SHIFT_FIELD_SLOT_ID" -> CARE_LIST_SHIFT_FIELD_SLOT_ID
//        "CARE_LIST_SHIFT_FIELD_START_TIME" -> CARE_LIST_SHIFT_FIELD_START_TIME
//        "CARE_LIST_SHIFT_FIELD_END_TIME" -> CARE_LIST_SHIFT_FIELD_END_TIME
//        "CARE_LIST_SHIFT_FIELD_STATUS" -> CARE_LIST_SHIFT_FIELD_STATUS
//        "CARE_LIST_SHIFT_FIELD_CLOCK_IN" -> CARE_LIST_SHIFT_FIELD_CLOCK_IN
//        "CARE_LIST_SHIFT_FIELD_CLOCK_OUT" -> CARE_LIST_SHIFT_FIELD_CLOCK_OUT
//        "CARE_LIST_SHIFT_FIELD_RATING" -> CARE_LIST_SHIFT_FIELD_RATING
//        "CARE_LIST_TRAVEL_OP_NONE" -> CARE_LIST_TRAVEL_OP_NONE
//        "CARE_LIST_TRAVEL_OP_EQ" -> CARE_LIST_TRAVEL_OP_EQ
//        "CARE_LIST_TRAVEL_OP_GT" -> CARE_LIST_TRAVEL_OP_GT
//        "CARE_LIST_TRAVEL_OP_GTE" -> CARE_LIST_TRAVEL_OP_GTE
//        "CARE_LIST_TRAVEL_OP_LT" -> CARE_LIST_TRAVEL_OP_LT
//        "CARE_LIST_TRAVEL_OP_LTE" -> CARE_LIST_TRAVEL_OP_LTE
//        "CARE_LIST_TRAVEL_FIELD_ID" -> CARE_LIST_TRAVEL_FIELD_ID
//        "CARE_LIST_TRAVEL_FIELD_FROM_USER_ID" -> CARE_LIST_TRAVEL_FIELD_FROM_USER_ID
//        "CARE_LIST_TRAVEL_FIELD_TO_USER_ID" -> CARE_LIST_TRAVEL_FIELD_TO_USER_ID
//        "CARE_LIST_TRAVEL_FIELD_CAR" -> CARE_LIST_TRAVEL_FIELD_CAR
//        "CARE_LIST_TRAVEL_FIELD_BIKE" -> CARE_LIST_TRAVEL_FIELD_BIKE
//        "CARE_LIST_TRAVEL_FIELD_WALK" -> CARE_LIST_TRAVEL_FIELD_WALK
//        "CARE_LIST_TRAVEL_FIELD_TRANSIT" -> CARE_LIST_TRAVEL_FIELD_TRANSIT
//        "CARE_VALIDATE_ROTA_SAVE_FALSE" -> CARE_VALIDATE_ROTA_SAVE_FALSE
//        "CARE_VALIDATE_ROTA_SAVE_TRUE" -> CARE_VALIDATE_ROTA_SAVE_TRUE
//        "CHAT_LIST_POST_POST_TYPE_CLOCK_IN" -> CHAT_LIST_POST_POST_TYPE_CLOCK_IN
//        "CHAT_LIST_POST_POST_TYPE_CLOCK_OUT" -> CHAT_LIST_POST_POST_TYPE_CLOCK_OUT
//        "CHAT_LIST_POST_POST_TYPE_ROTA" -> CHAT_LIST_POST_POST_TYPE_ROTA
//        "CHAT_LIST_POST_POST_TYPE_STAFF" -> CHAT_LIST_POST_POST_TYPE_STAFF
//        "CHAT_LIST_POST_OP_NONE" -> CHAT_LIST_POST_OP_NONE
//        "CHAT_LIST_POST_OP_EQ" -> CHAT_LIST_POST_OP_EQ
//        "CHAT_LIST_POST_OP_GT" -> CHAT_LIST_POST_OP_GT
//        "CHAT_LIST_POST_OP_GTE" -> CHAT_LIST_POST_OP_GTE
//        "CHAT_LIST_POST_OP_LT" -> CHAT_LIST_POST_OP_LT
//        "CHAT_LIST_POST_OP_LTE" -> CHAT_LIST_POST_OP_LTE
//        "CHAT_LIST_POST_FIELD_ID" -> CHAT_LIST_POST_FIELD_ID
//        "CHAT_LIST_POST_FIELD_USER_ID" -> CHAT_LIST_POST_FIELD_USER_ID
//        "CHAT_LIST_POST_FIELD_POST_TYPE" -> CHAT_LIST_POST_FIELD_POST_TYPE
//        "CHAT_LIST_POST_FIELD_TIMESTAMP" -> CHAT_LIST_POST_FIELD_TIMESTAMP
//        "CHAT_LIST_REPLY_OP_NONE" -> CHAT_LIST_REPLY_OP_NONE
//        "CHAT_LIST_REPLY_OP_EQ" -> CHAT_LIST_REPLY_OP_EQ
//        "CHAT_LIST_REPLY_OP_GT" -> CHAT_LIST_REPLY_OP_GT
//        "CHAT_LIST_REPLY_OP_GTE" -> CHAT_LIST_REPLY_OP_GTE
//        "CHAT_LIST_REPLY_OP_LT" -> CHAT_LIST_REPLY_OP_LT
//        "CHAT_LIST_REPLY_OP_LTE" -> CHAT_LIST_REPLY_OP_LTE
//        "CHAT_LIST_REPLY_FIELD_ID" -> CHAT_LIST_REPLY_FIELD_ID
//        "CHAT_LIST_REPLY_FIELD_POST_ID" -> CHAT_LIST_REPLY_FIELD_POST_ID
//        "CHAT_LIST_REPLY_FIELD_USER_ID" -> CHAT_LIST_REPLY_FIELD_USER_ID
//        "CHAT_LIST_REPLY_FIELD_ASSET_ID" -> CHAT_LIST_REPLY_FIELD_ASSET_ID
//        "CHAT_LIST_READ_OP_NONE" -> CHAT_LIST_READ_OP_NONE
//        "CHAT_LIST_READ_OP_EQ" -> CHAT_LIST_READ_OP_EQ
//        "CHAT_LIST_READ_OP_GT" -> CHAT_LIST_READ_OP_GT
//        "CHAT_LIST_READ_OP_GTE" -> CHAT_LIST_READ_OP_GTE
//        "CHAT_LIST_READ_OP_LT" -> CHAT_LIST_READ_OP_LT
//        "CHAT_LIST_READ_OP_LTE" -> CHAT_LIST_READ_OP_LTE
//        "CHAT_LIST_READ_FIELD_ID" -> CHAT_LIST_READ_FIELD_ID
//        "CHAT_LIST_READ_FIELD_USER_ID" -> CHAT_LIST_READ_FIELD_USER_ID
//        "CHAT_LIST_READ_FIELD_POST_ID" -> CHAT_LIST_READ_FIELD_POST_ID
//        "CHAT_LIST_READ_FIELD_TIMESTAMP" -> CHAT_LIST_READ_FIELD_TIMESTAMP
//        "CHAT_PIN_OP_NONE" -> CHAT_PIN_OP_NONE
//        "CHAT_PIN_OP_EQ" -> CHAT_PIN_OP_EQ
//        "CHAT_PIN_OP_GT" -> CHAT_PIN_OP_GT
//        "CHAT_PIN_OP_GTE" -> CHAT_PIN_OP_GTE
//        "CHAT_PIN_OP_LT" -> CHAT_PIN_OP_LT
//        "CHAT_PIN_OP_LTE" -> CHAT_PIN_OP_LTE
//        "CHAT_PIN_FIELD_ID" -> CHAT_PIN_FIELD_ID
//        "CHAT_PIN_FIELD_USER_ID" -> CHAT_PIN_FIELD_USER_ID
//        "CHAT_PIN_FIELD_POST_ID" -> CHAT_PIN_FIELD_POST_ID
//        "CHAT_PIN_FIELD_PINNED" -> CHAT_PIN_FIELD_PINNED
//        "GEO_LIST_GEO_OP_NONE" -> GEO_LIST_GEO_OP_NONE
//        "GEO_LIST_GEO_OP_EQ" -> GEO_LIST_GEO_OP_EQ
//        "GEO_LIST_GEO_OP_GT" -> GEO_LIST_GEO_OP_GT
//        "GEO_LIST_GEO_OP_GTE" -> GEO_LIST_GEO_OP_GTE
//        "GEO_LIST_GEO_OP_LT" -> GEO_LIST_GEO_OP_LT
//        "GEO_LIST_GEO_OP_LTE" -> GEO_LIST_GEO_OP_LTE
//        "GEO_LIST_GEO_OP_STARTS_WITH" -> GEO_LIST_GEO_OP_STARTS_WITH
//        "GEO_LIST_GEO_OP_CONTAINS" -> GEO_LIST_GEO_OP_CONTAINS
//        "GEO_LIST_GEO_FIELD_ID" -> GEO_LIST_GEO_FIELD_ID
//        "GEO_LIST_GEO_FIELD_LAT" -> GEO_LIST_GEO_FIELD_LAT
//        "GEO_LIST_GEO_FIELD_LONG" -> GEO_LIST_GEO_FIELD_LONG
//        "GEO_LIST_GEO_FIELD_COUNTRY" -> GEO_LIST_GEO_FIELD_COUNTRY
//        "GEO_LIST_GEO_FIELD_POSTCODE" -> GEO_LIST_GEO_FIELD_POSTCODE
//        "GEO_LIST_TRACKER_OP_NONE" -> GEO_LIST_TRACKER_OP_NONE
//        "GEO_LIST_TRACKER_OP_EQ" -> GEO_LIST_TRACKER_OP_EQ
//        "GEO_LIST_TRACKER_OP_GT" -> GEO_LIST_TRACKER_OP_GT
//        "GEO_LIST_TRACKER_OP_GTE" -> GEO_LIST_TRACKER_OP_GTE
//        "GEO_LIST_TRACKER_OP_LT" -> GEO_LIST_TRACKER_OP_LT
//        "GEO_LIST_TRACKER_OP_LTE" -> GEO_LIST_TRACKER_OP_LTE
//        "GEO_LIST_TRACKER_FIELD_ID" -> GEO_LIST_TRACKER_FIELD_ID
//        "GEO_LIST_TRACKER_FIELD_USER_ID" -> GEO_LIST_TRACKER_FIELD_USER_ID
//        "GEO_LIST_TRACKER_FIELD_LAT" -> GEO_LIST_TRACKER_FIELD_LAT
//        "GEO_LIST_TRACKER_FIELD_LONG" -> GEO_LIST_TRACKER_FIELD_LONG
//        "GEO_LIST_TRACKER_FIELD_TIMESTAMP" -> GEO_LIST_TRACKER_FIELD_TIMESTAMP
//        "ASSET_LIST_FILE_PERMISSION_OWNER" -> ASSET_LIST_FILE_PERMISSION_OWNER
//        "ASSET_LIST_FILE_PERMISSION_STAFF" -> ASSET_LIST_FILE_PERMISSION_STAFF
//        "ASSET_LIST_FILE_PERMISSION_PUBLIC" -> ASSET_LIST_FILE_PERMISSION_PUBLIC
//        "ASSET_LIST_FILE_PERMISSION_PASSWORD" -> ASSET_LIST_FILE_PERMISSION_PASSWORD
//        "ASSET_LIST_FILE_ASSET_TYPE_AUDIO" -> ASSET_LIST_FILE_ASSET_TYPE_AUDIO
//        "ASSET_LIST_FILE_ASSET_TYPE_IMAGE" -> ASSET_LIST_FILE_ASSET_TYPE_IMAGE
//        "ASSET_LIST_FILE_ASSET_TYPE_VIDEO" -> ASSET_LIST_FILE_ASSET_TYPE_VIDEO
//        "ASSET_LIST_FILE_ASSET_TYPE_TEXT" -> ASSET_LIST_FILE_ASSET_TYPE_TEXT
//        "ASSET_LIST_FILE_ASSET_TYPE_APPLICATION" -> ASSET_LIST_FILE_ASSET_TYPE_APPLICATION
//        "ASSET_LIST_FILE_MIME_AUDIO_MP3" -> ASSET_LIST_FILE_MIME_AUDIO_MP3
//        "ASSET_LIST_FILE_MIME_IMAGE_PNG" -> ASSET_LIST_FILE_MIME_IMAGE_PNG
//        "ASSET_LIST_FILE_MIME_IMAGE_JPG" -> ASSET_LIST_FILE_MIME_IMAGE_JPG
//        "ASSET_LIST_FILE_MIME_TEXT_PLAIN" -> ASSET_LIST_FILE_MIME_TEXT_PLAIN
//        "ASSET_LIST_FILE_MIME_APPLICATION_PDF" -> ASSET_LIST_FILE_MIME_APPLICATION_PDF
//        "ASSET_LIST_FILE_MIME_VIDEO_MP4" -> ASSET_LIST_FILE_MIME_VIDEO_MP4
//        "ASSET_LIST_FILE_MIME_HCL" -> ASSET_LIST_FILE_MIME_HCL
//        "ASSET_LIST_FILE_MIME_TEXT_HTML" -> ASSET_LIST_FILE_MIME_TEXT_HTML
//        "ASSET_LIST_FILE_OP_NONE" -> ASSET_LIST_FILE_OP_NONE
//        "ASSET_LIST_FILE_OP_EQ" -> ASSET_LIST_FILE_OP_EQ
//        "ASSET_LIST_FILE_OP_GT" -> ASSET_LIST_FILE_OP_GT
//        "ASSET_LIST_FILE_OP_GTE" -> ASSET_LIST_FILE_OP_GTE
//        "ASSET_LIST_FILE_OP_LT" -> ASSET_LIST_FILE_OP_LT
//        "ASSET_LIST_FILE_OP_LTE" -> ASSET_LIST_FILE_OP_LTE
//        "ASSET_LIST_FILE_FIELD_ID" -> ASSET_LIST_FILE_FIELD_ID
//        "ASSET_LIST_FILE_FIELD_USER_ID" -> ASSET_LIST_FILE_FIELD_USER_ID
//        "ASSET_LIST_FILE_FIELD_ASSET_TYPE" -> ASSET_LIST_FILE_FIELD_ASSET_TYPE
//        "ASSET_LIST_FILE_FIELD_MIME" -> ASSET_LIST_FILE_FIELD_MIME
//        "ASSET_LIST_FILE_FIELD_PERMISSION" -> ASSET_LIST_FILE_FIELD_PERMISSION
//        "MUSIC_LIST_LINE_OP_NONE" -> MUSIC_LIST_LINE_OP_NONE
//        "MUSIC_LIST_LINE_OP_EQ" -> MUSIC_LIST_LINE_OP_EQ
//        "MUSIC_LIST_LINE_OP_GT" -> MUSIC_LIST_LINE_OP_GT
//        "MUSIC_LIST_LINE_OP_GTE" -> MUSIC_LIST_LINE_OP_GTE
//        "MUSIC_LIST_LINE_OP_LT" -> MUSIC_LIST_LINE_OP_LT
//        "MUSIC_LIST_LINE_OP_LTE" -> MUSIC_LIST_LINE_OP_LTE
//        "MUSIC_LIST_LINE_FIELD_ID" -> MUSIC_LIST_LINE_FIELD_ID
//        "MUSIC_LIST_LINE_FIELD_ASSET_ID" -> MUSIC_LIST_LINE_FIELD_ASSET_ID
//        "MUSIC_LIST_PART_OP_NONE" -> MUSIC_LIST_PART_OP_NONE
//        "MUSIC_LIST_PART_OP_EQ" -> MUSIC_LIST_PART_OP_EQ
//        "MUSIC_LIST_PART_OP_GT" -> MUSIC_LIST_PART_OP_GT
//        "MUSIC_LIST_PART_OP_GTE" -> MUSIC_LIST_PART_OP_GTE
//        "MUSIC_LIST_PART_OP_LT" -> MUSIC_LIST_PART_OP_LT
//        "MUSIC_LIST_PART_OP_LTE" -> MUSIC_LIST_PART_OP_LTE
//        "MUSIC_LIST_PART_FIELD_ID" -> MUSIC_LIST_PART_FIELD_ID
//        "MUSIC_LIST_PART_FIELD_LINE_ID" -> MUSIC_LIST_PART_FIELD_LINE_ID
//        "MUSIC_LIST_PART_FIELD_WORD_ID" -> MUSIC_LIST_PART_FIELD_WORD_ID
//        "MUSIC_LIST_ANNOTATION_ANNOTATION_TYPE_MEANING" -> MUSIC_LIST_ANNOTATION_ANNOTATION_TYPE_MEANING
//        "MUSIC_LIST_ANNOTATION_ANNOTATION_TYPE_GOAL" -> MUSIC_LIST_ANNOTATION_ANNOTATION_TYPE_GOAL
//        "MUSIC_LIST_ANNOTATION_OP_NONE" -> MUSIC_LIST_ANNOTATION_OP_NONE
//        "MUSIC_LIST_ANNOTATION_OP_EQ" -> MUSIC_LIST_ANNOTATION_OP_EQ
//        "MUSIC_LIST_ANNOTATION_OP_GT" -> MUSIC_LIST_ANNOTATION_OP_GT
//        "MUSIC_LIST_ANNOTATION_OP_GTE" -> MUSIC_LIST_ANNOTATION_OP_GTE
//        "MUSIC_LIST_ANNOTATION_OP_LT" -> MUSIC_LIST_ANNOTATION_OP_LT
//        "MUSIC_LIST_ANNOTATION_OP_LTE" -> MUSIC_LIST_ANNOTATION_OP_LTE
//        "MUSIC_LIST_ANNOTATION_OP_STARTS_WITH" -> MUSIC_LIST_ANNOTATION_OP_STARTS_WITH
//        "MUSIC_LIST_ANNOTATION_OP_CONTAINS" -> MUSIC_LIST_ANNOTATION_OP_CONTAINS
//        "MUSIC_LIST_ANNOTATION_FIELD_ID" -> MUSIC_LIST_ANNOTATION_FIELD_ID
//        "MUSIC_LIST_ANNOTATION_FIELD_LINE_ID" -> MUSIC_LIST_ANNOTATION_FIELD_LINE_ID
//        "MUSIC_LIST_ANNOTATION_FIELD_ANNOTATION_TYPE" -> MUSIC_LIST_ANNOTATION_FIELD_ANNOTATION_TYPE
//        "MUSIC_LIST_ANNOTATION_FIELD_VALUE" -> MUSIC_LIST_ANNOTATION_FIELD_VALUE
//        "MUSIC_LIST_GENRE_OP_NONE" -> MUSIC_LIST_GENRE_OP_NONE
//        "MUSIC_LIST_GENRE_OP_EQ" -> MUSIC_LIST_GENRE_OP_EQ
//        "MUSIC_LIST_GENRE_OP_GT" -> MUSIC_LIST_GENRE_OP_GT
//        "MUSIC_LIST_GENRE_OP_GTE" -> MUSIC_LIST_GENRE_OP_GTE
//        "MUSIC_LIST_GENRE_OP_LT" -> MUSIC_LIST_GENRE_OP_LT
//        "MUSIC_LIST_GENRE_OP_LTE" -> MUSIC_LIST_GENRE_OP_LTE
//        "MUSIC_LIST_GENRE_OP_STARTS_WITH" -> MUSIC_LIST_GENRE_OP_STARTS_WITH
//        "MUSIC_LIST_GENRE_OP_CONTAINS" -> MUSIC_LIST_GENRE_OP_CONTAINS
//        "MUSIC_LIST_GENRE_FIELD_ID" -> MUSIC_LIST_GENRE_FIELD_ID
//        "MUSIC_LIST_GENRE_FIELD_VALUE" -> MUSIC_LIST_GENRE_FIELD_VALUE
//        "MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_IMAGE" -> MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_IMAGE
//        "MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_GENRE" -> MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_GENRE
//        "MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_LYRICS" -> MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_LYRICS
//        "MUSIC_EXTRACT_ASSET_HEADER_SYLT" -> MUSIC_EXTRACT_ASSET_HEADER_SYLT
//        "MUSIC_EXTRACT_ASSET_HEADER_USLT" -> MUSIC_EXTRACT_ASSET_HEADER_USLT
//        "MUSIC_EXTRACT_ASSET_SEPARATOR_LINE" -> MUSIC_EXTRACT_ASSET_SEPARATOR_LINE
//        "MUSIC_EXTRACT_ASSET_SEPARATOR_WORD" -> MUSIC_EXTRACT_ASSET_SEPARATOR_WORD
//        "MUSIC_EXTRACT_ASSET_SEPARATOR_PART" -> MUSIC_EXTRACT_ASSET_SEPARATOR_PART
//        "MUSIC_EXTRACT_ASSET_LAST_END_MS" -> MUSIC_EXTRACT_ASSET_LAST_END_MS
//        "GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ANNOTATION_MEANING" -> GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ANNOTATION_MEANING
//        "GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ANNOTATION_GOAL" -> GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ANNOTATION_GOAL
//        "GRAPH_LIST_LINK_LINK_TYPE_MUSIC_LIST_LYRICS" -> GRAPH_LIST_LINK_LINK_TYPE_MUSIC_LIST_LYRICS
//        "GRAPH_LIST_LINK_LINK_TYPE_MUSIC_LIST_LINE" -> GRAPH_LIST_LINK_LINK_TYPE_MUSIC_LIST_LINE
//        "GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_LYRICS" -> GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_LYRICS
//        "GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_GENRE" -> GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_GENRE
//        "GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_SONG_COVER" -> GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_SONG_COVER
//        "GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CLOCK_IN" -> GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CLOCK_IN
//        "GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CLOCK_OUT" -> GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CLOCK_OUT
//        "GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CARE_PLAN" -> GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CARE_PLAN
//        "GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CHAT_REPLY" -> GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CHAT_REPLY
//        "GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_CLOCK_IN" -> GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_CLOCK_IN
//        "GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_CLOCK_OUT" -> GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_CLOCK_OUT
//        "GRAPH_LIST_LINK_LINK_TYPE_CHAT_LIST_POST_RECIPIENT" -> GRAPH_LIST_LINK_LINK_TYPE_CHAT_LIST_POST_RECIPIENT
//        "GRAPH_LIST_LINK_LINK_TYPE_ASSET_CAN_READ" -> GRAPH_LIST_LINK_LINK_TYPE_ASSET_CAN_READ
//        "GRAPH_LIST_LINK_LINK_TYPE_CHAT_POST_SHIFT" -> GRAPH_LIST_LINK_LINK_TYPE_CHAT_POST_SHIFT
//        "GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ROTA_RULES" -> GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ROTA_RULES
//        "GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ROTA_CARE_WORKER" -> GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ROTA_CARE_WORKER
//        "GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ROTA_SERVICE_USER" -> GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ROTA_SERVICE_USER
//        "GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_ROTA" -> GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_ROTA
//        "GRAPH_LIST_LINK_LINK_TYPE_GATEKEEP_ASSET_PUBLIC" -> GRAPH_LIST_LINK_LINK_TYPE_GATEKEEP_ASSET_PUBLIC
//        "GRAPH_LIST_LINK_LINK_TYPE_GATEKEEP_ASSET_LOGGED_IN" -> GRAPH_LIST_LINK_LINK_TYPE_GATEKEEP_ASSET_LOGGED_IN
//        "GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ROTA_TRAVEL" -> GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_ROTA_TRAVEL
//        "GRAPH_LIST_LINK_OP_NONE" -> GRAPH_LIST_LINK_OP_NONE
//        "GRAPH_LIST_LINK_OP_EQ" -> GRAPH_LIST_LINK_OP_EQ
//        "GRAPH_LIST_LINK_OP_GT" -> GRAPH_LIST_LINK_OP_GT
//        "GRAPH_LIST_LINK_OP_GTE" -> GRAPH_LIST_LINK_OP_GTE
//        "GRAPH_LIST_LINK_OP_LT" -> GRAPH_LIST_LINK_OP_LT
//        "GRAPH_LIST_LINK_OP_LTE" -> GRAPH_LIST_LINK_OP_LTE
//        "GRAPH_LIST_LINK_FIELD_ID" -> GRAPH_LIST_LINK_FIELD_ID
//        "GRAPH_LIST_LINK_FIELD_A_ID" -> GRAPH_LIST_LINK_FIELD_A_ID
//        "GRAPH_LIST_LINK_FIELD_B_ID" -> GRAPH_LIST_LINK_FIELD_B_ID
//        "GRAPH_LIST_LINK_FIELD_LINK_TYPE" -> GRAPH_LIST_LINK_FIELD_LINK_TYPE
//        "GRAPH_LIST_GROUP_OP_NONE" -> GRAPH_LIST_GROUP_OP_NONE
//        "GRAPH_LIST_GROUP_OP_EQ" -> GRAPH_LIST_GROUP_OP_EQ
//        "GRAPH_LIST_GROUP_OP_GT" -> GRAPH_LIST_GROUP_OP_GT
//        "GRAPH_LIST_GROUP_OP_GTE" -> GRAPH_LIST_GROUP_OP_GTE
//        "GRAPH_LIST_GROUP_OP_LT" -> GRAPH_LIST_GROUP_OP_LT
//        "GRAPH_LIST_GROUP_OP_LTE" -> GRAPH_LIST_GROUP_OP_LTE
//        "GRAPH_LIST_GROUP_OP_STARTS_WITH" -> GRAPH_LIST_GROUP_OP_STARTS_WITH
//        "GRAPH_LIST_GROUP_OP_CONTAINS" -> GRAPH_LIST_GROUP_OP_CONTAINS
//        "GRAPH_LIST_GROUP_FIELD_ID" -> GRAPH_LIST_GROUP_FIELD_ID
//        "GRAPH_LIST_GROUP_FIELD_NAME" -> GRAPH_LIST_GROUP_FIELD_NAME
//        "LOCALE_LIST_LANG_OP_NONE" -> LOCALE_LIST_LANG_OP_NONE
//        "LOCALE_LIST_LANG_OP_EQ" -> LOCALE_LIST_LANG_OP_EQ
//        "LOCALE_LIST_LANG_OP_GT" -> LOCALE_LIST_LANG_OP_GT
//        "LOCALE_LIST_LANG_OP_GTE" -> LOCALE_LIST_LANG_OP_GTE
//        "LOCALE_LIST_LANG_OP_LT" -> LOCALE_LIST_LANG_OP_LT
//        "LOCALE_LIST_LANG_OP_LTE" -> LOCALE_LIST_LANG_OP_LTE
//        "LOCALE_LIST_LANG_OP_STARTS_WITH" -> LOCALE_LIST_LANG_OP_STARTS_WITH
//        "LOCALE_LIST_LANG_OP_CONTAINS" -> LOCALE_LIST_LANG_OP_CONTAINS
//        "LOCALE_LIST_LANG_FIELD_ID" -> LOCALE_LIST_LANG_FIELD_ID
//        "LOCALE_LIST_LANG_FIELD_CODE2" -> LOCALE_LIST_LANG_FIELD_CODE2
//        "LOCALE_LIST_WORD_OP_NONE" -> LOCALE_LIST_WORD_OP_NONE
//        "LOCALE_LIST_WORD_OP_EQ" -> LOCALE_LIST_WORD_OP_EQ
//        "LOCALE_LIST_WORD_OP_GT" -> LOCALE_LIST_WORD_OP_GT
//        "LOCALE_LIST_WORD_OP_GTE" -> LOCALE_LIST_WORD_OP_GTE
//        "LOCALE_LIST_WORD_OP_LT" -> LOCALE_LIST_WORD_OP_LT
//        "LOCALE_LIST_WORD_OP_LTE" -> LOCALE_LIST_WORD_OP_LTE
//        "LOCALE_LIST_WORD_OP_STARTS_WITH" -> LOCALE_LIST_WORD_OP_STARTS_WITH
//        "LOCALE_LIST_WORD_OP_CONTAINS" -> LOCALE_LIST_WORD_OP_CONTAINS
//        "LOCALE_LIST_WORD_FIELD_ID" -> LOCALE_LIST_WORD_FIELD_ID
//        "LOCALE_LIST_WORD_FIELD_LANG_ID" -> LOCALE_LIST_WORD_FIELD_LANG_ID
//        "LOCALE_LIST_WORD_FIELD_TEXT" -> LOCALE_LIST_WORD_FIELD_TEXT
//        "PAYMENT_LIST_PAYMENT_OP_NONE" -> PAYMENT_LIST_PAYMENT_OP_NONE
//        "PAYMENT_LIST_PAYMENT_OP_EQ" -> PAYMENT_LIST_PAYMENT_OP_EQ
//        "PAYMENT_LIST_PAYMENT_OP_GT" -> PAYMENT_LIST_PAYMENT_OP_GT
//        "PAYMENT_LIST_PAYMENT_OP_GTE" -> PAYMENT_LIST_PAYMENT_OP_GTE
//        "PAYMENT_LIST_PAYMENT_OP_LT" -> PAYMENT_LIST_PAYMENT_OP_LT
//        "PAYMENT_LIST_PAYMENT_OP_LTE" -> PAYMENT_LIST_PAYMENT_OP_LTE
//        "PAYMENT_LIST_PAYMENT_FIELD_ID" -> PAYMENT_LIST_PAYMENT_FIELD_ID
//        "PAYMENT_LIST_PAYMENT_FIELD_USER_ID" -> PAYMENT_LIST_PAYMENT_FIELD_USER_ID
//        "PAYMENT_LIST_PAYMENT_FIELD_B_ID" -> PAYMENT_LIST_PAYMENT_FIELD_B_ID
//        "PAYMENT_LIST_PAYMENT_FIELD_PENCE" -> PAYMENT_LIST_PAYMENT_FIELD_PENCE
//        "PAYMENT_LIST_PAYMENT_FIELD_TIMESTAMP" -> PAYMENT_LIST_PAYMENT_FIELD_TIMESTAMP
//        "PAYMENT_LIST_PAYMENT_FIELD_UNTIL" -> PAYMENT_LIST_PAYMENT_FIELD_UNTIL
//        "LOG_READ_ENTRY_MAX_COUNT" -> LOG_READ_ENTRY_MAX_COUNT
//        "UI_LIST_INSTANCE_OP_NONE" -> UI_LIST_INSTANCE_OP_NONE
//        "UI_LIST_INSTANCE_OP_EQ" -> UI_LIST_INSTANCE_OP_EQ
//        "UI_LIST_INSTANCE_OP_GT" -> UI_LIST_INSTANCE_OP_GT
//        "UI_LIST_INSTANCE_OP_GTE" -> UI_LIST_INSTANCE_OP_GTE
//        "UI_LIST_INSTANCE_OP_LT" -> UI_LIST_INSTANCE_OP_LT
//        "UI_LIST_INSTANCE_OP_LTE" -> UI_LIST_INSTANCE_OP_LTE
//        "UI_LIST_INSTANCE_FIELD_ID" -> UI_LIST_INSTANCE_FIELD_ID
//        "UI_LIST_INSTANCE_FIELD_USER_ID" -> UI_LIST_INSTANCE_FIELD_USER_ID
//        "UI_LIST_INSTANCE_FIELD_SCREEN_ID" -> UI_LIST_INSTANCE_FIELD_SCREEN_ID
//        "UI_LIST_INSTANCE_FIELD_ARG_A" -> UI_LIST_INSTANCE_FIELD_ARG_A
//        "UI_LIST_INSTANCE_FIELD_ASSET_ID" -> UI_LIST_INSTANCE_FIELD_ASSET_ID
//        "USER_LIST_ORG_OP_NONE" -> USER_LIST_ORG_OP_NONE
//        "USER_LIST_ORG_OP_EQ" -> USER_LIST_ORG_OP_EQ
//        "USER_LIST_ORG_OP_GT" -> USER_LIST_ORG_OP_GT
//        "USER_LIST_ORG_OP_GTE" -> USER_LIST_ORG_OP_GTE
//        "USER_LIST_ORG_OP_LT" -> USER_LIST_ORG_OP_LT
//        "USER_LIST_ORG_OP_LTE" -> USER_LIST_ORG_OP_LTE
//        "USER_LIST_ORG_OP_STARTS_WITH" -> USER_LIST_ORG_OP_STARTS_WITH
//        "USER_LIST_ORG_OP_CONTAINS" -> USER_LIST_ORG_OP_CONTAINS
//        "USER_LIST_ORG_FIELD_ID" -> USER_LIST_ORG_FIELD_ID
//        "USER_LIST_ORG_FIELD_NAME" -> USER_LIST_ORG_FIELD_NAME
//        "USER_LIST_ID_USER_TYPE_SERVICE_USER" -> USER_LIST_ID_USER_TYPE_SERVICE_USER
//        "USER_LIST_ID_USER_TYPE_STAFF" -> USER_LIST_ID_USER_TYPE_STAFF
//        "USER_LIST_ID_USER_TYPE_CANDIDATE" -> USER_LIST_ID_USER_TYPE_CANDIDATE
//        "USER_LIST_ID_USER_TYPE_MANAGEMENT" -> USER_LIST_ID_USER_TYPE_MANAGEMENT
//        "USER_LIST_ID_USER_TYPE_COMPANY" -> USER_LIST_ID_USER_TYPE_COMPANY
//        "USER_LIST_ID_USER_TYPE_BOT" -> USER_LIST_ID_USER_TYPE_BOT
//        "USER_LIST_ID_MASK_USER_TYPE_SERVICE_USER" -> USER_LIST_ID_MASK_USER_TYPE_SERVICE_USER
//        "USER_LIST_ID_MASK_USER_TYPE_STAFF" -> USER_LIST_ID_MASK_USER_TYPE_STAFF
//        "USER_LIST_ID_MASK_USER_TYPE_CANDIDATE" -> USER_LIST_ID_MASK_USER_TYPE_CANDIDATE
//        "USER_LIST_ID_MASK_USER_TYPE_MANAGEMENT" -> USER_LIST_ID_MASK_USER_TYPE_MANAGEMENT
//        "USER_LIST_ID_MASK_USER_TYPE_COMPANY" -> USER_LIST_ID_MASK_USER_TYPE_COMPANY
//        "USER_LIST_ID_MASK_USER_TYPE_BOT" -> USER_LIST_ID_MASK_USER_TYPE_BOT
//        "USER_LIST_ID_OP_NONE" -> USER_LIST_ID_OP_NONE
//        "USER_LIST_ID_OP_EQ" -> USER_LIST_ID_OP_EQ
//        "USER_LIST_ID_OP_GT" -> USER_LIST_ID_OP_GT
//        "USER_LIST_ID_OP_GTE" -> USER_LIST_ID_OP_GTE
//        "USER_LIST_ID_OP_LT" -> USER_LIST_ID_OP_LT
//        "USER_LIST_ID_OP_LTE" -> USER_LIST_ID_OP_LTE
//        "USER_LIST_ID_FIELD_ID" -> USER_LIST_ID_FIELD_ID
//        "USER_LIST_ID_FIELD_USER_TYPE" -> USER_LIST_ID_FIELD_USER_TYPE
//        "USER_LIST_ID_FIELD_PASSWORD" -> USER_LIST_ID_FIELD_PASSWORD
//        "USER_LIST_ID_FIELD_ASSET_ID" -> USER_LIST_ID_FIELD_ASSET_ID
//        "USER_LIST_ORG_LINK_B_KIND_USER" -> USER_LIST_ORG_LINK_B_KIND_USER
//        "USER_LIST_ORG_LINK_B_KIND_SHIFT" -> USER_LIST_ORG_LINK_B_KIND_SHIFT
//        "USER_LIST_ORG_LINK_B_KIND_WHITELIST" -> USER_LIST_ORG_LINK_B_KIND_WHITELIST
//        "USER_LIST_ORG_LINK_B_KIND_ROTA" -> USER_LIST_ORG_LINK_B_KIND_ROTA
//        "USER_LIST_ORG_LINK_OP_NONE" -> USER_LIST_ORG_LINK_OP_NONE
//        "USER_LIST_ORG_LINK_OP_EQ" -> USER_LIST_ORG_LINK_OP_EQ
//        "USER_LIST_ORG_LINK_OP_GT" -> USER_LIST_ORG_LINK_OP_GT
//        "USER_LIST_ORG_LINK_OP_GTE" -> USER_LIST_ORG_LINK_OP_GTE
//        "USER_LIST_ORG_LINK_OP_LT" -> USER_LIST_ORG_LINK_OP_LT
//        "USER_LIST_ORG_LINK_OP_LTE" -> USER_LIST_ORG_LINK_OP_LTE
//        "USER_LIST_ORG_LINK_FIELD_ID" -> USER_LIST_ORG_LINK_FIELD_ID
//        "USER_LIST_ORG_LINK_FIELD_ORG_ID" -> USER_LIST_ORG_LINK_FIELD_ORG_ID
//        "USER_LIST_ORG_LINK_FIELD_B_ID" -> USER_LIST_ORG_LINK_FIELD_B_ID
//        "USER_LIST_ORG_LINK_FIELD_B_KIND" -> USER_LIST_ORG_LINK_FIELD_B_KIND
//        "USER_LIST_PERSONAL_GENDER_FEMALE" -> USER_LIST_PERSONAL_GENDER_FEMALE
//        "USER_LIST_PERSONAL_GENDER_MALE" -> USER_LIST_PERSONAL_GENDER_MALE
//        "USER_LIST_PERSONAL_DATE_OF_BIRTH_YEAR_FROM" -> USER_LIST_PERSONAL_DATE_OF_BIRTH_YEAR_FROM
//        "USER_LIST_PERSONAL_SHIFT_DATE_OF_BIRTH_MONTH" -> USER_LIST_PERSONAL_SHIFT_DATE_OF_BIRTH_MONTH
//        "USER_LIST_PERSONAL_SHIFT_DATE_OF_BIRTH_YEAR" -> USER_LIST_PERSONAL_SHIFT_DATE_OF_BIRTH_YEAR
//        "USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_DAY" -> USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_DAY
//        "USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_MONTH" -> USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_MONTH
//        "USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_YEAR" -> USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_YEAR
//        "USER_LIST_PERSONAL_OP_NONE" -> USER_LIST_PERSONAL_OP_NONE
//        "USER_LIST_PERSONAL_OP_EQ" -> USER_LIST_PERSONAL_OP_EQ
//        "USER_LIST_PERSONAL_OP_GT" -> USER_LIST_PERSONAL_OP_GT
//        "USER_LIST_PERSONAL_OP_GTE" -> USER_LIST_PERSONAL_OP_GTE
//        "USER_LIST_PERSONAL_OP_LT" -> USER_LIST_PERSONAL_OP_LT
//        "USER_LIST_PERSONAL_OP_LTE" -> USER_LIST_PERSONAL_OP_LTE
//        "USER_LIST_PERSONAL_OP_STARTS_WITH" -> USER_LIST_PERSONAL_OP_STARTS_WITH
//        "USER_LIST_PERSONAL_OP_CONTAINS" -> USER_LIST_PERSONAL_OP_CONTAINS
//        "USER_LIST_PERSONAL_FIELD_ID" -> USER_LIST_PERSONAL_FIELD_ID
//        "USER_LIST_PERSONAL_FIELD_USER_ID" -> USER_LIST_PERSONAL_FIELD_USER_ID
//        "USER_LIST_PERSONAL_FIELD_DATE_OF_BIRTH" -> USER_LIST_PERSONAL_FIELD_DATE_OF_BIRTH
//        "USER_LIST_PERSONAL_FIELD_GENDER" -> USER_LIST_PERSONAL_FIELD_GENDER
//        "USER_LIST_PERSONAL_FIELD_FIRST_NAME" -> USER_LIST_PERSONAL_FIELD_FIRST_NAME
//        "USER_LIST_PERSONAL_FIELD_LAST_NAME" -> USER_LIST_PERSONAL_FIELD_LAST_NAME
//        "USER_LIST_META_AVAILABILITY_MONDAY_MORNING" -> USER_LIST_META_AVAILABILITY_MONDAY_MORNING
//        "USER_LIST_META_AVAILABILITY_MONDAY_LUNCH" -> USER_LIST_META_AVAILABILITY_MONDAY_LUNCH
//        "USER_LIST_META_AVAILABILITY_MONDAY_TEA" -> USER_LIST_META_AVAILABILITY_MONDAY_TEA
//        "USER_LIST_META_AVAILABILITY_MONDAY_EVENING" -> USER_LIST_META_AVAILABILITY_MONDAY_EVENING
//        "USER_LIST_META_AVAILABILITY_MONDAY_NIGHT" -> USER_LIST_META_AVAILABILITY_MONDAY_NIGHT
//        "USER_LIST_META_AVAILABILITY_TUESDAY_MORNING" -> USER_LIST_META_AVAILABILITY_TUESDAY_MORNING
//        "USER_LIST_META_AVAILABILITY_TUESDAY_LUNCH" -> USER_LIST_META_AVAILABILITY_TUESDAY_LUNCH
//        "USER_LIST_META_AVAILABILITY_TUESDAY_TEA" -> USER_LIST_META_AVAILABILITY_TUESDAY_TEA
//        "USER_LIST_META_AVAILABILITY_TUESDAY_EVENING" -> USER_LIST_META_AVAILABILITY_TUESDAY_EVENING
//        "USER_LIST_META_AVAILABILITY_TUESDAY_NIGHT" -> USER_LIST_META_AVAILABILITY_TUESDAY_NIGHT
//        "USER_LIST_META_AVAILABILITY_WEDNESDAY_MORNING" -> USER_LIST_META_AVAILABILITY_WEDNESDAY_MORNING
//        "USER_LIST_META_AVAILABILITY_WEDNESDAY_LUNCH" -> USER_LIST_META_AVAILABILITY_WEDNESDAY_LUNCH
//        "USER_LIST_META_AVAILABILITY_WEDNESDAY_TEA" -> USER_LIST_META_AVAILABILITY_WEDNESDAY_TEA
//        "USER_LIST_META_AVAILABILITY_WEDNESDAY_EVENING" -> USER_LIST_META_AVAILABILITY_WEDNESDAY_EVENING
//        "USER_LIST_META_AVAILABILITY_WEDNESDAY_NIGHT" -> USER_LIST_META_AVAILABILITY_WEDNESDAY_NIGHT
//        "USER_LIST_META_AVAILABILITY_THURSDAY_MORNING" -> USER_LIST_META_AVAILABILITY_THURSDAY_MORNING
//        "USER_LIST_META_AVAILABILITY_THURSDAY_LUNCH" -> USER_LIST_META_AVAILABILITY_THURSDAY_LUNCH
//        "USER_LIST_META_AVAILABILITY_THURSDAY_TEA" -> USER_LIST_META_AVAILABILITY_THURSDAY_TEA
//        "USER_LIST_META_AVAILABILITY_THURSDAY_EVENING" -> USER_LIST_META_AVAILABILITY_THURSDAY_EVENING
//        "USER_LIST_META_AVAILABILITY_THURSDAY_NIGHT" -> USER_LIST_META_AVAILABILITY_THURSDAY_NIGHT
//        "USER_LIST_META_AVAILABILITY_FRIDAY_MORNING" -> USER_LIST_META_AVAILABILITY_FRIDAY_MORNING
//        "USER_LIST_META_AVAILABILITY_FRIDAY_LUNCH" -> USER_LIST_META_AVAILABILITY_FRIDAY_LUNCH
//        "USER_LIST_META_AVAILABILITY_FRIDAY_TEA" -> USER_LIST_META_AVAILABILITY_FRIDAY_TEA
//        "USER_LIST_META_AVAILABILITY_FRIDAY_EVENING" -> USER_LIST_META_AVAILABILITY_FRIDAY_EVENING
//        "USER_LIST_META_AVAILABILITY_FRIDAY_NIGHT" -> USER_LIST_META_AVAILABILITY_FRIDAY_NIGHT
//        "USER_LIST_META_AVAILABILITY_SATURDAY_MORNING" -> USER_LIST_META_AVAILABILITY_SATURDAY_MORNING
//        "USER_LIST_META_AVAILABILITY_SATURDAY_LUNCH" -> USER_LIST_META_AVAILABILITY_SATURDAY_LUNCH
//        "USER_LIST_META_AVAILABILITY_SATURDAY_TEA" -> USER_LIST_META_AVAILABILITY_SATURDAY_TEA
//        "USER_LIST_META_AVAILABILITY_SATURDAY_EVENING" -> USER_LIST_META_AVAILABILITY_SATURDAY_EVENING
//        "USER_LIST_META_AVAILABILITY_SATURDAY_NIGHT" -> USER_LIST_META_AVAILABILITY_SATURDAY_NIGHT
//        "USER_LIST_META_AVAILABILITY_SUNDAY_MORNING" -> USER_LIST_META_AVAILABILITY_SUNDAY_MORNING
//        "USER_LIST_META_AVAILABILITY_SUNDAY_LUNCH" -> USER_LIST_META_AVAILABILITY_SUNDAY_LUNCH
//        "USER_LIST_META_AVAILABILITY_SUNDAY_TEA" -> USER_LIST_META_AVAILABILITY_SUNDAY_TEA
//        "USER_LIST_META_AVAILABILITY_SUNDAY_EVENING" -> USER_LIST_META_AVAILABILITY_SUNDAY_EVENING
//        "USER_LIST_META_AVAILABILITY_SUNDAY_NIGHT" -> USER_LIST_META_AVAILABILITY_SUNDAY_NIGHT
//        "USER_LIST_META_AVAILABILITY_MONDAY" -> USER_LIST_META_AVAILABILITY_MONDAY
//        "USER_LIST_META_AVAILABILITY_TUESDAY" -> USER_LIST_META_AVAILABILITY_TUESDAY
//        "USER_LIST_META_AVAILABILITY_WEDNESDAY" -> USER_LIST_META_AVAILABILITY_WEDNESDAY
//        "USER_LIST_META_AVAILABILITY_THURSDAY" -> USER_LIST_META_AVAILABILITY_THURSDAY
//        "USER_LIST_META_AVAILABILITY_FRIDAY" -> USER_LIST_META_AVAILABILITY_FRIDAY
//        "USER_LIST_META_AVAILABILITY_SATURDAY" -> USER_LIST_META_AVAILABILITY_SATURDAY
//        "USER_LIST_META_AVAILABILITY_SUNDAY" -> USER_LIST_META_AVAILABILITY_SUNDAY
//        "USER_LIST_META_TRANSPORT_PUBLIC" -> USER_LIST_META_TRANSPORT_PUBLIC
//        "USER_LIST_META_OP_NONE" -> USER_LIST_META_OP_NONE
//        "USER_LIST_META_OP_EQ" -> USER_LIST_META_OP_EQ
//        "USER_LIST_META_OP_GT" -> USER_LIST_META_OP_GT
//        "USER_LIST_META_OP_GTE" -> USER_LIST_META_OP_GTE
//        "USER_LIST_META_OP_LT" -> USER_LIST_META_OP_LT
//        "USER_LIST_META_OP_LTE" -> USER_LIST_META_OP_LTE
//        "USER_LIST_META_OP_STARTS_WITH" -> USER_LIST_META_OP_STARTS_WITH
//        "USER_LIST_META_OP_CONTAINS" -> USER_LIST_META_OP_CONTAINS
//        "USER_LIST_META_FIELD_ID" -> USER_LIST_META_FIELD_ID
//        "USER_LIST_META_FIELD_USER_ID" -> USER_LIST_META_FIELD_USER_ID
//        "USER_LIST_META_FIELD_AVAILABILITY" -> USER_LIST_META_FIELD_AVAILABILITY
//        "USER_LIST_META_FIELD_BREAK_MINS" -> USER_LIST_META_FIELD_BREAK_MINS
//        "USER_LIST_META_FIELD_BREAK_REQUIRED_AFTER_MINS" -> USER_LIST_META_FIELD_BREAK_REQUIRED_AFTER_MINS
//        "USER_LIST_META_FIELD_TRANSPORT" -> USER_LIST_META_FIELD_TRANSPORT
//        "USER_LIST_META_FIELD_DISTINCT_STAFF_PER_DAY" -> USER_LIST_META_FIELD_DISTINCT_STAFF_PER_DAY
//        "USER_LIST_META_FIELD_STAFF_CALL_PER_DAY" -> USER_LIST_META_FIELD_STAFF_CALL_PER_DAY
//        "USER_LIST_META_FIELD_USERNAME" -> USER_LIST_META_FIELD_USERNAME
//        else -> error("no constant named $name")
//    }
//}
//
//private fun Map<String, Any?>.number(key: String): Double = when (val value = this[key]) {
//    is Double -> value
//    is Float -> value.toDouble()
//    is Long -> value.toDouble()
//    is Int -> value.toDouble()
//    is Short -> value.toDouble()
//    is Byte -> value.toDouble()
//    is ULong -> value.toDouble()
//    is UInt -> value.toDouble()
//    is UShort -> value.toDouble()
//    is UByte -> value.toDouble()
//    null -> error("the call has no $key")
//    else -> error("$key is not a number")
//}
//
//private fun Map<String, Any?>.long(key: String): Long = number(key).toLong()
//private fun Map<String, Any?>.long(key: String, absent: Long): Long = if (containsKey(key)) long(key) else absent
//private fun Map<String, Any?>.ulong(key: String): ULong = number(key).toULong()
//private fun Map<String, Any?>.ulong(key: String, absent: ULong): ULong = if (containsKey(key)) ulong(key) else absent
//private fun Map<String, Any?>.uint(key: String): UInt = number(key).toUInt()
//private fun Map<String, Any?>.uint(key: String, absent: UInt): UInt = if (containsKey(key)) uint(key) else absent
//private fun Map<String, Any?>.int(key: String): Int = number(key).toInt()
//private fun Map<String, Any?>.int(key: String, absent: Int): Int = if (containsKey(key)) int(key) else absent
//private fun Map<String, Any?>.ushort(key: String): UShort = number(key).toInt().toUShort()
//private fun Map<String, Any?>.ushort(key: String, absent: UShort): UShort = if (containsKey(key)) ushort(key) else absent
//private fun Map<String, Any?>.short(key: String): Short = number(key).toInt().toShort()
//private fun Map<String, Any?>.short(key: String, absent: Short): Short = if (containsKey(key)) short(key) else absent
//private fun Map<String, Any?>.ubyte(key: String): UByte = number(key).toInt().toUByte()
//private fun Map<String, Any?>.ubyte(key: String, absent: UByte): UByte = if (containsKey(key)) ubyte(key) else absent
//private fun Map<String, Any?>.byte(key: String): Byte = number(key).toInt().toByte()
//private fun Map<String, Any?>.byte(key: String, absent: Byte): Byte = if (containsKey(key)) byte(key) else absent
//private fun Map<String, Any?>.double(key: String): Double = number(key)
//private fun Map<String, Any?>.double(key: String, absent: Double): Double = if (containsKey(key)) double(key) else absent
//private fun Map<String, Any?>.float(key: String): Float = number(key).toFloat()
//private fun Map<String, Any?>.float(key: String, absent: Float): Float = if (containsKey(key)) float(key) else absent
//private fun Map<String, Any?>.text(key: String): String = when (val value = this[key]) {
//    is String -> value
//    null -> error("the call has no $key")
//    else -> error("$key is not text")
//}
//private fun Map<String, Any?>.text(key: String, absent: String): String = if (containsKey(key)) text(key) else absent
//private fun Map<String, Any?>.bytes(key: String): ByteArray = when (val value = this[key]) {
//    is ByteArray -> value
//    is String -> value.encodeToByteArray()
//    null -> error("the call has no $key")
//    else -> error("$key is not bytes")
//}
//private fun Map<String, Any?>.list(key: String): List<String> = when (val value = this[key]) {
//    is List<*> -> value.map { item -> if (item is String) item else error("$key holds something that is not text") }
//    null -> emptyList()
//    else -> error("$key is not a list")
//}
//