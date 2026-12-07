package market.femi.ui

import ai.koog.agents.core.agent.AIAgent
import ai.koog.agents.core.agent.config.AIAgentConfig
import ai.koog.agents.core.tools.Tool
import ai.koog.agents.core.tools.ToolDescriptor
import ai.koog.agents.core.tools.ToolParameterDescriptor
import ai.koog.agents.core.tools.ToolParameterType
import ai.koog.agents.core.tools.ToolRegistry
import ai.koog.http.client.KoogHttpClient
import ai.koog.http.client.ktor.KtorKoogHttpClient
import ai.koog.prompt.dsl.prompt
import ai.koog.prompt.executor.clients.anthropic.AnthropicCacheControl
import ai.koog.prompt.executor.clients.anthropic.AnthropicClientSettings
import ai.koog.prompt.executor.clients.anthropic.AnthropicLLMClient
import ai.koog.prompt.executor.clients.LLMClient
import ai.koog.prompt.executor.clients.google.GoogleClientSettings
import ai.koog.prompt.executor.clients.google.GoogleLLMClient
import ai.koog.prompt.executor.clients.openai.OpenAIClientSettings
import ai.koog.prompt.executor.clients.openai.OpenAILLMClient
import ai.koog.prompt.executor.llms.MultiLLMPromptExecutor
import ai.koog.prompt.llm.LLMCapability
import ai.koog.prompt.llm.LLMProvider
import ai.koog.prompt.llm.LLModel
import ai.koog.serialization.JSONSerializer
import ai.koog.serialization.typeToken
import io.ktor.client.request.forms.MultiPartFormDataContent
import io.ktor.client.request.forms.formData
import io.ktor.client.request.post
import io.ktor.client.statement.bodyAsText
import io.ktor.http.Headers
import io.ktor.http.HttpHeaders
import io.ktor.http.isSuccess
import ai.koog.agents.chatMemory.feature.ChatHistoryProvider
import ai.koog.agents.core.agent.entity.AIAgentGraphStrategy
import ai.koog.agents.core.agent.singleRunStrategy
import ai.koog.agents.core.dsl.builder.node
import ai.koog.agents.core.dsl.builder.strategy
import ai.koog.agents.core.dsl.extension.nodeExecuteTools
import ai.koog.agents.core.dsl.extension.nodeLLMRequestStreaming
import ai.koog.agents.core.dsl.extension.nodeLLMSendToolResultsStreaming
import ai.koog.agents.core.dsl.extension.onTextMessage
import ai.koog.agents.core.dsl.extension.onToolCalls
import ai.koog.prompt.streaming.StreamFrame
import ai.koog.prompt.streaming.toMessageResponse
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.toList
import ai.koog.agents.chatMemory.feature.ChatMemory
import ai.koog.agents.features.eventHandler.feature.EventHandler
import ai.koog.prompt.executor.clients.retry.RetryConfig
import ai.koog.prompt.executor.clients.retry.RetryingLLMClient
import ai.koog.prompt.message.CacheControl
import ai.koog.prompt.message.Message
import ai.koog.prompt.message.MessagePart
import ai.koog.prompt.message.RequestMetaInfo
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonNull
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.doubleOrNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.int
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put
import kotlinx.serialization.modules.SerializersModule
import kotlinx.serialization.modules.polymorphic
import kotlinx.serialization.modules.subclass

// The reader's side of an AI that works a page. Nothing here says what the AI is for: the page's HCL holds the model,
// the words the model is told, the tools and what each tool runs. The reader gives the page three abilities of its
// own (page.look, page.run, page.fire, reader.grammar) and Koog's parts as calls under Koog's own names (koog.agent.run,
// koog.chat_history_provider.load).

// An expression as the HCL text it was written as.
fun aiHclExpr(expr: UiExpr): String =
    when (expr) {
        is UiStr -> "\"" + expr.value.replace("\\", "\\\\").replace("\"", "\\\"").replace("\n", "\\n").replace("\${", "\$\${") + "\""
        is UiTpl -> "\"" + expr.parts.joinToString("") { part -> if (part is UiStr) part.value.replace("\\", "\\\\").replace("\"", "\\\"").replace("\n", "\\n") else "\${" + aiHclExpr(part) + "}" } + "\""
        is UiNum -> text(expr.value)
        is UiBool -> if (expr.value) "true" else "false"
        UiNull -> "null"
        is UiList -> "[" + expr.items.joinToString(", ") { aiHclExpr(it) } + "]"
        is UiObj -> "{ " + expr.entries.joinToString(", ") { (key, value) -> "$key = ${aiHclExpr(value)}" } + " }"
        is UiVar -> expr.name
        is UiGet -> aiHclExpr(expr.of) + "." + expr.key
        is UiIndex -> aiHclExpr(expr.of) + "[" + aiHclExpr(expr.at) + "]"
        is UiCall -> expr.name + "(" + expr.args.joinToString(", ") { aiHclExpr(it) } + ")"
        is UiOp -> "(" + aiHclExpr(expr.left) + " " + expr.op + " " + aiHclExpr(expr.right) + ")"
        is UiNot -> "!" + aiHclExpr(expr.of)
        is UiNeg -> "-" + aiHclExpr(expr.of)
        is UiCond -> "(" + aiHclExpr(expr.test) + " ? " + aiHclExpr(expr.then) + " : " + aiHclExpr(expr.orElse) + ")"
    }

// A block's body as the HCL text it was written as, one node a line.
fun aiHclBody(body: List<UiNode>, indent: String): String =
    body.joinToString("\n") { node ->
        when (node) {
            is UiAttr -> indent + node.name + " = " + aiHclExpr(node.expr)
            is UiBlock -> indent + node.kind + node.labels.joinToString("") { " \"$it\"" } + " {\n" + aiHclBody(node.body, "$indent  ") + "\n$indent}"
        }
    }

