package market.femi.ui

import io.github.vinceglb.filekit.FileKit
import io.github.vinceglb.filekit.dialogs.FileKitType
import io.github.vinceglb.filekit.dialogs.openFilePicker
import io.github.vinceglb.filekit.readBytes
import io.ktor.client.request.get
import io.ktor.client.statement.bodyAsText
import io.ktor.http.isSuccess
import io.ktor.client.plugins.auth.authProviders
import io.ktor.client.plugins.auth.providers.BearerAuthProvider
import market.femi.models.UserListIdRef
import market.femi.services.UserService
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.launch
import kotlinx.datetime.DateTimeUnit
import kotlinx.datetime.LocalDate
import kotlinx.datetime.TimeZone
import kotlinx.datetime.atStartOfDayIn
import kotlinx.datetime.isoDayNumber
import kotlinx.datetime.number
import kotlinx.datetime.plus
import kotlinx.datetime.toLocalDateTime
import kotlin.time.Clock
import kotlin.math.roundToInt
import kotlin.time.Instant
import market.femi.AppJson
import market.femi.NAMESPACE_CARE
import market.femi.NAMESPACE_MUSIC
import market.femi.NAMESPACE_TIMESHEET
import market.femi.UiRoute

class UiRow(val ref: Any, val index: Int)

val MONTHS = listOf("Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec")

class UiScope(val run: UiRun, val locals: Map<String, Any?>) {
    fun with(name: String, value: Any?): UiScope = UiScope(run, locals + (name to value))

    fun lookup(name: String): Any? = when {
        locals.containsKey(name) -> locals[name]
        run.values.containsKey(name) -> run.values[name]
        else -> run.state.uiBridge.constant(name)
    }

    fun eval(expr: UiExpr): Any? = when (expr) {
        is UiStr -> expr.value
        is UiTpl -> buildString { for (part in expr.parts) append(text(eval(part))) }
        is UiNum -> expr.value
        is UiBool -> expr.value
        UiNull -> null
        is UiList -> expr.items.map { eval(it) }
        is UiObj -> LinkedHashMap<String, Any?>().also { map -> for ((key, value) in expr.entries) map[key] = eval(value) }
        is UiVar -> lookup(expr.name)
        is UiGet -> get(eval(expr.of), expr.key)
        is UiIndex -> index(eval(expr.of), eval(expr.at))
        is UiCall -> call(expr.name, expr.args.map { eval(it) })
        is UiOp -> when (expr.op) {
            "&&" -> truth(eval(expr.left)) && truth(eval(expr.right))
            "||" -> truth(eval(expr.left)) || truth(eval(expr.right))
            else -> op(expr.op, eval(expr.left), eval(expr.right))
        }
        is UiNot -> !truth(eval(expr.of))
        is UiNeg -> -number(eval(expr.of))
        is UiCond -> if (truth(eval(expr.test))) eval(expr.then) else eval(expr.orElse)
    }

    fun get(of: Any?, key: String): Any? = when (of) {
        is UiRow -> run.state.uiBridge.field(of.ref, key, of.index)
        is Map<*, *> -> if (of.containsKey(key)) of[key] else error("no key named $key")
        null -> error("$key of nothing")
        else -> error("$key of something that is neither a row nor an object")
    }

    fun index(of: Any?, at: Any?): Any? = when (of) {
        is List<*> -> of[number(at).toInt()]
        is Map<*, *> -> get(of, text(at))
        null -> error("an index into nothing")
        else -> {
            val position = number(at).toInt()
            val count = run.state.uiBridge.size(of)
            if (position < 0 || position >= count) error("row $position of $count rows")
            UiRow(of, position)
        }
    }

    fun size(of: Any?): Int = when (of) {
        is List<*> -> of.size
        is String -> of.length
        is Map<*, *> -> of.size
        null -> error("the size of nothing")
        else -> run.state.uiBridge.size(of)
    }

    fun item(of: Any?, position: Int): Any? = when (of) {
        is List<*> -> of[position]
        null -> error("an item of nothing")
        else -> UiRow(of, position)
    }

    fun list(of: Any?): List<Any?> = when (of) {
        is List<*> -> of
        null -> error("a list of nothing")
        else -> error("a list function takes a list, not server rows: read server rows by index with size and []")
    }

