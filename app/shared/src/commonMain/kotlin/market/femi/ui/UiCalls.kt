package market.femi.ui

import androidx.compose.ui.text.AnnotatedString
import io.ktor.client.request.get
import io.ktor.client.request.head
import io.ktor.client.request.header
import io.ktor.client.request.parameter
import io.ktor.client.request.patch
import io.ktor.client.request.prepareGet
import io.ktor.client.request.post
import io.ktor.client.request.put
import io.ktor.client.request.setBody
import io.ktor.client.statement.HttpResponse
import io.ktor.client.statement.bodyAsChannel
import io.ktor.client.statement.bodyAsText
import io.ktor.client.statement.readRawBytes
import io.ktor.http.HttpHeaders
import io.ktor.http.isSuccess
import io.ktor.utils.io.readAvailable
import kotlin.io.encoding.Base64

val CALLS: Map<String, suspend UiScope.(UiBlock, Map<String, Any?>) -> Any?> =
    mapOf(
        "http.text" to { block, args -> callHttpText(block, args) },
        "http.post" to { block, args -> callHttpPost(block, args) },
        "http.put" to { block, args -> callHttpPut(block, args) },
        "http.bytes" to { block, args -> callHttpBytes(block, args) },
        "http.file" to { block, args -> callHttpFile(block, args) },
        "http.patch" to { block, args -> callHttpPatch(block, args) },
        "http.head" to { block, args -> callHttpHead(block, args) },
        "table.read" to { block, args -> callTableRead(block, args) },
        "table.append" to { _, args -> run.state.tables.locked(text(args["table"])) { run.state.tables.write(text(args["table"]), listOf(tableSize(text(args["table"])) to bytes(args["body"]))) }; null },
        "table.set" to { _, args -> run.state.tables.locked(text(args["table"])) { tableReplace(text(args["table"]), bytes(args["body"])) }; null },
        "table.update" to { block, args -> callTableUpdate(block, args) },
        "table.write" to { block, args -> callTableWrite(block, args) },
        "table.cut" to { _, args -> run.state.tables.locked(text(args["table"])) { tableCut(text(args["table"]), number(args["size"]).toLong()) }; null },
        "table.size" to { _, args -> run.state.tables.locked(text(args["table"])) { tableSize(text(args["table"])) }.toDouble() },
        "table.list" to { _, args -> tableList(text(args["prefix"])) },
        "table.rename" to { _, args -> run.state.tables.rename(text(args["from"]), text(args["to"])); null },
        "table.delete" to { _, args -> run.state.tables.delete(text(args["table"])); null },
        "online.wait" to { _, _ -> awaitOnline(); null },
        "kv.set" to { _, args -> run.state.kv.putString(text(args["key"]), text(args["value"])); null },
        // folder.create: a folder among the device's files, `folder = "a/b"`; a file is written inside one only once it is there.
        "folder.create" to { _, args -> folderCreate(text(args["folder"])); null },
        "file.size" to { _, args -> fileSize(text(args["file"])).toDouble() },
        "file.read" to { _, args -> fileRead(text(args["file"]), number(args["at"]).toLong(), number(args["count"]).toInt()) },
        "file.write" to { _, args -> fileWrite(text(args["file"]), number(args["at"]).toLong(), bytes(args["body"])); null },
        "file.append" to { _, args -> fileAppend(text(args["file"]), bytes(args["body"])); null },
        "file.cut" to { _, args -> fileCut(text(args["file"]), number(args["size"]).toLong()); null },
        "file.close" to { _, args -> fileClose(text(args["file"])); null },
        "file.delete" to { _, args -> fileDelete(text(args["file"])); null },
        "file.url" to { _, args -> fileUrl(text(args["file"])) },
        "file.keep" to { _, args -> fileKeep(text(args["file"]), args["body"] as? io.github.vinceglb.filekit.PlatformFile ?: error("file.keep takes a picked file")).toDouble() },
        // The metadata calls (UiMeta.kt), on a file this device keeps under `file`. The ID3 ones take an MP3. id3.read:
        // its ID3 tag as JSON text, binaries listed by reference. id3.write: the JSON object `patch` applied to the tag.
        // id3.embed_picture and id3.embed_object: the file `in_path` put into the tag as a picture or as an object, each
        // with its own details. id3.extract_picture and id3.extract_object: the picture of a `kind`, or the object of a
        // `description`, written as the file `out_path`. The XMP ones take any kind of file that holds XMP (MP3, MP4, MOV, JPEG, PNG, WAV, …). xmp.read: its
        // XMP as XML text. xmp.write: one XMP property set. xmp.delete: one XMP property, or one item of a list, taken out.
        "id3.read" to { _, args -> readId3(text(args["file"])) },
        "id3.write" to { _, args -> writeId3(text(args["file"]), text(args["patch"])); null },
        "xmp.read" to { _, args -> readXmp(text(args["file"])) },
        "xmp.write" to { _, args -> writeXmp(text(args["file"]), text(args["namespace"]), text(args["key"]), text(args["value"])); null },
        "xmp.delete" to { _, args -> deleteXmp(text(args["file"]), text(args["namespace"]), text(args["key"])); null },
        "id3.extract_picture" to { _, args -> extractId3Picture(text(args["file"]), text(args["kind"]), text(args["out_path"])); null },
        "id3.extract_object" to { _, args -> extractId3Object(text(args["file"]), text(args["description"]), text(args["out_path"])); null },
        "id3.embed_picture" to { _, args -> embedId3Picture(text(args["file"]), text(args["in_path"]), text(args["mime"]), text(args["kind"]), text(args["description"])); null },
        "id3.embed_object" to { _, args -> embedId3Object(text(args["file"]), text(args["in_path"]), text(args["mime"]), text(args["file_name"]), text(args["description"])); null },
        // hcl.check: "" when `text` is a page this reader can open, else why not, with the line.
        "hcl.check" to { _, args -> hclCheck(text(args["text"])) },
        // page.picture: the screen as the app draws it now, whichever page is showing, as the bytes of a PNG. `per_dp`
        // is how many pixels one dp gets (1: a place in the picture is that place in dp); with none, the screen's own.
        "page.picture" to { _, args -> pagePicture(if (args["per_dp"] == null) 0.0 else number(args["per_dp"])) },
        // page.look and page.fire are of the page that asks, or, with `screen`, of another page that is open now: an
        // app the asking page loaded over itself, by its name ("chat" is the page named nothing).
        "page.look" to { _, args ->
            val named = if (args["screen"] == null) "" else text(args["screen"])
            (if (named == "") this else (run.state.nav.runs.entries.firstOrNull { (key, _) -> key is UiRoute && (if (key.name.isEmpty()) "chat" else key.name) == named }?.value ?: error("no page named $named is open now")).scope).aiLook(if (args["detail"] == null) "" else text(args["detail"]))
        },
        // page.fire: the event that starts at `line`, as page.look gives it, run as a finger runs it (aiFire). `rows`:
        // one number for each list around the control, from 1. `values`: what the hand itself gives the event (it,
        // delta_x, tap_x). `event`: another event of the same control.
        "page.fire" to { _, args ->
            val named = if (args["screen"] == null) "" else text(args["screen"])
            val page = if (named == "") this else (run.state.nav.runs.entries.firstOrNull { (key, _) -> key is UiRoute && (if (key.name.isEmpty()) "chat" else key.name) == named }?.value ?: error("no page named $named is open now")).scope
            val screen = page.run.tree ?: error("no page is open")
            val line = number(args["line"]).toInt()
            page.aiFire(screen.body, line, if (args["event"] == null) "" else text(args["event"]), if (args["rows"] == null) emptyList() else list(args["rows"]), if (args["values"] == null) emptyMap() else (args["values"] as Map<*, *>).entries.associate { text(it.key) to it.value }, "")
                ?: "no event of a control on this page starts at line $line: page.look gives each control with the lines its events start at"
        },
        "page.run" to { _, args -> aiRun(text(args["hcl"])) },
        "reader.grammar" to { _, args -> readerGrammar(if (args["of"] == null) "" else text(args["of"])) },
        "koog.agent.run" to { _, args -> callKoogAgentRun(args) },
        // Koog's ChatHistoryProvider.load for the conversation `conversation_id`, which is kept in the table `table`,
        // named whole: its messages in order, Koog's own, handed on as they are. The page reads them with role(),
        // parts(), text(), tool(), args(), output() and is_error().
        "koog.chat_history_provider.load" to { _, args -> KoogFileChatHistoryProvider(run.state.tables, text(args["table"])).load(text(args["conversation_id"])) },
        "audio.play" to { _, args -> run.state.audio.play(text(args["url"])) },
        "clipboard.copy" to { _, args -> run.clipboard.setText(AnnotatedString(text(args["text"]))) },
        "audio.pause" to { _, _ -> run.state.audio.pause() },
        "audio.seek" to { _, args -> run.state.audio.seek(number(args["seconds"])) },
        // The timeline engine, each call one of its own methods under its own name; a clip's handle is the answer.
        "timeline.add_audio_clip" to { _, args -> callTimelineAddAudioClip(args) },
        "timeline.add_video_clip" to { _, args -> run.state.media.timeline.addVideoClip(text(args["asset_id"]), number(args["start_ms"]).toLong(), number(args["duration_ms"]).toLong()).toDouble() },
        "timeline.move_clip" to { _, args -> run.state.media.timeline.moveClip(number(args["handle"]).toInt(), number(args["new_start_ms"]).toLong()); null },
        "timeline.remove_clip" to { _, args -> run.state.media.timeline.removeClip(number(args["handle"]).toInt()); null },
        "audio_engine.play" to { _, _ -> run.state.media.audioEngine.play(); null },
        "audio_engine.pause" to { _, _ -> run.state.media.audioEngine.pause(); null },
        "audio_engine.seek_ms" to { _, args -> run.state.media.audioEngine.seekMs(number(args["ms"]).toLong()); run.state.media.currentFrame = run.state.media.audioEngine.currentFrame; null },
        // The dragged frame is shown at once: the count the page reads moves with the finger, not a frame later.
        "video_engine.on_scrub_frame" to { _, args -> run.state.media.texture = run.state.media.videoEngine.onScrubFrame(number(args["dragged_frame"]).toLong()); run.state.media.currentFrame = number(args["dragged_frame"]).toLong(); run.state.media.isPlaying = false; null },
    )