// A value as short HCL text: rows the server sent as their count and record, anything else as it would be written.
fun UiScope.aiValue(value: Any?): String =
    if (value is UiRows) "${size(value)} rows of record ${value.record.name}" else aiHclExpr(literal(value))

// What is on screen under `nodes`, for the model: each part that shows words or runs steps. A control's events are
// named with the line their block starts at, and page.look "line N" gives that block in full. An `if` is followed the
// way it reads now. A `for` shows its first three items and says how many more there are; the lines of its controls'
// events are given for the first item only (`brief` for the others), since they are the same for every item. A
// value too long to show is given by its start and its length, never cut without saying so. A part that is closed (`open`, `visible` or `expanded` false) is named and not gone into.
fun UiScope.aiSeen(nodes: List<UiNode>, indent: String, out: StringBuilder, brief: Boolean) {
    for (node in nodes) {
        if (out.length > 24_000) return
        if (node !is UiBlock || node.kind.startsWith("on_") || node.kind == "else" || node.kind in setOf("state", "record", "steps", "load", "effect")) continue
        if (node.kind == "if") {
            val shown = try { truth(eval(node.required("when"))) } catch (e: RuntimeException) { false }
            if (shown) aiSeen(node.body, indent, out, brief) else for (otherwise in node.blocks("else")) aiSeen(otherwise.body, indent, out, brief)
            continue
        }
        if (node.kind == "for") {
            val over = try { eval(node.required("over")).also { size(it) } } catch (e: RuntimeException) { null }
            val count = if (over == null) 0 else size(over)
            val name = node.literal("as")
            out.append(indent).append("for ").append(name).append(" in ").append(aiHclExpr(node.required("over"))).append(": ").append(count).append(" items\n")
            for (position in 0 until minOf(count, 3)) {
                val shown = aiValue(item(over, position))
                out.append(indent).append("  ").append(name).append(" = ")
                if (shown.length > 160) out.append(shown, 0, 100).append("… (").append(shown.length).append(" characters)") else out.append(shown)
                out.append("\n")
                with(name, item(over, position)).aiSeen(node.body, "$indent    ", out, brief || position > 0)
            }
            if (count > 3) out.append(indent).append("  and ").append(count - 3).append(" more items drawn the same way\n")
            continue
        }
        if (!PARTS.containsKey(node.kind) && !SLOTS.contains(node.kind)) continue
        val closed = listOf("open", "visible", "expanded").any { name ->
            val shown = node.attr(name)
            shown != null && try { !truth(eval(shown)) } catch (e: RuntimeException) { false }
        }
        val events = node.body.filter { it is UiBlock && it.kind.startsWith("on_") }
        val words = listOf("text", "label", "title", "description", "placeholder", "value", "content").firstNotNullOfOrNull { name ->
            val said = node.attr(name)
            if (said == null) null else try { name + " " + aiValue(eval(said)).take(90) } catch (e: RuntimeException) { null }
        }
        if (closed || events.isNotEmpty() || node.kind == "text" || node.kind == "markdown" || node.kind == "text_field") {
            out.append(indent).append(node.kind)
            if (words != null) out.append(" ").append(words)
            if (closed) out.append(" (closed)")
            for (event in events)
                if (brief) out.append(" ").append((event as UiBlock).kind)
                else out.append(" ").append((event as UiBlock).kind).append(" (line ").append(event.line).append(")")
            out.append("\n")
        }
        if (!closed) aiSeen(node.body, if (events.isNotEmpty()) "$indent  " else indent, out, brief)
    }
}

// page.look: the open page as the reader holds it. With no detail: every state and its value (a long one by its start
// and its length), the records with their layout, the names of the steps blocks, and what is on screen. "state NAME":
// that state in full. "steps NAME": that steps block as HCL. "line N": the block that starts at that line, as HCL.
fun UiScope.aiLook(detail: String): String {
    val screen = run.tree ?: return "no page is open"
    if (detail.startsWith("state ")) {
        val name = detail.removePrefix("state ").trim()
        return if (run.values.containsKey(name)) name + " = " + aiValue(run.values[name]).take(30_000) else "there is no state named $name"
    }
    if (detail.startsWith("line ")) {
        val wanted = detail.removePrefix("line ").trim().toIntOrNull() ?: return "line takes a number, as page.look gives one beside an event"
        val open = ArrayList<UiNode>(screen.body)
        while (open.isNotEmpty()) {
            val node = open.removeAt(open.size - 1)
            if (node is UiBlock) {
                if (node.line == wanted) {
                    val whole = node.kind + node.labels.joinToString("") { " \"$it\"" } + " {\n" + aiHclBody(node.body, "  ") + "\n}"
                    return if (whole.length > 30_000) whole.take(30_000) + "\n… cut at 30000 of " + whole.length + " characters" else whole
                }
                open.addAll(node.body)
            }
        }
        return "no block starts at line $wanted"
    }
    if (detail.startsWith("steps ")) {
        val name = detail.removePrefix("steps ").trim()
        val found = screen.blocks("steps").firstOrNull { it.label == name } ?: return "there are no steps named $name"
        return "steps \"$name\" {\n" + aiHclBody(found.body, "  ").take(30_000) + "\n}"
    }
    val out = StringBuilder()
    out.append("page ").append(run.name).append("\nstate:\n")
    for (name in run.values.names().sorted()) {
        val shown = aiValue(run.values[name])
        out.append("  ").append(name).append(" = ")
        if (shown.length > 160) out.append(shown, 0, 100).append("… (").append(shown.length).append(" characters: look \"state ").append(name).append("\" gives all)") else out.append(shown)
        out.append("\n")
    }
    // A value that failed while another open page was drawn is in that page's own `error` (UiPart.kt): each one
    // that holds something is said here, so the model that made the page learns of it.
    for ((route, open) in run.state.nav.runs) if (open !== run) {
        val failed = open.values["error"]
        if (failed is String && failed != "") out.append("page ").append(open.name).append(": error = ").append(failed).append("\n")
    }
    out.append("records, each field with the byte it starts at and its length:\n")
    for (record in run.records.values) out.append("  ").append(record.name).append(" (").append(record.size).append(" bytes): ").append(record.fields.entries.sortedBy { it.value.at }.joinToString(", ") { it.key + " " + (if (it.value.text) "text" else if (it.value.uuid) "uuid" else "number") + " at " + it.value.at + " length " + it.value.size }).append("\n")
    out.append("steps: ").append(screen.blocks("steps").joinToString(", ") { it.label }).append("\n")
    out.append("on screen:\n")
    aiSeen(screen.body, "  ", out, false)
    if (out.length > 24_000) out.append("… the rest of the screen is left out: this is cut at 24000 characters\n")
    return out.toString()
}

