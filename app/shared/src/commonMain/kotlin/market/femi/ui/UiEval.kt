package market.femi.ui

import io.ktor.client.request.get
import kotlin.math.roundToInt
import kotlinx.coroutines.launch
import kotlinx.datetime.number
import kotlinx.datetime.plus

const val MINUTES_PER_HOUR = 60
const val HEX_COLOR_LENGTH = 7
const val HEX_RADIX = 16
const val BYTE_MASK = 0xFFL
const val BITS_PER_BYTE = 8
const val MAX_EXACT_DOUBLE = 9007199254740992.0
const val CORNER_COUNT = 4

val STEP_OWN_ATTRIBUTES = setOf("name", "into", "header_into", "status_into", "as", "update")

val HTTP_OWN_ARGUMENTS = setOf("url", "basic", "header", "headers", "password", "or", "error_into")

val MONTHS =
    listOf("Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec")

val FUNCTIONS: Map<String, UiScope.(List<Any?>) -> Any?> =
    mapOf(
        "size" to { args -> functionSize(args) },
        "count" to { args -> functionSize(args) },
        "empty" to { args -> functionEmpty(args) },
        "find_masked" to { args -> functionFindMasked(args) },
        "find" to { args -> functionFind(args) },
        "count_where" to { args -> functionCountWhere(args) },
        "sum" to { args -> functionSum(args) },
        "number" to { args -> functionNumber(args) },
        "digits" to { args -> functionDigits(args) },
        "str" to { args -> functionStr(args) },
        "len" to { args -> functionLen(args) },
        "upper" to { args -> functionUpper(args) },
        "lower" to { args -> functionLower(args) },
        "trim" to { args -> functionTrim(args) },
        "url_encode" to { args -> functionUrlEncode(args) },
        "blank" to { args -> functionBlank(args) },
        "capitalize" to { args -> functionCapitalize(args) },
        "contains" to { args -> functionContains(args) },
        "starts_with" to { args -> functionStartsWith(args) },
        "ends_with" to { args -> functionEndsWith(args) },
        "replace" to { args -> functionReplace(args) },
        "substr" to { args -> functionSubstr(args) },
        "bytes_len" to { args -> functionBytesLen(args) },
        "base64" to { args -> functionBase64(args) },
        "from_base64" to { args -> functionFromBase64(args) },
        "record" to { args -> functionRecord(args) },
        "bytes_number" to { args -> functionBytesNumber(args) },
        "bytes_text" to { args -> functionBytesText(args) },
        "bytes_new" to { args -> functionBytesNew(args) },
        "bytes_put_number" to { args -> functionBytesPutNumber(args) },
        "bytes_put_text" to { args -> functionBytesPutText(args) },
        "split" to { args -> functionSplit(args) },
        "join" to { args -> functionJoin(args) },
        "pad" to { args -> functionPad(args) },
        "words" to { args -> functionWords(args) },
        "initials" to { args -> functionInitials(args) },
        "chr" to { args -> functionChr(args) },
        "append" to { args -> functionAppend(args) },
        "remove" to { args -> functionRemove(args) },
        "remove_at" to { args -> functionRemoveAt(args) },
        "set_at" to { args -> functionSetAt(args) },
        "first" to { args -> functionFirst(args) },
        "last" to { args -> functionLast(args) },
        "slice" to { args -> functionSlice(args) },
        "index_of" to { args -> functionIndexOf(args) },
        "sort_by" to { args -> functionSortBy(args) },
        "reverse" to { args -> functionReverse(args) },
        "obj" to { args -> functionObj(args) },
        "get" to { args -> functionGet(args) },
        "has" to { args -> functionHas(args) },
        "put" to { args -> functionPut(args) },
        "merge" to { args -> functionMerge(args) },
        "pick" to { args -> functionPick(args) },
        "differs" to { args -> functionDiffers(args) },
        "keys" to { args -> functionKeys(args) },
        "shr" to { args -> functionShr(args) },
        "shl" to { args -> functionShl(args) },
        "masked" to { args -> functionMasked(args) },
        "bit_and" to { args -> functionMasked(args) },
        "bit_or" to { args -> functionBitOr(args) },
        "bit_xor" to { args -> functionBitXor(args) },
        "max" to { args -> functionMax(args) },
        "min" to { args -> functionMin(args) },
        "abs" to { args -> functionAbs(args) },
        "round" to { args -> functionRound(args) },
        "floor" to { args -> functionFloor(args) },
        "range" to { args -> functionRange(args) },
        "clock" to { args -> functionClock(args) },
        "clock_minutes" to { args -> functionClockMinutes(args) },
        "day" to { args -> functionDay(args) },
        "is_today" to { args -> functionIsToday(args) },
        "now" to { _ -> functionNow() },
        "today" to { _ -> functionToday() },
        "date_text" to { args -> functionDateText(args) },
        "day_month" to { args -> functionDayMonth(args) },
        "weekday" to { args -> functionWeekday(args) },
        "year" to { args -> functionYear(args) },
        "month" to { args -> functionMonth(args) },
        "day_of_month" to { args -> functionDayOfMonth(args) },
        "date_millis" to { args -> functionDateMillis(args) },
        "back_count" to { _ -> functionBackCount() },
        "api_url" to { _ -> functionApiUrl() },
        // WindowSizeClass.isWidthAtLeastBreakpoint and its breakpoint, FloatingToolbarDefaults' two sizes in dp: the
        // libraries' own values under their own names.
        "is_width_at_least_breakpoint" to { args -> (run.state.windowSizeClass ?: error("no window yet")).isWidthAtLeastBreakpoint(number(args[0]).toInt()) },
        "width_dp_expanded_lower_bound" to { _ -> androidx.window.core.layout.WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.toDouble() },
        "floating_toolbar_screen_offset" to { _ -> androidx.compose.material3.FloatingToolbarDefaults.ScreenOffset.value.toDouble() },
        "floating_toolbar_container_size" to { _ -> androidx.compose.material3.FloatingToolbarDefaults.ContainerSize.value.toDouble() },
        "uuid" to { _ -> functionUuid() },
        "online" to { _ -> deviceOnline() },
        "bytes_join" to { args -> functionBytesJoin(args) },
        "bytes_slice" to { args -> functionBytesSlice(args) },
        "rows_put" to { args -> functionRowsPut(args) },
        "rows_without" to { args -> functionRowsWithout(args) },
        // kept(key): the text saved on this device under that key, "" when none (the settings store, one read).
        "kept" to { args -> run.state.kv.getStringOrNull(text(args.single())) ?: "" },
        "audio_playing" to { _ -> functionAudioPlaying() },
        "audio_position" to { _ -> functionAudioPosition() },
        "audio_duration" to { _ -> functionAudioDuration() },
        "audio_failed" to { _ -> functionAudioFailed() },
        "scroll_offset" to { args -> functionScrollOffset(args) },
        "scroll_max" to { args -> functionScrollMax(args) },
        "can_scroll_forward" to { args -> functionCanScrollForward(args) },
        "visible_keys" to { args -> functionVisibleKeys(args) },
    )