// A body as bytes: bytes as they are, rows as their bytes, anything else as its text.
fun bytes(value: Any?): ByteArray =
    when (value) {
        is ByteArray -> value
        is UiRows -> value.bytes
        else -> text(value).encodeToByteArray()
    }

fun basicHeader(args: Map<String, Any?>): String {
    val basic = if (args["basic"] == null) "" else text(args["basic"])
    return if (basic.isEmpty()) "" else "Basic ${Base64.encode(basic.encodeToByteArray())}"
}

// The headers a call asked for: the Basic login from `basic`, and each of `headers`, an object of name = value or
// a list of [name, value] pairs.
fun io.ktor.client.request.HttpRequestBuilder.headersOf(args: Map<String, Any?>) {
    if (basicHeader(args).isNotEmpty()) header(HttpHeaders.Authorization, basicHeader(args))
    if (args["password"] != null) header("password", text(args["password"]))
    val headers = args["headers"]
    if (headers is Map<*, *>) for ((name, value) in headers) header(text(name), text(value))
    if (headers is List<*>) for (pair in headers) header(text((pair as List<*>)[0]), text(pair[1]))
}

// With `header` and `header_into`, one response header's value into the state `header_into` names, "" when absent.
// With `status_into`, the answer's status code into that state, 0 when no answer came: a loop running beside the
// screen's own actions reads its own status there instead of the shared error_status.
fun UiScope.headerInto(block: UiBlock, args: Map<String, Any?>, response: HttpResponse) {
    val headerInto = block.attr("header_into")
    if (headerInto != null)
        run.values[text(eval(headerInto))] = response.headers[text(args["header"])] ?: ""
    statusInto(block, response.status.value)
}