// page.run: HCL run on the open page. The converter inside the app turns the text into the tree (hclToAst), with no
// server, so a text that does not parse comes back with the line and the parser's own words. Then, in the order
// written: a `state` block makes a state that is not there yet, and step blocks run. A part is refused: what a page
// shows is changed in the page's own file. The answer names the states that changed, so the model sees what its HCL did.
suspend fun UiScope.aiRun(hcl: String): String {
    val tree = try {
        hclToAst(hcl)
    } catch (e: kotlinx.coroutines.CancellationException) {
        throw e
    } catch (e: RuntimeException) {
        return "error: " + e.message
    }
    val nodes = try { uiBody(AppJson.parseToJsonElement(tree)) } catch (e: IllegalStateException) { return "error: ${e.message}" } catch (e: IllegalArgumentException) { return "error: ${e.message}" }
    val before = run.values.names().associateWith { aiValue(run.values[it]) }
    try {
        for (node in nodes) {
            if (node !is UiBlock) return "error: line ${node.line}: an attribute has no block around it"
            if (node.kind == "state") {
                if (!run.values.containsKey(node.label)) run.values[node.label] = eval(node.required("value"))
            } else if (STEPS.containsKey(node.kind)) step(node)
            else if (PARTS.containsKey(node.kind)) return "error: line ${node.line}: ${node.kind} is a part, and run takes steps only: what the page shows is changed by editing the page's file"
            else return "error: line ${node.line}: there is no step and no part named ${node.kind}"
        }
    } catch (e: kotlinx.coroutines.CancellationException) {
        throw e
    } catch (e: RuntimeException) {
        return "error: ${e.message}"
    } catch (e: kotlinx.io.IOException) {
        return "error: ${e.message}"
    }
    run.keep()
    val changed = run.values.names().sorted().filter { before[it] != aiValue(run.values[it]) }
    return "ok" +
        (if (changed.isEmpty()) "; no state changed" else "; changed: " + changed.joinToString("; ") { it + " = " + aiValue(run.values[it]).take(160) })
}

// page.fire: an event of a control, run as a finger, a keyboard or a drag runs it. `line` is the line the event's
// block starts at, as page.look gives it beside the control. `event`, when given, is another event of that same
// control (on_drag_start beside on_drag, say), and a control that has none of that name answers "". The control is
// found the way page.look goes over the page (aiSeen): an `if` is followed both ways, and each `for` around the
// control takes the next number of `rows`, counted from 1, so the event runs with that item, as the control drawn
// for it runs it. What a finger could not do is refused and said: a control inside an `if` that is false now, inside
// a part that is closed (`open`, `visible` or `expanded` false), or greyed out (`enabled` false). `values` are what
// the reader hands an event from the hand itself: `it` for a typed text or a picked value, `delta_x` and `delta_y`
// for a drag, `tap_x` and `tap_y` for a tap. The event then runs through the run's own fire and perform, as a press
// does (UiRun.fire), but to its end, and the answer names the states it changed, the page's `error` among them.
// Null when no event of a control under `nodes` starts at that line. What it cannot tell: whether something drawn
// over the control would have taken the finger first; the page's picture shows that.
suspend fun UiScope.aiFire(nodes: List<UiNode>, line: Int, event: String, rows: List<Any?>, values: Map<String, Any?>, shut: String): String? {
    for (node in nodes) {
        if (node !is UiBlock || node.kind.startsWith("on_") || node.kind == "else" || node.kind in setOf("state", "record", "steps", "load", "effect")) continue
        if (node.kind == "if") {
            val shown = try { truth(eval(node.required("when"))) } catch (e: RuntimeException) { false }
            val inside = aiFire(node.body, line, event, rows, values, if (shown) shut else "it is inside the if at line ${node.line}, which is false now")
            if (inside != null) return inside
            for (otherwise in node.blocks("else")) {
                val beside = aiFire(otherwise.body, line, event, rows, values, if (!shown) shut else "it is inside the else of the if at line ${node.line}, which is true now")
                if (beside != null) return beside
            }
            continue
        }
        if (node.kind == "for") {
            var under = false
            val open = ArrayList<UiNode>(node.body)
            while (open.isNotEmpty() && !under) {
                val at = open.removeAt(open.size - 1)
                if (at is UiBlock) {
                    if (at.line == line && at.kind.startsWith("on_")) under = true
                    open.addAll(at.body)
                }
            }
            if (!under) continue
            val over = try { eval(node.required("over")).also { size(it) } } catch (e: RuntimeException) { null }
            val count = if (over == null) 0 else size(over)
            if (rows.isEmpty()) return "not fired: the control is in the list at line ${node.line} (for ${node.literal("as")}, $count items now): give its row in rows, counted from 1, one number for each list around it, the outer list first"
            val said = rows[0]
            val row = (if (said is String) said.trim().toDoubleOrNull() ?: return "not fired: rows takes numbers, and $said is none" else number(said)).toInt()
            if (row < 1 || row > count) return "not fired: the list at line ${node.line} has $count items now, so it has no row $row"
            return with(node.literal("as"), item(over, row - 1)).aiFire(node.body, line, event, rows.drop(1), values, shut)
        }
        if (!PARTS.containsKey(node.kind) && !SLOTS.contains(node.kind)) continue
        val closed = listOf("open", "visible", "expanded").any { name ->
            val said = node.attr(name)
            said != null && try { !truth(eval(said)) } catch (e: RuntimeException) { false }
        }
        val reach = if (closed) "it is inside the ${node.kind} at line ${node.line}, which is closed now" else shut
        val found = node.body.firstOrNull { it is UiBlock && it.line == line && it.kind.startsWith("on_") } as UiBlock?
        if (found != null) {
            val fired = if (event == "") found else node.blocks(event).singleOrNull() ?: return ""
            if (rows.isNotEmpty()) return "not fired: rows holds ${rows.size} too many numbers: there are fewer lists around this ${node.kind}"
            if (reach != "") return "not fired: a finger cannot reach this ${node.kind}: $reach"
            if (node.attr("enabled") != null && !flag(node, "enabled")) return "not fired: this ${node.kind} is greyed out: its enabled is false now"
            val given = locals + values
            val before = run.values.names().associateWith { aiValue(run.values[it]) }
            if (UiScope(run, given).setOnly(fired.body)) run.fire(fired, given)
            else {
                val busy = if (fired.attr("busy") == null) "" else fired.literal("busy")
                if (busy.isNotEmpty() && run.values[busy] == true) return "not fired: $busy is true now, and while it is a finger's press of this ${node.kind} is dropped too"
                run.perform(fired, given)
            }
            // perform makes the page's error and error_status when the page had none: an empty one that was not there
            // before is no change to tell.
            val changed = run.values.names().sorted().filter { before[it] != aiValue(run.values[it]) && (before.containsKey(it) || (it != "error" && it != "error_status")) }
            return "fired ${fired.kind} of the ${node.kind} at line ${node.line}" +
                (if (changed.isEmpty()) "; no state changed" else "; changed: " + changed.joinToString("; ") { it + " = " + aiValue(run.values[it]).take(160) })
        }
        val below = aiFire(node.body, line, event, rows, values, reach)
        if (below != null) return below
    }
    return null
}

