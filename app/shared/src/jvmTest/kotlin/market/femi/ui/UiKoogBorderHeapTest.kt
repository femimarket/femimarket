package market.femi.ui

import ai.koog.prompt.dsl.prompt
import ai.koog.prompt.message.Message
import ai.koog.serialization.JSONPrimitive
import ai.koog.serialization.kotlinx.KotlinxSerializer
import ai.koog.serialization.typeToken
import io.github.vinceglb.filekit.FileKit
import java.io.File
import kotlinx.serialization.json.okio.decodeBufferedSourceToSequence
import java.lang.management.ManagementFactory
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertSame

/** Where the reader meets Koog, run as it is: the real koogJson on the result Koog itself makes for a tool that
 *  answers with text, the real store and load of a conversation's table, and the real functions the page reads
 *  Koog's own messages with. */
class UiKoogBorderHeapTest {
    @Test
    fun aTextResultOfAToolReachesThePageAsKoogHoldsIt() {
        // Koog's ToolBase.encodeResult: serializer.encodeToJSONElement(result, resultType).
        val result = KotlinxSerializer().encodeToJSONElement("error: no shot 12 on the reel", typeToken<String>())
        println("TOOL RESULT: Koog holds a text result as ${result::class.qualifiedName}")
        assertSame((result as JSONPrimitive).content, koogJson(result))
        val bean = ManagementFactory.getThreadMXBean() as com.sun.management.ThreadMXBean
        val thread = Thread.currentThread().id
        var seen: Any? = null
        for (n in 0 until 20000) seen = koogJson(result)
        bean.getThreadAllocatedBytes(thread)
        val before = bean.getThreadAllocatedBytes(thread)
        for (n in 0 until 10000) seen = koogJson(result)
        val taken = bean.getThreadAllocatedBytes(thread) - before
        println("TOOL RESULT HEAP: 10000 results through koogJson took $taken bytes")
        assertSame(result.content, seen)
        assertEquals(0L, taken)
    }

    /** The real store and load of KoogFileChatHistoryProvider: what is in the file is each message as Koog serializes it, a line
     *  feed before each; a second run writes only what was said since; and what is read back is what was stored. */
    @Test
    fun savingAndOpeningAChatGoStraightThroughTheFile() = kotlinx.coroutines.runBlocking {
        val home = System.getenv("SCRATCH_HOME") ?: System.getProperty("java.io.tmpdir")
        FileKit.init(filesDir = File(home, "filekit"), cacheDir = File(home, "filekit_cache"))
        val table = "ui-koog-border.${System.nanoTime()}"
        val file = File(home, "filekit/tables/$table")
        val said = prompt("save") {
            user("Make shot 3 two seconds shorter.")
            assistant("Shot 3 is now 4 seconds: \"shorter\", as asked.\nThe reel is 58 seconds.")
            user("And shot 4?")
        }.messages
        // What the web's tableDecode does with a table that is not there: no bytes, in Okio's buffer.
        @OptIn(kotlinx.serialization.ExperimentalSerializationApi::class)
        val none = KoogJson.decodeBufferedSourceToSequence(okio.Buffer().write(ByteArray(0)), Message.serializer(), kotlinx.serialization.json.DecodeSequenceMode.WHITESPACE_SEPARATED).toList()
        assertEquals(0, none.size)
        val first = KoogFileChatHistoryProvider(Tables(), table)
        assertEquals(0, first.load("chat").size)
        first.store("chat", said.take(2))
        assertEquals(said.take(2).joinToString("") { "\n" + KoogJson.encodeToString(Message.serializer(), it) }, file.readText())
        val second = KoogFileChatHistoryProvider(Tables(), table)
        assertEquals(said.take(2).map { KoogJson.encodeToString(Message.serializer(), it) }, second.load("chat").map { KoogJson.encodeToString(Message.serializer(), it) })
        second.store("chat", said)
        assertEquals(said.joinToString("") { "\n" + KoogJson.encodeToString(Message.serializer(), it) }, file.readText())
        assertEquals(said.map { KoogJson.encodeToString(Message.serializer(), it) }, KoogFileChatHistoryProvider(Tables(), table).load("chat").map { KoogJson.encodeToString(Message.serializer(), it) })
        println("SAVE AND OPEN: ${said.size} messages, ${file.length()} bytes in the file, read back the same")
        file.delete()
        Unit
    }