fun UiScope.statusInto(block: UiBlock, status: Int) {
    val statusInto = block.attr("status_into")
    if (statusInto != null) run.values[text(eval(statusInto))] = status.toDouble()
}

// A request that got no answer at all fails like any other: status 0 into error_status, and into `offline` whether
// the device has no connection (else the server didn't answer), so the page can say what to do. On web the failure
// is a JavaScript error, not an IOException, so every throwable but a cancellation is caught.
suspend fun <T> UiScope.reach(request: suspend () -> T): T =
    try {
        request()
    } catch (e: kotlin.coroutines.cancellation.CancellationException) {
        throw e
    } catch (e: Throwable) {
        val offline = !deviceOnline()
        run.values["error_status"] = 0.0
        run.values["offline"] = offline
        throw UiNoAnswer(
            if (offline) "This couldn't be loaded. This device is offline. Connect to wifi or mobile data, then tap Try again."
            else "This couldn't be loaded. femi isn't answering. Try again in a minute, and tell the office if it keeps happening."
        )
    }

/** No answer came to a request: the device is offline or the server is down. */
class UiNoAnswer(message: String) : kotlinx.io.IOException(message)

// A call with `or` gives that value when no answer came at all, as it does for a refused one, so a loop in a
// screen can wait and try again; without `or` the error carries the message.
suspend fun UiScope.answered(block: UiBlock, args: Map<String, Any?>, call: suspend () -> Any?): Any? =
    try {
        call()
    } catch (e: UiNoAnswer) {
        statusInto(block, 0)
        if (args.containsKey("or")) {
            if (args["error_into"] != null) run.values[text(args["error_into"])] = e.message ?: ""
            args["or"]
        } else throw e
    }

