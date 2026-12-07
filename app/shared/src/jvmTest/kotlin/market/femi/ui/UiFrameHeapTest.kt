package market.femi.ui

import com.russhwolf.settings.PreferencesSettings
import java.lang.management.ManagementFactory
import java.util.prefs.Preferences
import kotlin.test.Test
import kotlin.test.assertEquals

/** A frame of an answer being written runs the page's own steps, and running them makes nothing: the bytes this
 *  thread takes for 10,000 frames are measured, on the same lines koog.agent.run runs for
 *  on_llm_streaming_frame_received. */
class UiFrameHeapTest {
    @Test
    fun aFrameRunsThePagesStepsAndTakesNoMemory() {
        val kv = PreferencesSettings(Preferences.userRoot().node("ui-frame-${System.nanoTime()}"))
        val run = UiRun(State("http://localhost:1", kv), "none", 0, "")
        val flow = kotlinx.coroutines.flow.MutableSharedFlow<Any?>(replay = 8)
        run.values["ai_chunks"] = flow
        run.values["ai_streaming"] = false
        // steps "ai_frame" { if { when = it != null  set { name = "ai_streaming"  value = try_emit(ai_chunks, it) } } }
        val frames =
            listOf(
                UiBlock(
                    "if",
                    emptyList(),
                    listOf(
                        UiAttr("when", UiOp("!=", UiVar("it"), UiNull), 7),
                        UiBlock(
                            "set",
                            emptyList(),
                            listOf(
                                UiAttr("name", UiStr("ai_streaming"), 7),
                                UiAttr("value", UiCall("try_emit", listOf(UiVar("ai_chunks"), UiVar("it"))), 7),
                            ),
                            7,
                        ),
                    ),
                    7,
                ),
            )
        // The lines of callKoogAgentRun for on_llm_streaming_frame_received.
        val made = run.compiledSteps(frames) ?: error("the page's steps for a frame were not compiled")
        val kept = HashMap(run.scope.locals)
        kept["it"] = null
        val scoped = UiScope(run, kept)
        val pieces = arrayOf("The reel", " has", " nine shots.")
        val bean = ManagementFactory.getThreadMXBean() as com.sun.management.ThreadMXBean
        val thread = Thread.currentThread().id
        for (n in 0 until 20000) {
            kept["it"] = pieces[n % 3]
            made(scoped)
        }
        bean.getThreadAllocatedBytes(thread)
        val before = bean.getThreadAllocatedBytes(thread)
        for (n in 0 until 10000) {
            kept["it"] = pieces[n % 3]
            made(scoped)
        }
        val taken = bean.getThreadAllocatedBytes(thread) - before
        // Kotlin's tryEmit alone, to tell the reader's part from the flow's own.
        val alone = kotlinx.coroutines.flow.MutableSharedFlow<Any?>(replay = 8)
        for (n in 0 until 20000) alone.tryEmit(pieces[n % 3])
        val beforeAlone = bean.getThreadAllocatedBytes(thread)
        for (n in 0 until 10000) alone.tryEmit(pieces[n % 3])
        val takenAlone = bean.getThreadAllocatedBytes(thread) - beforeAlone
        println("FRAME HEAP: 10000 frames through the page's steps took $taken bytes; tryEmit alone took $takenAlone bytes")
        assertEquals(true, run.values["ai_streaming"])
        assertEquals(8, flow.replayCache.size)
        assertEquals(pieces[9999 % 3], flow.replayCache.last())
        assertEquals(0L, taken)
    }

    /** A tool event of Koog runs the page's own steps, and running them makes nothing: the lines koog.agent.run runs
     *  for on_tool_call_starting, measured. */
    @Test
    fun aToolEventRunsThePagesStepsAndTakesNoMemory() {
        val kv = PreferencesSettings(Preferences.userRoot().node("ui-tool-${System.nanoTime()}"))
        val run = UiRun(State("http://localhost:1", kv), "none", 0, "")
        run.values["ai_running"] = ""
        // steps "ai_tool_starting" { set { name = "ai_running"  value = tool_name } }
        val starting = listOf(UiBlock("set", emptyList(), listOf(UiAttr("name", UiStr("ai_running"), 7), UiAttr("value", UiVar("tool_name"), 7)), 7))
        val made = run.compiledSteps(starting) ?: error("the page's steps for a tool event were not compiled")
        val kept = HashMap(run.scope.locals)
        kept["tool_name"] = null
        kept["tool_result"] = null
        kept["message"] = null
        val scoped = UiScope(run, kept)
        val tools = arrayOf("look", "grammar", "run")
        val bean = ManagementFactory.getThreadMXBean() as com.sun.management.ThreadMXBean
        val thread = Thread.currentThread().id
        for (n in 0 until 20000) {
            kept["tool_name"] = tools[n % 3]
            made(scoped)
        }
        bean.getThreadAllocatedBytes(thread)
        val before = bean.getThreadAllocatedBytes(thread)
        for (n in 0 until 10000) {
            kept["tool_name"] = tools[n % 3]
            made(scoped)
        }
        val taken = bean.getThreadAllocatedBytes(thread) - before
        println("TOOL HEAP: 10000 tool events through the page's steps took $taken bytes")
        assertEquals(tools[9999 % 3], run.values["ai_running"])
        assertEquals(0L, taken)
    }