    /** The page reads Koog's own message where it is: each of the seven functions is run as the page runs it, on a
     *  real message and real parts, and the bytes it takes are counted. */
    @Test
    fun readingAFieldOfKoogsMessageMakesNothing() {
        val kv = com.russhwolf.settings.PreferencesSettings(java.util.prefs.Preferences.userRoot().node("ui-koog-${System.nanoTime()}"))
        val scope = UiRun(State("http://localhost:1", kv), "none", 0, "").scope
        val message = listOf<Any?>(prompt("m") { user("Make shot 3 shorter.") }.messages.single())
        val text = listOf<Any?>(ai.koog.prompt.message.MessagePart.Text("Shot 3 is 4 seconds."))
        val call = listOf<Any?>(ai.koog.prompt.message.MessagePart.Tool.Call("toolu_1", "look", "{}"))
        val result = listOf<Any?>(ai.koog.prompt.message.MessagePart.Tool.Result("toolu_1", "look", "error: no shot 12", true))
        assertEquals("User", FUNCTIONS.getValue("role")(scope, message))
        assertEquals(1, (FUNCTIONS.getValue("parts")(scope, message) as List<*>).size)
        assertEquals("Shot 3 is 4 seconds.", FUNCTIONS.getValue("text")(scope, text))
        assertEquals(null, FUNCTIONS.getValue("text")(scope, call))
        assertEquals("look", FUNCTIONS.getValue("tool")(scope, call))
        assertEquals("look", FUNCTIONS.getValue("tool")(scope, result))
        assertEquals(null, FUNCTIONS.getValue("tool")(scope, text))
        assertEquals("{}", FUNCTIONS.getValue("args")(scope, call))
        assertEquals(null, FUNCTIONS.getValue("args")(scope, result))
        assertEquals("error: no shot 12", FUNCTIONS.getValue("output")(scope, result))
        assertEquals(null, FUNCTIONS.getValue("output")(scope, call))
        assertEquals(true, FUNCTIONS.getValue("is_error")(scope, result))
        assertEquals(null, FUNCTIONS.getValue("is_error")(scope, text))
        val bean = ManagementFactory.getThreadMXBean() as com.sun.management.ThreadMXBean
        val thread = Thread.currentThread().id
        val runs = arrayOf("role" to message, "parts" to message, "text" to text, "tool" to call, "args" to call, "output" to result, "is_error" to result)
        var seen: Any? = null
        for ((name, given) in runs) {
            val function = FUNCTIONS.getValue(name)
            for (n in 0 until 20000) seen = function(scope, given)
            bean.getThreadAllocatedBytes(thread)
            val before = bean.getThreadAllocatedBytes(thread)
            for (n in 0 until 10000) seen = function(scope, given)
            val taken = bean.getThreadAllocatedBytes(thread) - before
            // Koog's own field read with no reader around it: what Koog itself makes for it (its Result.output is
            // put together from the result's parts each time it is read).
            val own = given.single()
            var koog: Any? = null
            for (n in 0 until 20000) koog = if (name == "output") (own as ai.koog.prompt.message.MessagePart.Tool.Result).output else null
            val beforeKoog = bean.getThreadAllocatedBytes(thread)
            for (n in 0 until 10000) koog = if (name == "output") (own as ai.koog.prompt.message.MessagePart.Tool.Result).output else null
            val takenKoog = bean.getThreadAllocatedBytes(thread) - beforeKoog
            println("KOOG FIELD HEAP: 10000 readings of $name took $taken bytes; Koog's own field alone took $takenKoog bytes")
            assertEquals(takenKoog, taken, name)
            if (name == "output") assertEquals("error: no shot 12", koog)
        }
        assertEquals(true, seen)
    }