suspend fun UiScope.callHttpText(block: UiBlock, args: Map<String, Any?>): Any? = answered(block, args) {
    val response = reach { run.state.http.client.get(text(args["url"])) { headersOf(args) } }
    headerInto(block, args, response)
    return@answered if (response.status.isSuccess()) response.bodyAsText()
    else httpFailed(args, response)
}

// A HEAD: the response header `header` names, "" when absent, and no body.
suspend fun UiScope.callHttpHead(block: UiBlock, args: Map<String, Any?>): Any? = answered(block, args) {
    val response = reach { run.state.http.client.head(text(args["url"])) { headersOf(args) } }
    headerInto(block, args, response)
    if (!response.status.isSuccess()) return@answered httpFailed(args, response)
    return@answered response.headers[text(args["header"])] ?: ""
}

suspend fun UiScope.callHttpPost(block: UiBlock, args: Map<String, Any?>): Any? = answered(block, args) {
    val response = reach {
        run.state.http.client.post(text(args["url"])) {
            headersOf(args)
            setBody(bytes(args["body"]))
        }
    }
    headerInto(block, args, response)
    if (!response.status.isSuccess()) return@answered httpFailed(args, response)
    // With `as`, the answer is rows of the record the page declared under that name, as with http.bytes; else its
    // text, read leniently since a row's bytes may come back.
    val record = block.attr("as") ?: return@answered response.readRawBytes().decodeToString()
    return@answered UiRows(response.readRawBytes(), run.records[block.literal("as")] ?: error("no record named ${text(eval(record))}"))
}

// A PUT of `body`: every argument but the call's own is sent as a query parameter.
suspend fun UiScope.callHttpPut(block: UiBlock, args: Map<String, Any?>): Any? = answered(block, args) {
    val response = reach {
        run.state.http.client.put(text(args["url"])) {
            headersOf(args)
            for ((key, value) in args) if (key !in HTTP_OWN_ARGUMENTS && key != "body") parameter(key, text(value))
            setBody(bytes(args["body"]))
        }
    }
    headerInto(block, args, response)
    return@answered if (response.status.isSuccess()) response.readRawBytes().decodeToString()
    else httpFailed(args, response)
}

// A PATCH: every argument but the call's own is sent as a query parameter, the fields to change and their values.
suspend fun UiScope.callHttpPatch(block: UiBlock, args: Map<String, Any?>): Any? = answered(block, args) {
    val response = reach {
        run.state.http.client.patch(text(args["url"])) {
            headersOf(args)
            for ((key, value) in args) if (key !in HTTP_OWN_ARGUMENTS) parameter(key, text(value))
        }
    }
    headerInto(block, args, response)
    return@answered if (response.status.isSuccess()) response.readRawBytes().decodeToString()
    else httpFailed(args, response)
}

