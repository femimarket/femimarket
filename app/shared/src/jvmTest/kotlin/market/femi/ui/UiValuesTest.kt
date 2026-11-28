package market.femi.ui

import androidx.compose.material3.Text
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.runComposeUiTest
import com.russhwolf.settings.PreferencesSettings
import java.util.prefs.Preferences
import kotlin.test.Test
import kotlin.test.assertEquals

/** A screen's values redraw what reads them, and `append` leaves every older list as it was. */
class UiValuesTest {
    private fun run(): UiRun {
        val kv = PreferencesSettings(Preferences.userRoot().node("ui-values-${System.nanoTime()}"))
        return UiRun(State("http://localhost:1", kv), "none", 0, "")
    }

    @OptIn(ExperimentalTestApi::class)
    @Test
    fun aSetRedrawsWhatReadsTheValue() = runComposeUiTest {
        val values = UiValues()
        values["name"] = "Ada"
        setContent {
            Text("name ${values["name"]}")
            Text("later ${values["later"]}")
        }
        onNodeWithText("name Ada").assertExists()
        onNodeWithText("later null").assertExists()
        runOnIdle {
            values["name"] = "Grace"
            values["later"] = "here"
        }
        onNodeWithText("name Grace").assertExists()
        onNodeWithText("later here").assertExists()
    }

    @Test
    fun appendLeavesOlderListsAsTheyWere() {
        val scope = run().scope
        val empty = listOf<Any?>()
        val one = scope.call("append", listOf(empty, 1.0)) as List<*>
        val two = scope.call("append", listOf(one, 2.0)) as List<*>
        val three = scope.call("append", listOf(two, 3.0)) as List<*>
        // Appending to an older list again copies it, so the newer one keeps its own third item.
        val other = scope.call("append", listOf(two, 9.0)) as List<*>
        assertEquals(listOf<Any?>(), empty)
        assertEquals(listOf<Any?>(1.0), one)
        assertEquals(listOf<Any?>(1.0, 2.0), two)
        assertEquals(listOf<Any?>(1.0, 2.0, 3.0), three)
        assertEquals(listOf<Any?>(1.0, 2.0, 9.0), other)
        assertEquals(listOf<Any?>(2.0, 3.0), scope.call("slice", listOf(three, 1.0, 3.0)))
    }
}