val STEPS: Map<String, suspend UiScope.(UiBlock) -> Unit> =
    mapOf(
        "set" to { block -> stepSet(block) },
        "call" to { block -> stepCall(block) },
        "navigate" to { block -> stepNavigate(block) },
        "back" to { _ -> stepBack() },
        "reopen" to { _ -> stepReopen() },
        "open_uri" to { block -> stepOpenUri(block) },
        "pick_file" to { block -> stepPickFile(block) },
        "scroll_to" to { block -> stepScrollTo(block) },
        "snackbar" to { block -> stepSnackbar(block) },
        "wait" to { block -> stepWait(block) },
        "launch" to { block -> stepLaunch(block) },
        "while" to { block -> stepWhile(block) },
        "run" to { block -> stepRun(block) },
        "if" to { block -> stepIf(block) },
        "else" to { _ -> },
        "for" to { block -> stepFor(block) },
    )

class UiScope(val run: UiRun, val locals: Map<String, Any?>) {
    // The plain values of the compiled body this scope runs, or null outside one.
    var plain: UiPlain? = null

    fun with(name: String, value: Any?): UiScope = UiScope(run, locals + (name to value))

    fun lookup(name: String): Any? =
        when {
            locals.containsKey(name) -> locals[name]
            run.values.containsKey(name) -> run.values[name]
            else -> error("no value named $name")
        }