// A GET: every argument but the call's own is sent as a query parameter. With `as`, the answer is rows of the
// record the page declared under that name; else its bytes.
suspend fun UiScope.callHttpBytes(block: UiBlock, args: Map<String, Any?>): Any? = answered(block, args) {
    val response = reach {
        run.state.http.client.get(text(args["url"])) {
            headersOf(args)
            for ((key, value) in args) if (key !in HTTP_OWN_ARGUMENTS) parameter(key, text(value))
        }
    }
    headerInto(block, args, response)
    if (!response.status.isSuccess()) return@answered httpFailed(args, response)
    val record = block.attr("as") ?: return@answered response.readRawBytes()
    return@answered UiRows(response.readRawBytes(), run.records[block.literal("as")] ?: error("no record named ${text(eval(record))}"))
}

// The table this device keeps under `table`: with `as`, rows of that record; else its bytes. With `where` and `is`,
// only the row whose field `where` holds `is` is read, found by reading that field of each row, as SELECT … WHERE
// reads one: one row, or none. With `row`, only row `row` of the record `as` is read, counted from 1, straight from
// its place, as a table's rows are numbered: one row, or none. With `count`, only that many bytes from byte `at` are
// read, as file.read reads.
@OptIn(kotlin.uuid.ExperimentalUuidApi::class)
suspend fun UiScope.callTableRead(block: UiBlock, args: Map<String, Any?>): Any? {
    val name = text(args["table"])
    val record = block.attr("as")?.let { run.records[block.literal("as")] ?: error("no record named ${text(eval(it))}") }
    val held = run.state.tables.locked(name) {
        if (args["where"] != null) {
            if (record == null) error("table.read takes where and is with as")
            val key = record.fields[text(args["where"])] ?: error("${record.name} has no field ${text(args["where"])}")
            val wanted = ByteArray(key.size)
            if (key.text) text(args["is"]).encodeToByteArray().let { it.copyInto(wanted, 0, 0, minOf(it.size, key.size)) }
            else if (key.uuid) kotlin.uuid.Uuid.parse(text(args["is"])).toByteArray().copyInto(wanted)
            else for (index in 0 until key.size) wanted[index] = (number(args["is"]).toLong() shr (BITS_PER_BYTE * index)).toByte()
            val row = tableFind(name, record.size, key.at, wanted)
            if (row < 0) ByteArray(0) else tableRead(name, row * record.size, record.size)
        } else if (args["row"] != null) {
            if (record == null) error("table.read takes row with as")
            val row = number(args["row"]).toLong()
            if (row < 1 || row * record.size > tableSize(name)) ByteArray(0) else tableRead(name, (row - 1) * record.size, record.size)
        } else if (args["count"] != null) tableRead(name, number(args["at"]).toLong(), number(args["count"]).toInt())
        else tableRead(name, 0, tableSize(name).toInt())
    }
    return if (record == null) held else UiRows(held, record)
}

// The table changed whole in one step: what it holds is read, bound to the name `into` gives (rows of the record
// `as` names, else bytes), and the `update` expression's value replaces it, with no other read or write of the
// table between.
suspend fun UiScope.callTableUpdate(block: UiBlock, args: Map<String, Any?>): Any? {
    val name = text(args["table"])
    val into = block.literal("into")
    val record = block.attr("as")?.let { run.records[block.literal("as")] ?: error("no record named ${text(eval(it))}") }
    val update = block.required("update")
    run.state.tables.locked(name) {
        val held = tableRead(name, 0, tableSize(name).toInt())
        tableReplace(name, bytes(with(into, if (record == null) held else UiRows(held, record)).eval(update)))
    }
    return null
}

