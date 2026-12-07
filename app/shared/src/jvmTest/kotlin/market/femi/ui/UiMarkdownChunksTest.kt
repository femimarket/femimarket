package market.femi.ui

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.runComposeUiTest
import com.russhwolf.settings.PreferencesSettings
import java.util.prefs.Preferences
import kotlin.test.Test
import kotlin.test.assertEquals

/** markdown { chunks }: pieces of text put into a flow are drawn as one formatted text, the ones that came before the
 *  part was on screen and the ones that come while it is. */
@OptIn(ExperimentalTestApi::class)
class UiMarkdownChunksTest {
    @Test
    fun piecesInAFlowAreDrawnAsOneFormattedText() = runComposeUiTest {
        val kv = PreferencesSettings(Preferences.userRoot().node("ui-chunks-${System.nanoTime()}"))
        val run = UiRun(State("http://localhost:1", kv), "none", 0, "")
        val flow = kotlinx.coroutines.flow.MutableSharedFlow<Any?>(replay = 100)
        run.values["ai_chunks"] = flow
        // Two pieces come before the part is drawn, and the bold words are split across them.
        flow.tryEmit("The reel has **ni")
        flow.tryEmit("ne shots**.")
        setContent { DrawMarkdown(run.scope, UiBlock("markdown", emptyList(), listOf(UiAttr("chunks", UiVar("ai_chunks"), 7)), 7)) }
        waitUntil(timeoutMillis = 5000) { onAllNodes(hasText("The reel has nine shots.", substring = true)).fetchSemanticsNodes().isNotEmpty() }
        // A third piece comes while the part is on screen.
        runOnIdle { flow.tryEmit("\n\n- Longest: shot 2") }
        waitUntil(timeoutMillis = 5000) { onAllNodes(hasText("Longest: shot 2", substring = true)).fetchSemanticsNodes().isNotEmpty() }
        assertEquals(1, onAllNodes(hasText("The reel has nine shots.", substring = true)).fetchSemanticsNodes().size)
        assertEquals(0, onAllNodes(hasText("**", substring = true)).fetchSemanticsNodes().size)
    }
}