    /** A key that is not taken makes nothing: the lines the reader runs for on_preview_key_event, with the page's own
     *  `return`, measured for a letter; Enter is taken and Shift+Enter is not. */
    @OptIn(androidx.compose.ui.InternalComposeUiApi::class)
    @Test
    fun aKeyThatIsNotTakenTakesNoMemory() {
        val kv = PreferencesSettings(Preferences.userRoot().node("ui-key-${System.nanoTime()}"))
        val run = UiRun(State("http://localhost:1", kv), "none", 0, "")
        // return = type(it) == "KeyDown" && (key(it) == "Enter" || key(it) == "NumPadEnter") && !is_shift_pressed(it)
        val answer = run.compile(
            UiOp(
                "&&",
                UiOp(
                    "&&",
                    UiOp("==", UiCall("type", listOf(UiVar("it"))), UiStr("KeyDown")),
                    UiOp("||", UiOp("==", UiCall("key", listOf(UiVar("it"))), UiStr("Enter")), UiOp("==", UiCall("key", listOf(UiVar("it"))), UiStr("NumPadEnter"))),
                ),
                UiNot(UiCall("is_shift_pressed", listOf(UiVar("it")))),
            ),
        )
        val kept = HashMap(run.scope.locals)
        val scoped = UiScope(run, kept)
        val letter = androidx.compose.ui.input.key.KeyEvent(androidx.compose.ui.input.key.Key.A, androidx.compose.ui.input.key.KeyEventType.KeyDown).nativeKeyEvent
        val enter = androidx.compose.ui.input.key.KeyEvent(androidx.compose.ui.input.key.Key.Enter, androidx.compose.ui.input.key.KeyEventType.KeyDown).nativeKeyEvent
        val shiftEnter = androidx.compose.ui.input.key.KeyEvent(androidx.compose.ui.input.key.Key.Enter, androidx.compose.ui.input.key.KeyEventType.KeyDown, isShiftPressed = true).nativeKeyEvent
        val enterUp = androidx.compose.ui.input.key.KeyEvent(androidx.compose.ui.input.key.Key.Enter, androidx.compose.ui.input.key.KeyEventType.KeyUp).nativeKeyEvent
        kept["it"] = enter
        assertEquals(true, truth(answer(scoped)))
        kept["it"] = shiftEnter
        assertEquals(false, truth(answer(scoped)))
        kept["it"] = enterUp
        assertEquals(false, truth(answer(scoped)))
        val bean = ManagementFactory.getThreadMXBean() as com.sun.management.ThreadMXBean
        val thread = Thread.currentThread().id
        var took = false
        for (n in 0 until 20000) {
            kept["it"] = letter
            took = truth(answer(scoped))
        }
        bean.getThreadAllocatedBytes(thread)
        val before = bean.getThreadAllocatedBytes(thread)
        for (n in 0 until 10000) {
            kept["it"] = letter
            took = truth(answer(scoped))
        }
        val taken = bean.getThreadAllocatedBytes(thread) - before
        println("KEY HEAP: 10000 keys that were not taken took $taken bytes")
        assertEquals(false, took)
        assertEquals(0L, taken)
    }

    /** last_scrolled_backward("ai") reads Compose's ScrollState.lastScrolledBackward, and the call makes nothing. */
    @Test
    fun readingLastScrolledBackwardTakesNoMemory() {
        val kv = PreferencesSettings(Preferences.userRoot().node("ui-scrolled-${System.nanoTime()}"))
        val run = UiRun(State("http://localhost:1", kv), "none", 0, "")
        val made = run.compile(UiCall("last_scrolled_backward", listOf(UiStr("ai"))))
        val bean = ManagementFactory.getThreadMXBean() as com.sun.management.ThreadMXBean
        val thread = Thread.currentThread().id
        val scoped = run.scope
        var seen: Any? = null
        for (n in 0 until 20000) seen = made(scoped)
        bean.getThreadAllocatedBytes(thread)
        val before = bean.getThreadAllocatedBytes(thread)
        for (n in 0 until 10000) seen = made(scoped)
        val taken = bean.getThreadAllocatedBytes(thread) - before
        println("SCROLLED HEAP: 10000 readings of last_scrolled_backward took $taken bytes")
        assertEquals(false, seen)
        assertEquals(0L, taken)
    }
}