    /** A long conversation with long tool results is read back whole, and in the time a read should take. */
    @Test
    fun aLongConversationIsReadBack() = kotlinx.coroutines.runBlocking {
        val home = System.getenv("SCRATCH_HOME") ?: System.getProperty("java.io.tmpdir")
        FileKit.init(filesDir = File(home, "filekit"), cacheDir = File(home, "filekit_cache"))
        val table = "ui-koog-long.${System.nanoTime()}"
        val long = "storyboard \"reel\" line with a quote, a back\\slash and a new\nline. ".repeat(600)
        val said = prompt("long") {
            for (n in 0 until 8) {
                user("Message $n")
                assistant(long)
            }
        }.messages
        val history = KoogFileChatHistoryProvider(Tables(), table)
        history.load("chat")
        history.store("chat", said)
        val file = File(home, "filekit/tables/$table")
        val started = System.nanoTime()
        val back = KoogFileChatHistoryProvider(Tables(), table).load("chat")
        val millis = (System.nanoTime() - started) / 1_000_000
        println("LONG CHAT: ${said.size} messages, ${file.length()} bytes, read back in $millis ms")
        assertEquals(said.map { KoogJson.encodeToString(Message.serializer(), it) }, back.map { KoogJson.encodeToString(Message.serializer(), it) })
        file.delete()
        Unit
    }

    /** As an Anthropic stream passes through KoogSignatureHttpClient, the signature of the model's thinking is kept
     *  under its block's index, every event still reaches Koog as it came, and a text that only mentions the word
     *  is not taken for a signature. */
    @Test
    fun theSignatureOfTheThinkingIsKeptAsTheStreamPasses() = kotlinx.coroutines.runBlocking {
        val events = listOf(
            """{"type":"message_start","message":{"id":"m","usage":{"input_tokens":2,"cache_creation_input_tokens":310,"cache_read_input_tokens":41000,"output_tokens":1}}}""",
            """{"type":"content_block_start","index":0,"content_block":{"type":"thinking","thinking":""}}""",
            """{"type":"content_block_delta","index":0,"delta":{"type":"thinking_delta","thinking":"Shot 3 is slot 2."}}""",
            """{"type":"content_block_delta","index":0,"delta":{"type":"signature_delta","signature":"EqQB"}}""",
            """{"type":"content_block_delta","index":0,"delta":{"type":"signature_delta","signature":"CkYI"}}""",
            """{"type":"content_block_delta","index":1,"delta":{"type":"text_delta","text":"a signature_delta is an event"}}""",
            """{"type":"content_block_delta","index":1,"delta":{"type":"text_delta","text":"cache_read_input_tokens is a count"}}""",
            """{"type":"message_delta","delta":{"stop_reason":"end_turn"},"usage":{"output_tokens":473}}""",
        )
        val stream = object : ai.koog.http.client.KoogHttpClient {
            override val clientName: String = "test"
            override suspend fun <R : Any> get(path: String, responseType: kotlin.reflect.KClass<R>, parameters: Map<String, String>, headers: Map<String, String>): R = error("not used")
            override suspend fun <T : Any, R : Any> post(path: String, requestBody: T, requestBodyType: kotlin.reflect.KClass<T>, responseType: kotlin.reflect.KClass<R>, parameters: Map<String, String>, headers: Map<String, String>): R = error("not used")
            override fun <T : Any, R : Any, O : Any> sse(path: String, requestBody: T, requestBodyType: kotlin.reflect.KClass<T>, dataFilter: (String?) -> Boolean, decodeStreamingResponse: (String) -> R, processStreamingChunk: (R) -> O?, parameters: Map<String, String>, headers: Map<String, String>): kotlinx.coroutines.flow.Flow<O> =
                kotlinx.coroutines.flow.flow { for (event in events) emit(processStreamingChunk(decodeStreamingResponse(event))!!) }
            override fun <T : Any> lines(path: String, requestBody: T, requestBodyType: kotlin.reflect.KClass<T>, parameters: Map<String, String>, headers: Map<String, String>): kotlinx.coroutines.flow.Flow<String> = error("not used")
            override fun close() {}
        }
        val signatures = HashMap<Int, String>()
        signatures[7] = "left from the request before"
        val passed = ArrayList<String>()
        val usage = HashMap<String, Int>()
        usage["left"] = 1
        KoogSignatureHttpClient(stream, signatures, usage).sse("v1/messages", "body", String::class, { true }, { it }, { it }, emptyMap(), emptyMap()).collect { passed.add(it) }
        assertEquals(events, passed)
        assertEquals(mapOf(0 to "EqQBCkYI"), signatures)
        // The two cache counts of the stream's first event are kept under Koog's own names for them, and a text that
        // only mentions one of the words is not taken for a count.
        assertEquals(mapOf("cacheReadInputTokens" to 41000, "cacheCreationInputTokens" to 310), usage)
        Unit
    }
}