/** A tool the page's HCL describes. Its arguments come as the JSON object the model sent, so nothing is generated for
 *  them. Its result is what the page's result state holds: a text goes to the model as text; bytes are a picture (a
 *  PNG, as page.picture gives one) and go to the model as an image beside a line of text, as Koog's tool results
 *  carry parts. */
class KoogTool(name: String, description: String, parameters: List<ToolParameterDescriptor>, val act: suspend (JsonObject) -> Any?) :
    Tool<JsonObject, String>(typeToken<JsonObject>(), typeToken<String>(), ToolDescriptor(name, description, optionalParameters = parameters)) {
    var picture: ByteArray? = null

    override suspend fun execute(args: JsonObject): String {
        val result = act(args)
        picture = result as? ByteArray
        return if (result is ByteArray) "a picture of the page, ${result.size} bytes" else text(result)
    }

    override fun encodeResultToString(result: String, serializer: JSONSerializer): String = result

    override fun encodeResultToParts(result: String, serializer: JSONSerializer): List<ai.koog.prompt.message.MessagePart.ContentPart> {
        val bytes = picture ?: return listOf(ai.koog.prompt.message.MessagePart.Text(result))
        picture = null
        return listOf(ai.koog.prompt.message.MessagePart.Text(result), ai.koog.prompt.message.MessagePart.Attachment(ai.koog.prompt.message.AttachmentSource.Image(ai.koog.prompt.message.AttachmentContent.Binary.Bytes(bytes), "png")))
    }
}

// page.picture: the screen as the app shows it now, as the bytes of a PNG: whichever page is showing, the one that
// asks or one opened over it, with any dialog, menu or sheet that is open over it. It is a picture of the app's
// window, taken as each platform takes one (UiPicture.android.kt, .ios.kt, .jvm.kt, .web.kt), two frames after it was
// asked for, so what was changed just before (a page read again, a value set) is on screen by then. `perDp` is how
// many pixels of the picture one dp of the screen gets: 1 makes a place in the picture, counted in its pixels, the
// same place in dp; 0 is the screen's own number, the picture as sharp as the screen.
expect suspend fun UiScope.pagePicture(perDp: Double): ByteArray

/** Koog's own ChatHistoryProvider, which Koog's ChatMemory must be given, kept in a file on this device: a
 *  conversation is one file among the device's table files. The page names the file whole, `table`, so no name is
 *  built here and the id Koog passes is not used to find it. The file is the conversation's messages one a line, each
 *  as Koog serializes it (JSON holds no line feed of its own), a line feed before each. Koog stores a conversation as
 *  the messages it loaded and those said since, so storing writes the ones said since at the file's end: the
 *  serializer writes each straight into the file, and loading reads them straight from it. Nothing kept is read or
 *  written again, and no text or bytes of a message are made here.
 *  `unfinished` is set by a request that is starting (koog.agent.run, from the page's chat_memory.unfinished). A
 *  request that was stopped, that failed or that the app closed under left its steps in the file as far as it got, so
 *  the conversation may end on the user's words, on tool results or on tool calls that have no result. The provider
 *  takes no call without its result, and the model must know the request ended there. So such a conversation is given
 *  one more message of the user's before it is handed on: each call that has no result gets `unfinished` as its
 *  result, marked as an error, and `unfinished` follows as plain words. It is written to the file as any message is,
 *  once: a conversation that already ends on those words is handed on as it is.
 *  `start` is what a request begins with before anything is said: what the model is told first. Koog takes a kept
 *  conversation whole, in place of what the agent began with, so those messages are handed on in front of the kept
 *  ones, and they are never written: a chat kept earlier is told what the page says now, not what it said when the
 *  chat began. */
