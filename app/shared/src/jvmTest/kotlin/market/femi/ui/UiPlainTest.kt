package market.femi.ui

import com.russhwolf.settings.PreferencesSettings
import java.util.prefs.Preferences
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith

/** A body that only sets values runs on plain copies and leaves the screen's values as the steps wrote them. */
class UiPlainTest {
    private fun run(): UiRun {
        val kv = PreferencesSettings(Preferences.userRoot().node("ui-plain-${System.nanoTime()}"))
        return UiRun(State("http://localhost:1", kv), "none", 0, "")
    }

    private fun block(kind: String, vararg body: UiNode): UiBlock = UiBlock(kind, emptyList(), body.toList(), 7)

    private fun attr(name: String, expr: UiExpr): UiAttr = UiAttr(name, expr, 7)

    private fun set(name: String, value: UiExpr): UiBlock = block("set", attr("name", UiStr(name)), attr("value", value))

    private fun loop(name: String, over: UiExpr, vararg body: UiNode): UiBlock =
        block("for", attr("over", over), attr("as", UiStr(name)), *body)

    @Test
    fun aLoopLocalGivesBackTheScreenValueItShadowed() {
        val run = run()
        run.values["i"] = "screen"
        run.values["seen"] = 0.0
        run.scope.stepsNow(listOf(
            loop("i", UiList(listOf(UiNum(1.0), UiNum(2.0))), set("seen", UiOp("+", UiVar("seen"), UiVar("i")))),
            set("after", UiVar("i")),
        ))
        assertEquals(3.0, run.values["seen"])
        assertEquals("screen", run.values["after"])
        assertEquals("screen", run.values["i"])
    }

    @Test
    fun aSetOfALoopLocalsNameWritesTheScreenValue() {
        val run = run()
        run.values["i"] = "screen"
        run.scope.stepsNow(listOf(loop("i", UiList(listOf(UiNum(1.0))), set("i", UiStr("set")), set("inside", UiVar("i")))))
        assertEquals("set", run.values["i"])
        assertEquals(1.0, run.values["inside"])
    }

    @Test
    fun anEventsLocalIsReadAndAnErrorKeepsWhatWasSet() {
        val run = run()
        run.values["n"] = 1.0
        val scope = run.scope.with("it", 5.0)
        val body = listOf(set("n", UiOp("+", UiVar("n"), UiVar("it"))), set("broken", UiVar("nothing")))
        val error = assertFailsWith<IllegalStateException> { scope.stepsNow(body) }
        assertEquals("no value named nothing", error.message)
        assertEquals(6.0, run.values["n"])
        assertEquals(false, run.values.containsKey("broken"))
        assertEquals(false, run.values.containsKey("it"))
    }

    @Test
    fun aNameSetThenReadInOneBodyIsItsNewValue() {
        val run = run()
        run.scope.stepsNow(listOf(set("a", UiNum(2.0)), set("b", UiOp("*", UiVar("a"), UiNum(3.0))), set("a", UiNum(9.0))))
        assertEquals(9.0, run.values["a"])
        assertEquals(6.0, run.values["b"])
    }
}