    fun map(of: Any?): LinkedHashMap<String, Any?> = when (of) {
        is Map<*, *> -> LinkedHashMap<String, Any?>().also { copy -> for ((key, value) in of) copy[text(key)] = value }
        is UiRow -> LinkedHashMap<String, Any?>().also { copy ->
            for (field in run.state.uiBridge.fields(of.ref)) {
                val value = run.state.uiBridge.field(of.ref, field, of.index)
                copy[field] = if (value is String || value is Boolean || value == null) value else number(value)
            }
        }
        null -> error("an object of nothing")
        else -> error("not an object: $of")
    }

    fun positionOf(of: Any?, wanted: Any?): Int {
        var found = -1
        for (position in 0 until size(of)) {
            if (same(item(of, position), wanted)) {
                found = position
                break
            }
        }
        return found
    }

    fun compare(left: Any?, right: Any?): Int = when {
        left is String || right is String -> text(left).compareTo(text(right))
        else -> number(left).compareTo(number(right))
    }

    fun millisDate(value: Any?): LocalDate = Instant.fromEpochMilliseconds(number(value).toLong()).toLocalDateTime(TimeZone.UTC).date

    fun call(name: String, args: List<Any?>): Any? {
        val zone = TimeZone.currentSystemDefault()
        return when (name) {
            "size", "count" -> size(args.single()).toDouble()
            "empty" -> size(args.single()) == 0
            "find_masked" -> {
                val rows = args[0]
                val field = text(args[1])
                val mask = number(args[2]).toLong()
                val wanted = number(args[3]).toLong()
                var found = -1
                for (position in 0 until size(rows)) {
                    if ((number(get(item(rows, position), field)).toLong() and mask) == wanted) {
                        found = position
                        break
                    }
                }
                if (found == -1) error("no row whose $field masked by $mask is $wanted")
                found.toDouble()
            }
            "find" -> {
                val rows = args[0]
                val field = text(args[1])
                var found = -1
                for (position in 0 until size(rows)) {
                    if (same(get(item(rows, position), field), args[2])) {
                        found = position
                        break
                    }
                }
                found.toDouble()
            }
            "count_where" -> {
                val rows = args[0]
                val field = text(args[1])
                var found = 0
                for (position in 0 until size(rows)) if (same(get(item(rows, position), field), args[2])) found += 1
                found.toDouble()
            }
            "sum" -> {
                val rows = args[0]
                val field = text(args[1])
                var total = 0.0
                for (position in 0 until size(rows)) total += number(get(item(rows, position), field))
                total
            }
            "number" -> when (val value = args.single()) {
                is String -> value.toDoubleOrNull()
                null -> null
                else -> number(value)
            }
            "digits" -> text(args.single()).filter { it.isDigit() }
            "str" -> text(args.single())
            "len" -> text(args.single()).length.toDouble()
            "upper" -> text(args.single()).uppercase()
            "lower" -> text(args.single()).lowercase()
            "trim" -> text(args.single()).trim()
            "blank" -> text(args.single()).isBlank()
            "capitalize" -> text(args.single()).replaceFirstChar { it.uppercase() }
            "contains" -> when (val of = args[0]) {
                is String -> of.contains(text(args[1]))
                null -> error("contains of nothing")
                else -> positionOf(of, args[1]) != -1
            }
            "starts_with" -> text(args[0]).startsWith(text(args[1]))
            "ends_with" -> text(args[0]).endsWith(text(args[1]))
            "replace" -> text(args[0]).replace(text(args[1]), text(args[2]))
            "substr" -> text(args[0]).substring(number(args[1]).toInt(), number(args[2]).toInt())
            "split" -> text(args[0]).split(text(args[1]))
            "join" -> list(args[0]).joinToString(text(args[1])) { text(it) }
            "pad" -> text(args[0]).padStart(number(args[1]).toInt(), '0')
            "words" -> text(args.single()).replace(Regex("([a-z])([A-Z])"), "$1 $2")
            "initials" -> text(args.single()).split(" ").take(2).joinToString("") { it.take(1) }.uppercase()
            "chr" -> number(args.single()).toInt().toChar().toString()
            "append" -> list(args[0]) + listOf(args[1])
            "remove" -> {
                val position = positionOf(args[0], args[1])
                if (position == -1) list(args[0]) else list(args[0]).filterIndexed { index, _ -> index != position }
            }
            "remove_at" -> list(args[0]).filterIndexed { index, _ -> index != number(args[1]).toInt() }
            "set_at" -> list(args[0]).mapIndexed { index, value -> if (index == number(args[1]).toInt()) args[2] else value }
            "first" -> item(args.single(), 0)
            "last" -> item(args.single(), size(args.single()) - 1)
            "slice" -> list(args[0]).subList(number(args[1]).toInt(), number(args[2]).toInt())
            "index_of" -> positionOf(args[0], args[1]).toDouble()
            "sort_by" -> list(args[0]).sortedWith { left, right -> compare(get(left, text(args[1])), get(right, text(args[1]))) }
            "reverse" -> list(args.single()).reversed()
            "obj" -> map(args.single())
            "get" -> get(args[0], text(args[1]))
            "has" -> when (val of = args[0]) {
                is Map<*, *> -> of.containsKey(text(args[1]))
                null -> error("has of nothing")
                else -> error("not an object: $of")
            }
            "put" -> map(args[0]).also { it[text(args[1])] = args[2] }
            "merge" -> map(args[0]).also { it.putAll(map(args[1])) }
            "pick" -> {
                val from = map(args[0])
                LinkedHashMap<String, Any?>().also { picked -> for (key in list(args[1])) picked[text(key)] = get(from, text(key)) }
            }
            "differs" -> {
                size(args[0]) != size(args[1]) || (0 until size(args[0])).any { position ->
                    val left = item(args[0], position)
                    val right = item(args[1], position)
                    if (right is UiRow && left is Map<*, *>) left.size != run.state.uiBridge.fields(right.ref).size || run.state.uiBridge.fields(right.ref).any { field -> run.state.uiBridge.field(right.ref, field, right.index).let { value -> left[field] != if (value is String || value is Boolean || value == null) value else number(value) } }
                    else !same(left, right)
                }
            }
            "keys" -> map(args.single()).keys.toList()
            "shr" -> (number(args[0]).toLong() shr number(args[1]).toInt()).toDouble()
            "shl" -> (number(args[0]).toLong() shl number(args[1]).toInt()).toDouble()
            "masked", "bit_and" -> (number(args[0]).toLong() and number(args[1]).toLong()).toDouble()
            "bit_or" -> (number(args[0]).toLong() or number(args[1]).toLong()).toDouble()
            "bit_xor" -> (number(args[0]).toLong() xor number(args[1]).toLong()).toDouble()
            "max" -> maxOf(number(args[0]), number(args[1]))
            "min" -> minOf(number(args[0]), number(args[1]))
            "abs" -> kotlin.math.abs(number(args.single()))
            "round" -> kotlin.math.round(number(args.single()))
            "floor" -> kotlin.math.floor(number(args.single()))
            "range" -> (number(args[0]).toLong() until number(args[1]).toLong()).map { it.toDouble() }
            "clock" -> {
                val local = Instant.fromEpochMilliseconds(number(args.single()).toLong()).toLocalDateTime(zone)
                "${local.hour.toString().padStart(2, '0')}:${local.minute.toString().padStart(2, '0')}"
            }
            "clock_minutes" -> {
                val minutes = number(args.single()).toInt()
                "${(minutes / 60).toString().padStart(2, '0')}:${(minutes % 60).toString().padStart(2, '0')}"
            }
            "day" -> {
                val today = Clock.System.now().toLocalDateTime(zone).date
                val date = Instant.fromEpochMilliseconds(number(args.single()).toLong()).toLocalDateTime(zone).date
                if (date == today) "Today" else if (date.plus(1, DateTimeUnit.DAY) == today) "Yesterday" else date.toString()
            }
            "is_today" -> Instant.fromEpochMilliseconds(number(args.single()).toLong()).toLocalDateTime(zone).date == Clock.System.now().toLocalDateTime(zone).date
            "now" -> Clock.System.now().toEpochMilliseconds().toDouble()
            "today" -> Clock.System.now().toLocalDateTime(zone).date.atStartOfDayIn(TimeZone.UTC).toEpochMilliseconds().toDouble()
            "date_text" -> millisDate(args.single()).toString()
            "day_month" -> millisDate(args.single()).let { "${it.day} ${MONTHS[it.month.number - 1]}" }
            "weekday" -> millisDate(args.single()).dayOfWeek.isoDayNumber.toDouble()
            "year" -> millisDate(args.single()).year.toDouble()
            "month" -> millisDate(args.single()).month.number.toDouble()
            "day_of_month" -> millisDate(args.single()).day.toDouble()
            "date_millis" -> LocalDate(number(args[0]).toInt(), number(args[1]).toInt(), number(args[2]).toInt()).atStartOfDayIn(TimeZone.UTC).toEpochMilliseconds().toDouble()
            "logged_in" -> when (text(args.single())) {
                NAMESPACE_CARE -> run.state.userListId.size > 0
                NAMESPACE_MUSIC -> run.state.musicUserListId.size > 0
                NAMESPACE_TIMESHEET -> run.state.timesheetUserListId.size > 0
                else -> error("logged_in knows the databases $NAMESPACE_CARE, $NAMESPACE_MUSIC and $NAMESPACE_TIMESHEET, not ${text(args.single())}")
            }
            "fs_url" -> run.state.kv.withFsUrl(text(args.single()))
            "back_count" -> run.state.nav.backStack.size.toDouble()
            "me_type" -> run.state.userListId.userType()
            "api_url" -> run.state.kv.apiUrl
            "scroll_offset" -> run.scroll(text(args.single())).value / run.density.toDouble()
            "scroll_max" -> run.scroll(text(args.single())).maxValue / run.density.toDouble()
            "can_scroll_forward" -> {
                val list = run.lists[text(args.single())]
                list != null && list.canScrollForward
            }
            "visible_keys" -> {
                val list = run.lists[text(args.single())]
                if (list == null) emptyList() else list.layoutInfo.visibleItemsInfo.map { it.key }
            }
            else -> error("no function named $name")
        }
    }