class KoogFileChatHistoryProvider(val tables: Tables, val table: String) : ChatHistoryProvider {
    var loaded = 0
    var unfinished: String? = null
    var start: List<Message> = emptyList()

    override suspend fun store(conversationId: String, messages: List<Message>) {
        if (messages.size < loaded) error("Koog stored ${messages.size} messages of a conversation that holds $loaded")
        tables.locked(table) {
            for (position in loaded until messages.size) {
                tableWrite(table, tableSize(table), LINE_FEED)
                tableEncode(table, tableSize(table), KoogJson, Message.serializer(), messages[position])
            }
        }
        loaded = messages.size
    }

    override suspend fun load(conversationId: String): List<Message> {
        val kept = tables.locked(table) { tableDecode(table, KoogJson, Message.serializer()) }
        val messages = if (start.isEmpty()) kept else start + kept
        loaded = messages.size
        val said = unfinished
        val last = kept.lastOrNull()
        if (said == null || last == null || last is Message.Assistant && last.parts.none { it is MessagePart.Tool.Call } || last is Message.User && last.parts.lastOrNull() == MessagePart.Text(said)) return messages
        val mended = messages + Message.User((if (last is Message.Assistant) last.parts.filterIsInstance<MessagePart.Tool.Call>().map { MessagePart.Tool.Result(it.id, it.tool, listOf(MessagePart.Text(said)), true) } else emptyList()) + MessagePart.Text(said), RequestMetaInfo.Empty)
        store(conversationId, mended)
        return mended
    }
}

// The one byte between two messages of a conversation's table.
val LINE_FEED = byteArrayOf(10)

/** Koog's own KoogHttpClient, which Koog's Anthropic client is given: every call goes on to `client` as it is. As a
 *  stream passes, the signature of each block of the model's thinking is kept in `signatures` under the block's index.
 *  Koog 1.3.0 reads the thinking from an Anthropic stream and drops its signature (JetBrains/koog#1959), and without
 *  the signature it cannot send the thinking back to the model. This goes when Koog keeps the signature itself.
 *  The same for what the provider says the request read from its cache and wrote to it: Koog 1.3.0 hands on a
 *  stream's input and output tokens and drops those two counts, which its own answer to a request that is not a
 *  stream keeps as cacheReadInputTokens and cacheCreationInputTokens. They are kept in `usage` under those names. */
class KoogSignatureHttpClient(val client: KoogHttpClient, val signatures: MutableMap<Int, String>, val usage: MutableMap<String, Int>) : KoogHttpClient {
    override val clientName: String get() = client.clientName

    override suspend fun <R : Any> get(path: String, responseType: kotlin.reflect.KClass<R>, parameters: Map<String, String>, headers: Map<String, String>): R =
        client.get(path, responseType, parameters, headers)

    override suspend fun <T : Any, R : Any> post(path: String, requestBody: T, requestBodyType: kotlin.reflect.KClass<T>, responseType: kotlin.reflect.KClass<R>, parameters: Map<String, String>, headers: Map<String, String>): R =
        client.post(path, requestBody, requestBodyType, responseType, parameters, headers)

    override fun <T : Any, R : Any, O : Any> sse(path: String, requestBody: T, requestBodyType: kotlin.reflect.KClass<T>, dataFilter: (String?) -> Boolean, decodeStreamingResponse: (String) -> R, processStreamingChunk: (R) -> O?, parameters: Map<String, String>, headers: Map<String, String>): Flow<O> {
        signatures.clear()
        usage.clear()
        return client.sse(path, requestBody, requestBodyType, dataFilter, { data ->
            if (data.contains("cache_read_input_tokens") || data.contains("cache_creation_input_tokens")) {
                val event = Json.parseToJsonElement(data).jsonObject
                val said = (event["message"] as? JsonObject)?.get("usage") as? JsonObject ?: event["usage"] as? JsonObject
                val read = (said?.get("cache_read_input_tokens") as? JsonPrimitive)?.intOrNull
                val written = (said?.get("cache_creation_input_tokens") as? JsonPrimitive)?.intOrNull
                if (read != null) usage["cacheReadInputTokens"] = read
                if (written != null) usage["cacheCreationInputTokens"] = written
            }
            if (data.contains("signature_delta")) {
                val event = Json.parseToJsonElement(data).jsonObject
                val delta = event["delta"]?.jsonObject
                if (delta != null && delta["type"]?.jsonPrimitive?.content == "signature_delta") {
                    val index = event.getValue("index").jsonPrimitive.int
                    signatures[index] = (signatures[index] ?: "") + delta.getValue("signature").jsonPrimitive.content
                }
            }
            decodeStreamingResponse(data)
        }, processStreamingChunk, parameters, headers)
    }

    override fun <T : Any> lines(path: String, requestBody: T, requestBodyType: kotlin.reflect.KClass<T>, parameters: Map<String, String>, headers: Map<String, String>): Flow<String> =
        client.lines(path, requestBody, requestBodyType, parameters, headers)

    override fun close() {
        client.close()
    }
}

// Koog's messages as JSON. A message part may carry the provider's cache marker, which Koog types as its open
// CacheControl interface, so the markers of the providers this reader runs are named here.
val KoogJson = Json {
    ignoreUnknownKeys = true
    serializersModule = SerializersModule {
        polymorphic(CacheControl::class) {
            subclass(AnthropicCacheControl.Default::class, AnthropicCacheControl.Default.serializer())
            subclass(AnthropicCacheControl.OneHour::class, AnthropicCacheControl.OneHour.serializer())
        }
    }
}

