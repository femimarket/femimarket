package market.femi.ui

import io.ktor.client.request.get
import kotlin.time.Clock
import kotlin.time.Instant
import kotlinx.datetime.LocalDate
import kotlinx.datetime.TimeZone
import kotlinx.datetime.atStartOfDayIn
import kotlinx.datetime.number
import kotlinx.datetime.plus
import kotlinx.datetime.toLocalDateTime

fun UiScope.functionClock(args: List<Any?>): Any? {
    val local =
        Instant.fromEpochMilliseconds(number(args.single()).toLong())
            .toLocalDateTime(TimeZone.currentSystemDefault())
    return "${local.hour.toString().padStart(2, '0')}:${local.minute.toString().padStart(2, '0')}"
}

fun UiScope.functionClockMinutes(args: List<Any?>): Any? {
    val minutes = number(args.single()).toInt()
    val hours = (minutes / MINUTES_PER_HOUR).toString().padStart(2, '0')
    val rest = (minutes % MINUTES_PER_HOUR).toString().padStart(2, '0')
    return "$hours:$rest"
}

fun UiScope.functionNow(): Any? = Clock.System.now().toEpochMilliseconds().toDouble()

fun UiScope.functionToday(): Any? =
    Clock.System.now()
        .toLocalDateTime(TimeZone.currentSystemDefault())
        .date
        .atStartOfDayIn(TimeZone.UTC)
        .toEpochMilliseconds()
        .toDouble()

fun UiScope.functionIsToday(args: List<Any?>): Any? =
    Instant.fromEpochMilliseconds(number(args.single()).toLong())
        .toLocalDateTime(TimeZone.currentSystemDefault())
        .date == Clock.System.now().toLocalDateTime(TimeZone.currentSystemDefault()).date

fun UiScope.functionDateMillis(args: List<Any?>): Any? =
    LocalDate(number(args[0]).toInt(), number(args[1]).toInt(), number(args[2]).toInt())
        .atStartOfDayIn(TimeZone.UTC)
        .toEpochMilliseconds()
        .toDouble()
