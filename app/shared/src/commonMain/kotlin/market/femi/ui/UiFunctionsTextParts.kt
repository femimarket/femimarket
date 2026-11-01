package market.femi.ui

import io.ktor.client.request.get
import kotlinx.datetime.number
import kotlinx.datetime.plus

fun UiScope.functionSplit(args: List<Any?>): Any? = text(args[0]).split(text(args[1]))

fun UiScope.functionJoin(args: List<Any?>): Any? =
    list(args[0]).joinToString(text(args[1])) { text(it) }

fun UiScope.functionPad(args: List<Any?>): Any? =
    text(args[0]).padStart(number(args[1]).toInt(), '0')

fun UiScope.functionWords(args: List<Any?>): Any? =
    text(args.single()).replace(Regex("([a-z])([A-Z])"), "$1 $2")

fun UiScope.functionInitials(args: List<Any?>): Any? =
    text(args.single()).split(" ").take(2).joinToString("") { it.take(1) }.uppercase()

fun UiScope.functionChr(args: List<Any?>): Any? = number(args.single()).toInt().toChar().toString()