// A JSON value the model or Koog sent, as a value a page works with: text, a number, true or false, a list, an object.
fun koogValue(sent: JsonElement): Any? =
    when (sent) {
        is JsonNull -> null
        is JsonPrimitive -> if (sent.isString) sent.content else sent.booleanOrNull ?: sent.doubleOrNull ?: sent.content
        is JsonArray -> sent.map { koogValue(it) }
        is JsonObject -> sent.mapValues { (_, value) -> koogValue(value) }
    }

// The same for a value in Koog's own JSON classes, which its events carry.
fun koogJson(sent: ai.koog.serialization.JSONElement): Any? =
    when (sent) {
        is ai.koog.serialization.JSONObject -> sent.entries.mapValues { (_, value) -> koogJson(value) }
        is ai.koog.serialization.JSONArray -> sent.elements.map { koogJson(it) }
        is ai.koog.serialization.JSONPrimitive -> if (sent.contentOrNull == null) null else if (sent.isString) sent.content else sent.content.toBooleanStrictOrNull() ?: sent.content.toDoubleOrNull() ?: sent.content
    }

// Koog's single-run strategy made of its streaming nodes: the model's answer arrives as frames, which are gathered
// into the message the talk keeps; tools run between, as in Koog's own singleRunStrategy.
fun koogSingleRunStreaming(signatures: Map<Int, String>, usage: Map<String, Int>): AIAgentGraphStrategy<String, String> = strategy<String, String>("single_run_streaming") {
    val nodeCallLLM by nodeLLMRequestStreaming()
    val nodeGather by node<Flow<StreamFrame>, Message.Assistant> { frames ->
        // Koog's Anthropic client hands on a tool call that has no arguments with empty text for them, and Koog's
        // toMessageResponse reads that text as JSON and fails on it (Koog 1.3.0): such a call is given the empty
        // object here, as Koog itself gives one whose arguments are missing.
        // The model's thinking gets its signature back, which Koog's Anthropic stream dropped (JetBrains/koog#1959)
        // and KoogSignatureHttpClient kept under the block's index.
        // The answer's token counts get the two cache counts back, which Koog's Anthropic stream dropped and
        // KoogSignatureHttpClient kept: in the answer's metadata, as Koog keeps them for a request that is not a stream.
        val gathered = frames.toList().map {
            if (it is StreamFrame.ToolCallComplete && it.content.isEmpty()) it.copy(content = "{}")
            else if (it is StreamFrame.ReasoningComplete && it.encrypted == null) it.copy(encrypted = signatures[it.index])
            else it
        }.toMessageResponse()
        val answer = if (usage.isEmpty()) gathered else gathered.copy(metaInfo = gathered.metaInfo.copy(metadata = buildJsonObject { for ((name, count) in usage) put(name, count) }))
        llm.writeSession { appendPrompt { message(answer) } }
        answer
    }
    val nodeExecuteTool by nodeExecuteTools()
    val nodeSendToolResult by nodeLLMSendToolResultsStreaming()

    edge(nodeStart forwardTo nodeCallLLM)
    edge(nodeCallLLM forwardTo nodeGather)
    edge(nodeGather forwardTo nodeExecuteTool onToolCalls { true })
    edge(nodeGather forwardTo nodeFinish onTextMessage { true })
    edge(nodeExecuteTool forwardTo nodeSendToolResult)
    edge(nodeSendToolResult forwardTo nodeGather)
}