// One row of the table changed where it sits in the file, and no other byte of the file: the row of the record `as`
// whose field `where` holds `is`, found by reading only that field of each row, as UPDATE … WHERE finds one, or row
// `row`, counted from 1, at its place. `set`
// names the fields to write and their values, each written as rows_put writes it. `body` is the whole row instead,
// and with no such row it is added at the end, as an upsert adds one. With `at` and no `as`, `body` is written at
// byte `at` of the file, as table.read reads with `at` and `count`: a record that holds lists of smaller records is
// changed at the place of one of them.
@OptIn(kotlin.uuid.ExperimentalUuidApi::class)
suspend fun UiScope.callTableWrite(block: UiBlock, args: Map<String, Any?>): Any? {
    val name = text(args["table"])
    if (args["at"] != null) {
        run.state.tables.locked(name) { run.state.tables.write(name, listOf(number(args["at"]).toLong() to bytes(args["body"]))) }
        return null
    }
    val record = run.records[block.literal("as")] ?: error("no record named ${block.literal("as")}")
    run.state.tables.locked(name) {
        val row = if (args["row"] != null) number(args["row"]).toLong().let { if (it < 1 || it * record.size > tableSize(name)) -1L else it - 1 } else {
            val key = record.fields[text(args["where"])] ?: error("${record.name} has no field ${text(args["where"])}")
            val wanted = ByteArray(key.size)
            if (key.text) text(args["is"]).encodeToByteArray().let { it.copyInto(wanted, 0, 0, minOf(it.size, key.size)) }
            else if (key.uuid) kotlin.uuid.Uuid.parse(text(args["is"])).toByteArray().copyInto(wanted)
            else for (index in 0 until key.size) wanted[index] = (number(args["is"]).toLong() shr (BITS_PER_BYTE * index)).toByte()
            tableFind(name, record.size, key.at, wanted)
        }
        val body = args["body"]
        if (body != null) {
            if (bytes(body).size != record.size) error("table.write takes one ${record.name} row as its body")
            run.state.tables.write(name, listOf((if (row < 0) tableSize(name) else row * record.size) to bytes(body)))
        } else if (row >= 0) {
            val writes = ArrayList<Pair<Long, ByteArray>>()
            for ((named, value) in args["set"] as? Map<*, *> ?: error("table.write takes set or body")) {
                val field = record.fields[text(named)] ?: error("${record.name} has no field ${text(named)}")
                val written = ByteArray(field.size)
                if (field.text) text(value).encodeToByteArray().let { it.copyInto(written, 0, 0, minOf(it.size, field.size)) }
                else if (field.uuid) kotlin.uuid.Uuid.parse(text(value)).toByteArray().copyInto(written)
                else for (index in 0 until field.size) written[index] = (number(value).toLong() shr (BITS_PER_BYTE * index)).toByte()
                writes.add(row * record.size + field.at to written)
            }
            run.state.tables.write(name, writes)
        }
    }
    return null
}

// A GET streamed into the file this device keeps under `name`, a piece at a time, so a large file never sits in
// memory whole; the bytes written. A failed answer goes through httpFailed.
suspend fun UiScope.callHttpFile(block: UiBlock, args: Map<String, Any?>): Any? = answered(block, args) {
    val name = text(args["file"])
    var message = ""
    var at = 0L
    reach {
        run.state.http.client.prepareGet(text(args["url"])) { headersOf(args) }.execute { response ->
            headerInto(block, args, response)
            if (!response.status.isSuccess()) {
                run.values["error_status"] = response.status.value.toDouble()
                message = response.bodyAsText().ifEmpty { response.status.description }
                return@execute
            }
            val channel = response.bodyAsChannel()
            val piece = ByteArray(PIECE_BYTES)
            while (true) {
                // A whole piece at a time, so each write is one piece, not whatever the connection had ready.
                var filled = 0
                while (filled < piece.size) {
                    val read = channel.readAvailable(piece, filled, piece.size - filled)
                    if (read <= 0) break
                    filled += read
                }
                if (filled == 0) break
                fileWrite(name, at, if (filled == piece.size) piece else piece.copyOf(filled))
                at += filled
                if (filled < piece.size) break
            }
            fileClose(name)
        }
    }
    if (message.isNotEmpty()) {
        if (args["error_into"] != null) run.values[text(args["error_into"])] = message
        return@answered if (args.containsKey("or")) args["or"] else error(message)
    }
    return@answered at.toDouble()
}

// A failed answer: its status into error_status, its text (or the status in words) into the state `error_into`
// names; then the `or` value, else an error carrying that text.
suspend fun UiScope.httpFailed(args: Map<String, Any?>, response: HttpResponse): Any? {
    val message = response.bodyAsText().ifEmpty { response.status.description }
    run.values["error_status"] = response.status.value.toDouble()
    if (args["error_into"] != null) run.values[text(args["error_into"])] = message
    return if (args.containsKey("or")) args["or"] else error(message)
}
