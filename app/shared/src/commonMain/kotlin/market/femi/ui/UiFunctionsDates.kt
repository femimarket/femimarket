package market.femi.ui

import io.ktor.client.request.get
import kotlin.time.Clock
import kotlin.time.Instant
import kotlinx.datetime.DateTimeUnit
import kotlinx.datetime.TimeZone
import kotlinx.datetime.isoDayNumber
import kotlinx.datetime.number
import kotlinx.datetime.plus
import kotlinx.datetime.toLocalDateTime

fun UiScope.functionDay(args: List<Any?>): Any? {
    val today = Clock.System.now().toLocalDateTime(TimeZone.currentSystemDefault()).date
    val date =
        Instant.fromEpochMilliseconds(number(args.single()).toLong())
            .toLocalDateTime(TimeZone.currentSystemDefault())
            .date
    return if (date == today) "Today"
    else if (date.plus(1, DateTimeUnit.DAY) == today) "Yesterday" else date.toString()
}

fun UiScope.functionDateText(args: List<Any?>): Any? = millisDate(args.single()).toString()

fun UiScope.functionDayMonth(args: List<Any?>): Any? =
    millisDate(args.single()).let { "${it.day} ${MONTHS[it.month.number - 1]}" }

fun UiScope.functionWeekday(args: List<Any?>): Any? =
    millisDate(args.single()).dayOfWeek.isoDayNumber.toDouble()

fun UiScope.functionYear(args: List<Any?>): Any? = millisDate(args.single()).year.toDouble()

fun UiScope.functionMonth(args: List<Any?>): Any? =
    millisDate(args.single()).month.number.toDouble()

fun UiScope.functionDayOfMonth(args: List<Any?>): Any? = millisDate(args.single()).day.toDouble()