// koog.agent.run: Koog's AIAgent, made from what the page gives and run once on `input`; the answer is the agent's
// last words. `provider` is the model provider, one whose Koog client hands a tool's picture on to the model:
// "anthropic", "openai" (OpenAI's Responses API: Koog's client for its Chat Completions API drops the picture) or
// "google". `url` is its address and `key` the key for it. `model` is the
// model's id, `context_length` and `max_output_tokens` the model's sizes, each left out when not known.
// `max_output_tokens` is also what every request asks for as its most (the provider's max_tokens: with none given
// Koog asks Anthropic for 2048, which cuts a turn that writes a file of any size). `system` is what the model is told first,
// kept by the provider when `system_cache` is true (prompt caching). `cache_control` ("Default" or "OneHour") is
// Koog's AnthropicParams.cacheControl: the provider keeps the conversation up to its last block, so a later
// request pays for what was said before at the cached price. `max_agent_iterations` is Koog's limit, which counts
// every node of the strategy the agent passes (three for each turn of the model that calls tools); a call that gives
// none has no limit, as Koog's own number type allows.
// `tools` is a list of { name, description, parameters = [{ name, description }], steps, args_into, result }: when
// the model calls one, its arguments go into the state `args_into`, the page's steps block `steps` runs, and the
// state `result` is the tool's answer. `session` with `chat_memory = { table }` is Koog's ChatMemory: the
// conversation is loaded from and stored in the table `table` on this device, the conversation's own, named whole:
// what was said, and never `system`, which every request is given as the page has it now. It
// is stored as the request goes: after each node of the strategy the messages said since are written, so a request
// that is stopped, that fails or that the app closes under is in the table as far as it got. `chat_memory.unfinished`
// is what such a conversation is told when the next request starts (KoogFileChatHistoryProvider). `retry =
// { max_attempts }` is Koog's RetryingLLMClient. With `streaming` true the answer is asked for as a stream.
// `on_llm_streaming_frame_received` is Koog's EventHandler.onLLMStreamingFrameReceived: it names a steps block of the
// page that runs for each frame of the stream, with `it` the frame's own text (null for a frame that has none), on one
// scope kept for the whole request, as a `for` runs its body. A block that only sets values is the compiled one, so
// running it for a frame makes nothing.
// `on_tool_call_starting`, `on_tool_call_completed` and `on_tool_call_failed` are Koog's EventHandler.onToolCallStarting,
// onToolCallCompleted and onToolCallFailed: each names a steps block of the page that runs when Koog raises that event,
// on that same scope, with the event's own fields: `tool_name`, and `tool_result` when the tool
// completed, `message` when it failed.
// `headers` is { name = value }: each is sent with every request to the provider, beside the ones Koog sends itself.
// A failure goes into the state `error_into` and the answer is "".
suspend fun UiScope.callKoogAgentRun(args: Map<String, Any?>): Any? {
    val provider = text(args["provider"])
    val modelId = text(args["model"])
    val most = if (args["max_output_tokens"] == null) null else number(args["max_output_tokens"]).toInt()
    val signatures = HashMap<Int, String>()
    val usage = HashMap<String, Int>()
    // Every client is given Koog's own Ktor client with the page's headers, through KoogSignatureHttpClient: it keeps
    // what Koog's Anthropic stream drops, and a stream that has none of that passes as it came.
    val http = object : KoogHttpClient.Factory {
        override fun create(clientName: String, baseUrl: String, headers: Map<String, String>, queryParameters: Map<String, String>, requestTimeoutMillis: Long, connectTimeoutMillis: Long, socketTimeoutMillis: Long, json: Json): KoogHttpClient =
            KoogSignatureHttpClient(KtorKoogHttpClient.Factory().create(clientName, baseUrl, if (args["headers"] == null) headers else headers + (args["headers"] as Map<*, *>).entries.associate { text(it.key) to text(it.value) }, queryParameters, requestTimeoutMillis, connectTimeoutMillis, socketTimeoutMillis, json), signatures, usage)
    }
    var tools = ToolRegistry.builder()
    for (tool in if (args["tools"] == null) emptyList() else list(args["tools"]))
        tools = tools.tool(KoogTool(text(get(tool, "name")), text(get(tool, "description")), list(get(tool, "parameters")).map { ToolParameterDescriptor(text(get(it, "name")), text(get(it, "description")), ToolParameterType.String) }) { sent ->
            run.values[text(get(tool, "args_into"))] = koogValue(sent)
            steps(run.stepsNamed(text(get(tool, "steps"))))
            run.values[text(get(tool, "result"))]
        })
    val frames = if (args["on_llm_streaming_frame_received"] == null) null else run.stepsNamed(text(args["on_llm_streaming_frame_received"]))
    val starting = if (args["on_tool_call_starting"] == null) null else run.stepsNamed(text(args["on_tool_call_starting"]))
    val completed = if (args["on_tool_call_completed"] == null) null else run.stepsNamed(text(args["on_tool_call_completed"]))
    val failed = if (args["on_tool_call_failed"] == null) null else run.stepsNamed(text(args["on_tool_call_failed"]))
    val first = prompt("koog", if (args["cache_control"] == null) ai.koog.prompt.params.LLMParams(maxTokens = most) else ai.koog.prompt.executor.clients.anthropic.AnthropicParams(maxTokens = most, cacheControl = if (text(args["cache_control"]) == "OneHour") AnthropicCacheControl.OneHour else AnthropicCacheControl.Default)) { system(text(args["system"]), if (args["system_cache"] != null && truth(args["system_cache"])) AnthropicCacheControl.Default else null) }
    val history = if (args["chat_memory"] == null) null else KoogFileChatHistoryProvider(run.state.tables, text(get(args["chat_memory"], "table")))
    if (history != null) history.start = first.messages
    if (history != null && (args["chat_memory"] as Map<*, *>).containsKey("unfinished")) history.unfinished = text(get(args["chat_memory"], "unfinished"))
    return try {
        // The model as Koog's client for its provider needs it described: each list is what that client asks of a
        // model before it sends a chat with tools (OpenAI's also which of its two APIs the model is on: Responses).
        val model = LLModel(
            when (provider) {
                "anthropic" -> LLMProvider.Anthropic
                "openai" -> LLMProvider.OpenAI
                "google" -> LLMProvider.Google
                else -> error("koog.agent.run knows the providers anthropic, openai and google, not $provider")
            },
            modelId,
            if (provider == "anthropic") listOf(LLMCapability.Tools, LLMCapability.Completion, LLMCapability.PromptCaching, LLMCapability.Thinking)
            else if (provider == "openai") listOf(LLMCapability.Tools, LLMCapability.Completion, LLMCapability.OpenAIEndpoint.Responses)
            else listOf(LLMCapability.Tools, LLMCapability.Completion),
            if (args["context_length"] == null) null else number(args["context_length"]).toLong(),
            most?.toLong(),
        )
        val made: LLMClient = when (provider) {
            "anthropic" -> AnthropicLLMClient(apiKey = text(args["key"]), settings = AnthropicClientSettings(modelVersionsMap = mapOf(model to modelId), baseUrl = text(args["url"])), httpClientFactory = http)
            "openai" -> OpenAILLMClient(apiKey = text(args["key"]), settings = OpenAIClientSettings(baseUrl = text(args["url"])), httpClientFactory = http)
            else -> GoogleLLMClient(apiKey = text(args["key"]), settings = GoogleClientSettings(baseUrl = text(args["url"])), httpClientFactory = http)
        }
        val client = if (args["retry"] == null) made else RetryingLLMClient(made, RetryConfig(maxAttempts = number(get(args["retry"], "max_attempts")).toInt()))
        AIAgent(
            promptExecutor = MultiLLMPromptExecutor(mapOf(model.provider to client)),
            agentConfig = AIAgentConfig(
                prompt = first,
                model = model,
                maxAgentIterations = if (args["max_agent_iterations"] == null) Int.MAX_VALUE else number(args["max_agent_iterations"]).toInt(),
            ),
            strategy = if (args["streaming"] != null && truth(args["streaming"])) koogSingleRunStreaming(signatures, usage) else singleRunStrategy(),
            toolRegistry = tools.build(),
        ) {
            if (history != null) install(ChatMemory) {
                chatHistoryProvider(history)
            }
            if (frames != null || starting != null || completed != null || failed != null || history != null) {
                val madeFrames = if (frames == null) null else run.compiledSteps(frames)
                val madeStarting = if (starting == null) null else run.compiledSteps(starting)
                val madeCompleted = if (completed == null) null else run.compiledSteps(completed)
                val madeFailed = if (failed == null) null else run.compiledSteps(failed)
                val kept = HashMap(this@callKoogAgentRun.locals)
                kept["it"] = null
                kept["tool_name"] = null
                kept["tool_result"] = null
                kept["message"] = null
                val scoped = UiScope(run, kept)
                install(EventHandler) {
                    if (history != null) onNodeExecutionCompleted { event ->
                        history.store(event.context.runId, event.context.llm.prompt.messages)
                    }
                    if (frames != null) onLLMStreamingFrameReceived { event ->
                        kept["it"] = (event.streamFrame as? StreamFrame.TextDelta)?.text
                        if (madeFrames != null) madeFrames(scoped) else scoped.steps(frames)
                    }
                    if (starting != null) onToolCallStarting { event ->
                        kept["tool_name"] = event.toolName
                        if (madeStarting != null) madeStarting(scoped) else scoped.steps(starting)
                    }
                    if (completed != null) onToolCallCompleted { event ->
                        kept["tool_name"] = event.toolName
                        kept["tool_result"] = event.toolResult?.let { koogJson(it) }
                        if (madeCompleted != null) madeCompleted(scoped) else scoped.steps(completed)
                    }
                    if (failed != null) onToolCallFailed { event ->
                        kept["tool_name"] = event.toolName
                        kept["message"] = event.message
                        if (madeFailed != null) madeFailed(scoped) else scoped.steps(failed)
                    }
                }
            }
        }.run(text(args["input"]), if (args["session"] == null) null else text(args["session"]))
    } catch (e: kotlinx.coroutines.CancellationException) {
        throw e
    } catch (e: Throwable) {
        run.state.logger.e(e) { "[koog.agent.run] ${e.message}" }
        if (args["error_into"] == null) error(e.message ?: e.toString())
        run.values[text(args["error_into"])] = e.message ?: e.toString()
        ""
    }
}