    fun op(op: String, left: Any?, right: Any?): Any? = when (op) {
        "==" -> same(left, right)
        "!=" -> !same(left, right)
        "<" -> number(left) < number(right)
        ">" -> number(left) > number(right)
        "<=" -> number(left) <= number(right)
        ">=" -> number(left) >= number(right)
        "+" -> if (left is String || right is String) text(left) + text(right) else number(left) + number(right)
        "-" -> number(left) - number(right)
        "*" -> number(left) * number(right)
        "/" -> number(left) / number(right)
        "%" -> number(left) % number(right)
        else -> error("no operator $op")
    }

    fun stepsNow(body: List<UiNode>) {
        for (node in body) if (node is UiBlock) when (node.kind) {
            "set" -> run.values[node.literal("name")] = eval(node.required("value"))
            "if" -> if (truth(eval(node.required("when")))) stepsNow(node.body) else for (otherwise in node.blocks("else")) stepsNow(otherwise.body)
            "else" -> {}
            "for" -> {
                val over = eval(node.required("over"))
                val name = node.literal("as")
                for (position in 0 until size(over)) with(name, item(over, position)).stepsNow(node.body)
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
                    run.state.scope.launch { target.animateScrollToItem(index) }
                }
            }
            else -> error("${node.kind} at line ${node.line} cannot run in a block that only sets values")
        }
    }

    suspend fun steps(body: List<UiNode>) {
        for (node in body) if (node is UiBlock) step(node)
    }

    suspend fun step(block: UiBlock) {
        when (block.kind) {
            "set" -> run.values[block.literal("name")] = eval(block.required("value"))
            "call" -> {
                val name = block.literal("name")
                val args = LinkedHashMap<String, Any?>()
                for (node in block.body) if (node is UiAttr && node.name != "name" && node.name != "into" && node.name != "database") args[node.name] = eval(node.expr)
                val result = if (name == "http.text") {
                    val url = text(args["url"])
                    val response = run.state.http.client.get(url)
                    if (!response.status.isSuccess()) error("$url answered ${response.status}")
                    response.bodyAsText()
                } else {
                    run.state.uiBridge.call(name, if (block.attr("database") == null) run.namespace else text(eval(block.required("database"))), args)
                }
                val into = block.attr("into")
                if (into != null) run.values[text(eval(into))] = result
            }
            "navigate" -> navigate(block)
            "back" -> run.state.nav.goBack()
            "open_uri" -> run.uriHandler.openUri(text(eval(block.required("url"))))
            "pick_file" -> {
                val kind = block.literal("type")
                if (kind != "image") error("pick_file knows only images, not $kind")
                val file = FileKit.openFilePicker(type = FileKitType.Image)
                run.values[block.literal("into")] = if (file == null) null else file.readBytes()
            }
            "login" -> {
                val password = block.attr("password")
                if (block.attr("database") != null && text(eval(block.required("database"))) == NAMESPACE_TIMESHEET) {
                    if (password == null) {
                        run.state.timesheetUserListId = if (run.state.kv.timesheetPassword.isEmpty()) UserListIdRef(ByteArray(0)) else run.state.user.listId(namespace = NAMESPACE_TIMESHEET, password = run.state.kv.timesheetPassword, ops = UserService.ListId.OPS_PASSWORD_EQ)
                        run.attach(NAMESPACE_TIMESHEET, run.state.timesheetUserListId)
                    } else {
                        run.state.kv.timesheetPassword = text(eval(password))
                        run.state.http.client.authProviders.filterIsInstance<BearerAuthProvider>().forEach { it.clearToken() }
                        run.state.timesheetUserListId = run.state.user.listId(namespace = NAMESPACE_TIMESHEET, password = run.state.kv.timesheetPassword, ops = UserService.ListId.OPS_PASSWORD_EQ)
                        if (run.state.timesheetUserListId.size == 0) error("no user with this password")
                    }
                } else if (block.attr("database") != null && text(eval(block.required("database"))) != NAMESPACE_CARE) {
                    error("login knows the databases $NAMESPACE_CARE and $NAMESPACE_TIMESHEET, not ${text(eval(block.required("database")))}")
                } else if (password != null) {
                    run.state.kv.password = text(eval(password))
                    run.state.http.client.authProviders.filterIsInstance<BearerAuthProvider>().forEach { it.clearToken() }
                    run.state.userListId = run.state.user.listId(namespace = run.namespace, password = run.state.kv.password, ops = UserService.ListId.OPS_PASSWORD_EQ)
                    if (run.state.userListId.size == 0) error("no user with this password")
                } else {
                    run.state.userListId = if (run.state.kv.password.isEmpty()) UserListIdRef(ByteArray(0)) else run.state.user.listId(namespace = run.namespace, password = run.state.kv.password, ops = UserService.ListId.OPS_PASSWORD_EQ)
                    run.attach(NAMESPACE_CARE, run.state.userListId)
                }
            }
            "logout" -> {
                when (text(eval(block.required("database")))) {
                    NAMESPACE_CARE -> {
                        run.state.kv.username = ""
                        run.state.kv.password = ""
                        run.state.userListId = UserListIdRef(ByteArray(0))
                    }
                    NAMESPACE_MUSIC -> {
                        run.state.kv.musicPassword = ""
                        run.state.musicUserListId = UserListIdRef(ByteArray(0))
                    }
                    NAMESPACE_TIMESHEET -> {
                        run.state.kv.timesheetPassword = ""
                        run.state.timesheetUserListId = UserListIdRef(ByteArray(0))
                    }
                    else -> error("logout knows the databases $NAMESPACE_CARE, $NAMESPACE_MUSIC and $NAMESPACE_TIMESHEET, not ${text(eval(block.required("database")))}")
                }
                run.state.http.client.authProviders.filterIsInstance<BearerAuthProvider>().forEach { it.clearToken() }
            }
            "scroll_to" -> {
                val list = block.attr("list")
                if (list == null) run.scroll(block.literal("scroll")).scrollTo((number(eval(block.required("offset"))) * run.density).roundToInt()) else run.list(text(eval(list))).animateScrollToItem(number(eval(block.required("index"))).toInt())
            }
            "snackbar" -> {
                val message = text(eval(block.required("text")))
                run.state.scope.launch { run.snackbar.showSnackbar(message) }
            }
            "if" -> if (truth(eval(block.required("when")))) steps(block.body) else for (otherwise in block.blocks("else")) steps(otherwise.body)
            "else" -> {}
            "for" -> {
                val over = eval(block.required("over"))
                val name = block.literal("as")
                if (block.attr("parallel") != null && truth(eval(block.required("parallel")))) {
                    coroutineScope { for (position in 0 until size(over)) launch { with(name, item(over, position)).steps(block.body) } }
                } else {
                    for (position in 0 until size(over)) with(name, item(over, position)).steps(block.body)
                }
            }
            else -> error("no step named ${block.kind} at line ${block.line}")
        }
    }

    fun navigate(block: UiBlock) {
        val b = block.attr("b")
        val route = UiRoute(block.literal("screen"), long(block, "a"), if (b == null) "" else text(eval(b)))
        val replace = block.attr("replace")
        if (replace != null && truth(eval(replace))) run.state.nav.backStack[run.state.nav.backStack.lastIndex] = route else run.state.nav.navigateTo(route)
    }

    fun long(block: UiBlock, name: String): Long {
        val expr = block.attr(name)
        return if (expr == null) 0L else number(eval(expr)).toLong()
    }

    fun setOnly(body: List<UiNode>): Boolean = body.all { it is UiAttr || (it is UiBlock && (it.kind == "set" || it.kind == "scroll_to" || ((it.kind == "if" || it.kind == "else" || it.kind == "for") && setOnly(it.body)))) }

    fun instance(nodes: List<UiNode>): List<UiNode> = buildList {
        for (node in nodes) {
            if (node !is UiBlock) continue
            when {
                node.kind == "load" || node.kind == "effect" || node.kind == "measure" || node.kind.startsWith("on_") -> {}
                node.kind == "arg" -> add(UiBlock("arg", node.labels, listOf(UiAttr("value", literal(run.values[node.label]), node.line)), node.line))
                node.kind == "state" -> run.values[node.label].let { value -> if (value == null || value is String || value is Boolean || value is Number || value is ULong || value is UInt || value is UShort || value is UByte) add(UiBlock("state", node.labels, listOf(UiAttr("value", literal(value), node.line)), node.line)) }
                node.kind == "if" -> if (truth(eval(node.required("when")))) addAll(instance(node.body.filterNot { it is UiBlock && it.kind == "else" })) else for (otherwise in node.blocks("else")) addAll(instance(otherwise.body))
                node.kind == "for" -> {
                    val over = eval(node.required("over"))
                    val name = node.literal("as")
                    for (position in 0 until size(over)) addAll(with(name, item(over, position)).instance(node.body))
                }
                else -> add(
                    UiBlock(
                        node.kind,
                        node.labels,
                        buildList {
                            for (child in node.body) if (child is UiAttr && child.name != "when") add(UiAttr(child.name, literal(eval(child.expr)), child.line))
                            val box = run.boxes[node.line]
                            when (node.kind) {
                                "swipe_row" -> addAll(with("start_to_end", false).instance(node.body))
                                "constraints" -> addAll(with("max_width", if (box == null) 0.0 else box.first).with("max_height", if (box == null) 0.0 else box.second).instance(node.body))
                                else -> addAll(instance(node.body))
                            }
                        },
                        node.line,
                    ),
                )
            }
        }
    }

    fun literal(value: Any?): UiExpr = when (value) {
        null -> UiNull
        is String -> UiStr(value)
        is Boolean -> UiBool(value)
        is Double -> UiNum(value)
        is List<*> -> UiList(value.map { literal(it) })
        is Map<*, *> -> UiObj(value.entries.map { (key, item) -> text(key) to literal(item) })
        is UiRow -> UiObj(run.state.uiBridge.fields(value.ref).map { field -> field to literal(run.state.uiBridge.field(value.ref, field, value.index)) })
        is Number, is ULong, is UInt, is UShort, is UByte -> UiNum(number(value))
        is ByteArray -> UiStr("${value.size} bytes")
        else -> UiNull
    }
}

fun number(value: Any?): Double = when (value) {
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

fun text(value: Any?): String = when (value) {
    is String -> value
    is ByteArray -> value.decodeToString()
    is Double -> if (value % 1.0 == 0.0 && kotlin.math.abs(value) < 9007199254740992.0) value.toLong().toString() else value.toString()
    is Boolean -> if (value) "true" else "false"
    is Number, is ULong, is UInt, is UShort, is UByte -> text(number(value))
    null -> error("nothing where text was needed")
    else -> error("not text: $value")
}

fun truth(value: Any?): Boolean = when (value) {
    is Boolean -> value
    null -> error("nothing where true or false was needed")
    else -> error("not true or false: $value")
}

fun same(left: Any?, right: Any?): Boolean = when {
    left == null || right == null -> left == null && right == null
    left is String && right is String -> left == right
    left is Boolean && right is Boolean -> left == right
    left is String || right is String || left is Boolean || right is Boolean -> false
    left is Map<*, *> || right is Map<*, *> || left is List<*> || right is List<*> -> left == right
    else -> number(left) == number(right)
}
