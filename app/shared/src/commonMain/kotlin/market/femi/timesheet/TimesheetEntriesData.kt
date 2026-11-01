//package market.femi.timesheet
//
//import kotlin.math.roundToLong
//import kotlin.time.Clock
//import kotlinx.datetime.DateTimeUnit
//import kotlinx.datetime.LocalDate
//import kotlinx.datetime.TimeZone
//import kotlinx.datetime.minus
//import kotlinx.datetime.plus
//import kotlinx.datetime.todayIn
//import kotlinx.serialization.Serializable
//import kotlinx.serialization.json.Json
//import market.femi.State
//
//const val TIMESHEET_ENTRIES_KEY = "timesheetAppEntries"
//const val TIMESHEET_STAFF_NAME_KEY = "staffName"
//const val TIMESHEET_PAY_PERIOD_KEY = "payPeriod"
//const val LIVE_IN_CARE_HOURS = 8.58
//const val WAKING_NIGHT_HOURS = 9.0
//const val SLEEP_IN_HOURS = 5.0
//const val FORTY_FIVE_MINS_HOURS = 0.75
//const val THIRTY_MINS_HOURS = 0.5
//
//@Serializable
//data class TimesheetEntry(
//    val id: Long,
//    val epochDay: Long,
//    val timeFrom: String,
//    val timeTo: String,
//    val serviceUserInitials: String,
//    val serviceUserPostCode: String,
//    val liveInCare: Boolean,
//    val longShiftHours: Double?,
//    val wakingNight: Boolean,
//    val sleepIn: Boolean,
//    val standardHours: Int?,
//    val fortyFiveMins: Boolean,
//    val thirtyMins: Boolean,
//)
//
//fun timesheetEntries(state: State): List<TimesheetEntry> =
//    state.kv.getStringOrNull(TIMESHEET_ENTRIES_KEY).let { saved -> if (saved == null) emptyList() else Json.decodeFromString<List<TimesheetEntry>>(saved) } +
//        state.kv.keys.filter { it.startsWith("$TIMESHEET_ENTRIES_KEY.") }.map { key ->
//            Json.decodeFromString<TimesheetEntry>(state.kv.getStringOrNull(key).let { saved -> if (saved == null) error("timesheet entry $key is listed but not saved") else saved })
//        }
//
//fun saveTimesheetEntries(state: State, entries: List<TimesheetEntry>) {
//    for (key in state.kv.keys.filter { it.startsWith("$TIMESHEET_ENTRIES_KEY.") }) {
//        if (entries.none { "$TIMESHEET_ENTRIES_KEY.${it.id}" == key }) state.kv.remove(key)
//    }
//    for (entry in entries) state.kv.putString("$TIMESHEET_ENTRIES_KEY.${entry.id}", Json.encodeToString(entry))
//    state.kv.remove(TIMESHEET_ENTRIES_KEY)
//}
//
//const val TIMESHEET_DRAFT_KEY = "timesheetDraft"
//
//fun timesheetDraft(state: State): TimesheetEntry =
//    Json.decodeFromString<TimesheetEntry>(state.kv.getStringOrNull(TIMESHEET_DRAFT_KEY).let { saved -> if (saved == null) error("no timesheet draft is saved") else saved })
//
//fun saveTimesheetDraft(state: State, entry: TimesheetEntry) {
//    state.kv.putString(TIMESHEET_DRAFT_KEY, Json.encodeToString(entry))
//}
//
//fun visitTypeNames(entry: TimesheetEntry): String = listOfNotNull(
//    if (entry.liveInCare) "Live-in care" else null,
//    entry.longShiftHours.let { if (it == null) null else "Long shift ${hoursMinutes(it)}" },
//    if (entry.wakingNight) "Waking night" else null,
//    if (entry.sleepIn) "Sleep-in" else null,
//    entry.standardHours.let { if (it == null) null else "Standard $it hr${if (it > 1) "s" else ""}" },
//    if (entry.fortyFiveMins) "45 mins" else null,
//    if (entry.thirtyMins) "30 mins" else null,
//).joinToString(", ")
//
//fun newTimesheetEntry(): TimesheetEntry = TimesheetEntry(
//    id = Clock.System.now().toEpochMilliseconds(),
//    epochDay = Clock.System.todayIn(TimeZone.currentSystemDefault()).toEpochDays(),
//    timeFrom = "",
//    timeTo = "",
//    serviceUserInitials = "",
//    serviceUserPostCode = "",
//    liveInCare = false,
//    longShiftHours = null,
//    wakingNight = false,
//    sleepIn = false,
//    standardHours = null,
//    fortyFiveMins = false,
//    thirtyMins = false,
//)
//
//fun totalHours(entry: TimesheetEntry): Double =
//    (if (entry.liveInCare) LIVE_IN_CARE_HOURS else 0.0) +
//        entry.longShiftHours.let { if (it == null) 0.0 else it } +
//        (if (entry.wakingNight) WAKING_NIGHT_HOURS else 0.0) +
//        (if (entry.sleepIn) SLEEP_IN_HOURS else 0.0) +
//        entry.standardHours.let { if (it == null) 0.0 else it.toDouble() } +
//        (if (entry.fortyFiveMins) FORTY_FIVE_MINS_HOURS else 0.0) +
//        (if (entry.thirtyMins) THIRTY_MINS_HOURS else 0.0)
//
//fun twoDecimals(value: Double): String {
//    val hundredths = (value * 100).roundToLong()
//    return "${hundredths / 100}.${(hundredths % 100).toString().padStart(2, '0')}"
//}
//
//fun hoursMinutes(hours: Double): String {
//    val minutes = (hours * 60).roundToLong()
//    return if (minutes % 60 > 0) "${minutes / 60} hrs ${minutes % 60} mins" else "${minutes / 60} hrs"
//}
//
//fun dayLabel(epochDay: Long): String {
//    val date = LocalDate.fromEpochDays(epochDay)
//    return "${date.dayOfWeek.name.lowercase().replaceFirstChar { it.uppercase() }} ${date.day} ${date.month.name.lowercase().replaceFirstChar { it.uppercase() }} ${date.year}"
//}
//
//fun entriesLabel(count: Int): String = if (count == 1) "1 entry" else "$count entries"
//
//fun currentMonth(): String {
//    val today = Clock.System.todayIn(TimeZone.currentSystemDefault())
//    val last = LocalDate(today.year, today.month, 1).plus(1, DateTimeUnit.MONTH).minus(1, DateTimeUnit.DAY)
//    return "1st-${last.day}th ${today.month.name.lowercase().replaceFirstChar { it.uppercase() }} ${today.year}"
//}
//