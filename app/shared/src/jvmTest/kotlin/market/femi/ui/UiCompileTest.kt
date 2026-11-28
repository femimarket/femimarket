package market.femi.ui

import androidx.compose.material3.Text
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.runComposeUiTest
import com.russhwolf.settings.PreferencesSettings
import java.util.prefs.Preferences
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith
import kotlin.test.assertFalse

/** Compiled bodies and expressions do what the step-by-step reader did. */
class UiCompileTest {
    private fun run(): UiRun {
        val kv = PreferencesSettings(Preferences.userRoot().node("ui-compile-${System.nanoTime()}"))
        return UiRun(State("http://localhost:1", kv), "none", 0, "")
    }

    private fun block(kind: String, vararg body: UiNode): UiBlock = UiBlock(kind, emptyList(), body.toList(), 7)

    private fun attr(name: String, expr: UiExpr): UiAttr = UiAttr(name, expr, 7)

    private fun set(name: String, value: UiExpr): UiBlock = block("set", attr("name", UiStr(name)), attr("value", value))

    @Test
    fun aLoopWithIfAndElseSetsWhatItDid() {
        val run = run()
        // x = 0; for i in 0..4: if i % 2 == 0 then x = x + i else x = x - 1
        val body = listOf(
            set("x", UiNum(0.0)),
            block(
                "for",
                attr("over", UiCall("range", listOf(UiNum(0.0), UiNum(5.0)))),
                attr("as", UiStr("i")),
                block(
                    "if",
                    attr("when", UiOp("==", UiOp("%", UiVar("i"), UiNum(2.0)), UiNum(0.0))),
                    set("x", UiOp("+", UiVar("x"), UiVar("i"))),
                    block("else", set("x", UiOp("-", UiVar("x"), UiNum(1.0)))),
                ),
            ),
        )
        run.scope.stepsNow(body)
        assertEquals(4.0, run.values["x"])
        // The loop's local is gone after it.
        assertFalse(run.values.containsKey("i"))
        assertFailsWith<IllegalStateException> { run.scope.eval(UiVar("i")) }
    }

    @Test
    fun aWrongStepFailsOnlyWhenItRuns() {
        val run = run()
        val broken = block("set", attr("value", UiNum(1.0)))
        val never = listOf(block("if", attr("when", UiBool(false)), broken))
        run.scope.stepsNow(never)
        val always = listOf(block("if", attr("when", UiBool(true)), broken))
        val error = assertFailsWith<IllegalStateException> { run.scope.stepsNow(always) }
        assertEquals("set at line 7 has no name", error.message)
    }

    @Test
    fun aRowFieldIsReadFromEachRecord() {
        val run = run()
        val small = UiRecord("small", 2, mapOf("n" to UiField(0, 1, false, false, 0)))
        val big = UiRecord("big", 4, mapOf("n" to UiField(2, 2, false, false, 0)))
        val get = UiGet(UiVar("row"), "n")
        run.values["row"] = UiRows(byteArrayOf(5, 0), small).row(0)
        assertEquals(5.0, run.scope.eval(get))
        run.values["row"] = UiRows(byteArrayOf(0, 0, 1, 1), big).row(0)
        assertEquals(257.0, run.scope.eval(get))
        run.values["row"] = mapOf("n" to "plain")
        assertEquals("plain", run.scope.eval(get))
    }

    @OptIn(ExperimentalTestApi::class)
    @Test
    fun aDrawnNameRedrawsAfterACompiledSet() = runComposeUiTest {
        val run = run()
        run.values["n"] = 1.0
        setContent { Text("n ${text(run.scope.eval(UiVar("n")))}") }
        onNodeWithText("n 1").assertExists()
        runOnIdle { run.scope.stepsNow(listOf(set("n", UiOp("+", UiVar("n"), UiNum(1.0))))) }
        onNodeWithText("n 2").assertExists()
    }
}
