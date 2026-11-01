//package market.femi.models
//
//fun slotTypeLabel(slotType: UByte): String = when (slotType) {
//    CARE_LIST_SLOT_SLOT_TYPE_BREAKFAST30 -> "Breakfast30"
//    CARE_LIST_SLOT_SLOT_TYPE_BREAKFAST45 -> "Breakfast45"
//    CARE_LIST_SLOT_SLOT_TYPE_BREAKFAST60 -> "Breakfast60"
//    CARE_LIST_SLOT_SLOT_TYPE_LUNCH30 -> "Lunch30"
//    CARE_LIST_SLOT_SLOT_TYPE_LUNCH45 -> "Lunch45"
//    CARE_LIST_SLOT_SLOT_TYPE_LUNCH60 -> "Lunch60"
//    CARE_LIST_SLOT_SLOT_TYPE_TEA30 -> "Tea30"
//    CARE_LIST_SLOT_SLOT_TYPE_TEA45 -> "Tea45"
//    CARE_LIST_SLOT_SLOT_TYPE_TEA60 -> "Tea60"
//    CARE_LIST_SLOT_SLOT_TYPE_BEDTIME30 -> "Bedtime30"
//    CARE_LIST_SLOT_SLOT_TYPE_BEDTIME45 -> "Bedtime45"
//    CARE_LIST_SLOT_SLOT_TYPE_BEDTIME60 -> "Bedtime60"
//    CARE_LIST_SLOT_SLOT_TYPE_LONG_HOURS -> "LongHours"
//    CARE_LIST_SLOT_SLOT_TYPE_WAKING_NIGHT -> "WakingNight"
//    CARE_LIST_SLOT_SLOT_TYPE_LIVE_IN -> "LiveIn"
//    else -> ""
//}
//
//fun genderLabel(gender: UByte): String = when (gender) {
//    CARE_LIST_SLOT_GENDER_FEMALE -> "Female"
//    CARE_LIST_SLOT_GENDER_MALE -> "Male"
//    else -> ""
//}
//
//fun CareListSlotRef.availabilityLabel(index: Int = 0, baseOffset: Int = 0): String = when ((availability(index, baseOffset) and CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE.inv()).toInt()) {
//    0 -> "MondayMorning"
//    1 -> "MondayLunch"
//    2 -> "MondayTea"
//    3 -> "MondayEvening"
//    4 -> "MondayNight"
//    5 -> "TuesdayMorning"
//    6 -> "TuesdayLunch"
//    7 -> "TuesdayTea"
//    8 -> "TuesdayEvening"
//    9 -> "TuesdayNight"
//    10 -> "WednesdayMorning"
//    11 -> "WednesdayLunch"
//    12 -> "WednesdayTea"
//    13 -> "WednesdayEvening"
//    14 -> "WednesdayNight"
//    15 -> "ThursdayMorning"
//    16 -> "ThursdayLunch"
//    17 -> "ThursdayTea"
//    18 -> "ThursdayEvening"
//    19 -> "ThursdayNight"
//    20 -> "FridayMorning"
//    21 -> "FridayLunch"
//    22 -> "FridayTea"
//    23 -> "FridayEvening"
//    24 -> "FridayNight"
//    25 -> "SaturdayMorning"
//    26 -> "SaturdayLunch"
//    27 -> "SaturdayTea"
//    28 -> "SaturdayEvening"
//    29 -> "SaturdayNight"
//    30 -> "SundayMorning"
//    31 -> "SundayLunch"
//    32 -> "SundayTea"
//    33 -> "SundayEvening"
//    34 -> "SundayNight"
//    35 -> "NotAvailable"
//    else -> error("availability ${availability(index, baseOffset).toInt()}")
//}
//
//fun dayLabel(availability: UByte): String = when (availability.toInt() / 5) {
//    0 -> "Monday"
//    1 -> "Tuesday"
//    2 -> "Wednesday"
//    3 -> "Thursday"
//    4 -> "Friday"
//    5 -> "Saturday"
//    6 -> "Sunday"
//    else -> ""
//}
//
//fun mealLabel(availability: UByte): String = when (availability.toInt() % 5) {
//    0 -> "morning"
//    1 -> "lunch"
//    2 -> "tea"
//    3 -> "evening"
//    4 -> "night"
//    else -> ""
//}
//