// reader.grammar: every step, part, function and call this reader knows, by name, and the names an icon, a text
// style, a font weight, a color and a shape are picked from. With `of` a name: what the reader says of it
// (GRAMMAR: what it is for, what it takes, what its events give), and then how the open page
// uses it, as HCL, up to five of its blocks or lines with the line each is at, so what it takes is seen in use.
fun UiScope.readerGrammar(name: String): String {
    if (name == "") return "A page is blocks: kind \"label\" { name = expression  nested blocks }. Expressions: numbers, \"text with \${expression}\", true, false, null, [lists], { key = value }, a.b, a[i], f(x), a ? b : c, and the operators " + OPERATORS.keys.sorted().joinToString(" ") +
        ".\nsteps: " + STEPS.keys.sorted().joinToString(" ") +
        "\ncalls (call { name = \"…\"  into = \"state\"  other arguments }): " + CALLS.keys.sorted().joinToString(" ") +
        "\nfunctions: " + FUNCTIONS.keys.sorted().joinToString(" ") +
        "\nparts: " + PARTS.keys.sorted().joinToString(" ") +
        "\nslots inside parts: " + SLOTS.sorted().joinToString(" ") +
        "\nicons: " + ICONS.keys.sorted().joinToString(" ") +
        "\ntext styles: " + TEXT_STYLES.keys.sorted().joinToString(" ") +
        "\nfont weights: " + FONT_WEIGHTS.keys.sorted().joinToString(" ") +
        "\ncolors: " + SCHEME_COLORS.keys.sorted().joinToString(" ") + " content transparent #RRGGBB, and any of these as name@alpha" +
        "\nshapes: circle " + (THEME_SHAPES.keys + MATERIAL_SHAPES.keys).sorted().joinToString(" ") + " rounded:N corners:a,b,c,d" +
        "\nA part's events are blocks of steps inside it: on_click, on_change (the new value is `it`), and the like." +
        "\ngrammar with a name says what that step, part, function, call or block is for, what it takes and what its events give, and shows how the open page uses it. grammar \"part\" says what every part takes."
    val screen = run.tree ?: return "no page is open"
    val out = StringBuilder()
    var found = 0
    val open = ArrayList<UiNode>(screen.body)
    while (open.isNotEmpty() && found < 5) {
        val node = open.removeAt(open.size - 1)
        if (node is UiBlock) {
            val named = node.attr("name")
            if (node.kind == name || (node.kind == "call" && named is UiStr && named.value == name)) {
                val whole = node.kind + node.labels.joinToString("") { " \"$it\"" } + " {\n" + aiHclBody(node.body, "  ") + "\n}"
                out.append("line ").append(node.line).append(":\n").append(if (whole.length > 1200) whole.take(1200) + "\n… cut at 1200 of " + whole.length + " characters: look \"line " + node.line + "\" gives all" else whole).append("\n")
                found += 1
            }
            open.addAll(node.body)
        } else if (node is UiAttr) {
            val written = aiHclExpr(node.expr)
            if (written.contains("$name(")) {
                out.append("line ").append(node.line).append(": ").append(node.name).append(" = ").append(if (written.length > 600) written.take(600) + "… (" + written.length + " characters)" else written).append("\n")
                found += 1
            }
        }
    }
    // What the reader itself says of the name (GRAMMAR) comes first: a name the open page does not use is known by
    // that alone, so a model need not guess what a block takes.
    val said = GRAMMAR[name]
    return if (said == null) (if (found == 0) "$name is not a name this reader knows" else out.toString())
    else if (found == 0) said + "\n" + name + " is not used on the open page."
    else said + "\nHow the open page uses it:\n" + out
}