    fun eval(expr: UiExpr): Any? = run.compiled(expr)(this)

    fun call(name: String, args: List<Any?>): Any? {
        val function = FUNCTIONS[name] ?: error("no function named $name")
        return function(args)
    }

    fun op(op: String, left: Any?, right: Any?): Any? {
        val operator = OPERATORS[op] ?: error("no operator $op")
        return operator(left, right)
    }

    fun stepsNow(body: List<UiNode>) {
        val compiled = run.compiledSteps(body)
        if (compiled != null) return runPlain(compiled)
        for (node in body) if (node is UiBlock)
            when (node.kind) {
                "set" -> run.values[node.literal("name")] = eval(node.required("value"))
                "if" ->
                    if (truth(eval(node.required("when")))) stepsNow(node.body)
                    else for (otherwise in node.blocks("else")) stepsNow(otherwise.body)
                "else" -> {}
                "for" -> {
                    val over = eval(node.required("over"))
                    val name = node.literal("as")
                    for (position in 0 until size(over)) with(name, item(over, position))
                        .stepsNow(node.body)
                }
                "scroll_to" -> {
                    val list = node.attr("list")
                    if (list == null) {
                        val target = run.scroll(node.literal("scroll"))
                        val px = (number(eval(node.required("offset"))) * run.density).roundToInt()
                        run.state.scope.launch { target.scrollTo(px) }
                    } else {
                        val target = run.list(text(eval(list)))
                        val index = number(eval(node.required("index"))).toInt()
                        run.frameScope.launch { target.animateScrollToItem(index) }
                    }
                }
                else ->
                    error(
                        "${node.kind} at line ${node.line} cannot run in a block that only sets values",
                    )
            }
    }

    suspend fun steps(body: List<UiNode>) {
        val compiled = run.compiledSteps(body)
        if (compiled != null) return runPlain(compiled)
        for (node in body) if (node is UiBlock) step(node)
    }

    suspend fun step(block: UiBlock) {
        val handle = STEPS[block.kind] ?: error("no step named ${block.kind} at line ${block.line}")
        handle(block)
    }
}

fun number(value: Any?): Double =
    when (value) {
        is Double -> value
        is Float -> value.toDouble()
        is Long -> value.toDouble()
        is Int -> value.toDouble()
        is Short -> value.toDouble()
        is Byte -> value.toDouble()
        is ULong -> value.toDouble()
        is UInt -> value.toDouble()
        is UShort -> value.toDouble()
        is UByte -> value.toDouble()
        null -> error("nothing where a number was needed")
        else -> error("not a number: $value")
    }

fun text(value: Any?): String =
    when (value) {
        is String -> value
        is ByteArray -> value.decodeToString()
        is Double ->
            if (value % 1.0 == 0.0 && kotlin.math.abs(value) < MAX_EXACT_DOUBLE)
                value.toLong().toString()
            else value.toString()
        is Boolean -> if (value) "true" else "false"
        is Number,
        is ULong,
        is UInt,
        is UShort,
        is UByte -> text(number(value))
        null -> error("nothing where text was needed")
        else -> error("not text: $value")
    }

fun truth(value: Any?): Boolean =
    when (value) {
        is Boolean -> value
        null -> error("nothing where true or false was needed")
        else -> error("not true or false: $value")
    }

fun same(left: Any?, right: Any?): Boolean =
    when {
        left is Double && right is Double -> left == right
        left == null || right == null -> left == null && right == null
        isWord(left) || isWord(right) -> left == right
        isCollection(left) || isCollection(right) -> left == right
        else -> number(left) == number(right)
    }

fun isWord(value: Any?): Boolean = value is String || value is Boolean

fun isCollection(value: Any?): Boolean = value is Map<*, *> || value is List<*>
