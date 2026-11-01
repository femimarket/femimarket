package market.femi.ui

import io.ktor.client.request.get
import io.ktor.client.request.header
import io.ktor.client.request.parameter
import io.ktor.client.request.post
import io.ktor.client.request.setBody
import io.ktor.client.statement.HttpResponse
import io.ktor.client.statement.bodyAsText
import io.ktor.client.statement.readRawBytes
import io.ktor.http.HttpHeaders
import io.ktor.http.isSuccess
import kotlin.io.encoding.Base64
import kotlinx.datetime.number
import kotlinx.datetime.plus

val CALLS: Map<String, suspend UiScope.(UiBlock, Map<String, Any?>) -> Any?> =
    mapOf(
        "http.text" to { block, args -> callHttpText(block, args) },
        "http.post" to { _, args -> callHttpPost(args) },
        "http.bytes" to { block, args -> callHttpBytes(block, args) },
        "audio.play" to { _, args -> run.state.audio.play(text(args["url"])) },
        "audio.pause" to { _, _ -> run.state.audio.pause() },
        "audio.seek" to { _, args -> run.state.audio.seek(number(args["seconds"])) },
    )

fun basicHeader(args: Map<String, Any?>): String {
    val basic = if (args["basic"] == null) "" else text(args["basic"])
    return if (basic.isEmpty()) "" else "Basic ${Base64.encode(basic.encodeToByteArray())}"
}

suspend fun UiScope.callHttpText(block: UiBlock, args: Map<String, Any?>): Any? {
    val url = text(args["url"])
    val response =
        run.state.http.client.get(url) {
            if (basicHeader(args).isNotEmpty()) header(HttpHeaders.Authorization, basicHeader(args))
        }
    val headerInto = block.attr("header_into")
    if (headerInto != null)
        run.values[text(eval(headerInto))] = response.headers[text(args["header"])] ?: ""
    return if (response.status.isSuccess()) response.bodyAsText()
    else httpFailed(args, response)
}

suspend fun UiScope.callHttpPost(args: Map<String, Any?>): Any? {
    val url = text(args["url"])
    val body = args["body"]
    val response =
        run.state.http.client.post(url) {
            if (basicHeader(args).isNotEmpty()) header(HttpHeaders.Authorization, basicHeader(args))
            if (args["password"] != null) header("password", text(args["password"]))
            setBody(if (body is ByteArray) body else text(body).encodeToByteArray())
        }
    return if (response.status.isSuccess()) response.bodyAsText()
    else httpFailed(args, response)
}

suspend fun UiScope.callHttpBytes(block: UiBlock, args: Map<String, Any?>): Any? {
    val url = text(args["url"])
    val response =
        run.state.http.client.get(url) {
            if (basicHeader(args).isNotEmpty()) header(HttpHeaders.Authorization, basicHeader(args))
            for ((key, value) in args) if (key !in HTTP_OWN_ARGUMENTS) parameter(key, text(value))
        }
    val headerInto = block.attr("header_into")
    if (headerInto != null)
        run.values[text(eval(headerInto))] = response.headers[text(args["header"])] ?: ""
    if (!response.status.isSuccess()) return httpFailed(args, response)
    // With `as`, the answer is rows of the record the page declared under that name.
    val record = block.attr("as") ?: return response.readRawBytes()
    return UiRows(response.readRawBytes(), run.records[block.literal("as")] ?: error("no record named ${text(eval(record))}"))
}

// A failed answer: its status into error_status, its text (or the status in words) into the state `error_into`
// names; then the `or` value, else an error carrying that text.
suspend fun UiScope.httpFailed(args: Map<String, Any?>, response: HttpResponse): Any? {
    val message = response.bodyAsText().ifEmpty { response.status.description }
    run.values["error_status"] = response.status.value.toDouble()
    if (args["error_into"] != null) run.values[text(args["error_into"])] = message
    return if (args.containsKey("or")) args["or"] else error(message)
}
