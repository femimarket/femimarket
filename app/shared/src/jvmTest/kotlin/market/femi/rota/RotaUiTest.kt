//package market.femi.rota
//
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.ui.graphics.Color
//import androidx.compose.ui.graphics.toAwtImage
//import androidx.compose.ui.semantics.SemanticsActions
//import androidx.compose.ui.test.ExperimentalTestApi
//import androidx.compose.ui.test.SemanticsMatcher
//import androidx.compose.ui.test.captureToImage
//import androidx.compose.ui.test.hasAnyAncestor
//import androidx.compose.ui.test.hasClickAction
//import androidx.compose.ui.test.hasContentDescription
//import androidx.compose.ui.test.hasScrollAction
//import androidx.compose.ui.test.hasSetTextAction
//import androidx.compose.ui.test.hasText
//import androidx.compose.ui.test.isDialog
//import androidx.compose.ui.test.isRoot
//import androidx.compose.ui.test.onAllNodesWithText
//import androidx.compose.ui.test.performClick
//import androidx.compose.ui.test.performScrollToNode
//import androidx.compose.ui.test.performSemanticsAction
//import androidx.compose.ui.test.performTextInput
//import androidx.compose.ui.test.performTextReplacement
//import androidx.compose.ui.test.v2.runDesktopComposeUiTest
//import androidx.compose.ui.test.waitUntilAtLeastOneExists
//import com.materialkolor.rememberDynamicColorScheme
//import com.russhwolf.settings.PreferencesSettings
//import io.github.vinceglb.filekit.PlatformFile
//import kotlinx.coroutines.runBlocking
//import market.femi.Router
//import market.femi.State
//import market.femi.UiRoute
//import market.femi.NAMESPACE_ROTA
//import market.femi.carer.rota.clockOf
//import market.femi.chat.chatComments
//import market.femi.models.CHAT_LIST_POST_POST_TYPE_ROTA
//import market.femi.services.ChatService
//import market.femi.services.RealKvService
//import java.io.File
//import java.util.prefs.Preferences
//import javax.imageio.ImageIO
//import kotlin.test.Test
//import kotlin.time.Duration.Companion.hours
//
//@OptIn(ExperimentalTestApi::class)
//class RotaUiTest {
//    @Test
//    fun theRotaPageGeneratesAndTheChatEdits() {
//        val node = Preferences.userRoot().node("market-femi-scratch-rota-landing")
//        node.clear()
//        val out = File(System.getenv("SCRATCH_OUT"))
//        val rotaPassword = File(System.getenv("SCRATCH_PASSWORD_FILE")).readText().trim()
//        val fixtures = File(System.getenv("SCRATCH_FIXTURES"))
//        val rulesText = File(fixtures, "rules.txt").readText()
//        val travelText = File(fixtures, "journeys.txt").readText()
//        val facts = LinkedHashMap<String, Boolean>()
//        try {
//            runDesktopComposeUiTest(width = 1200, height = 800) {
//                val kv = RealKvService(PreferencesSettings(node))
//                kv.apiUrl = "http://127.0.0.1:${System.getenv("SCRATCH_PORT")}"
//                kv.password = ""
//                kv.rotaPassword = ""
//                val state = State(kv = kv)
//                val page = state.rotaApp.rotaGenerateState
//                val view = state.rotaApp.rotaViewState
//                val thread = state.rotaApp.rotaChatThreadState
//                setContent {
//                    val seed = state.theme.seedColor
//                    MaterialTheme(colorScheme = rememberDynamicColorScheme(seedColor = if (seed == null) Color(0xFF6750A4) else seed, isDark = false)) { Router(state) }
//                }
//                var shots = 0
//                val shot = { name: String ->
//                    shots += 1
//                    mainClock.advanceTimeBy(1_200)
//                    waitForIdle()
//                    ImageIO.write(onAllNodes(isRoot())[0].captureToImage().toAwtImage(), "png", File(out, "rota-${shots.toString().padStart(2, '0')}-$name.png"))
//                }
//                val settle = {
//                    mainClock.advanceTimeBy(3_000)
//                    waitForIdle()
//                    Thread.sleep(1_500)
//                    mainClock.advanceTimeBy(1_200)
//                    waitForIdle()
//                }
//                val stack = { state.nav.backStack.map { (it as UiRoute).name } }
//                val field = { onAllNodes(hasSetTextAction() and hasText("Password", substring = true)) }
//                val pane = { right: Boolean ->
//                    val nodes = onAllNodes(hasScrollAction())
//                    val found = nodes.fetchSemanticsNodes()
//                    nodes[found.indices.maxBy { if (right) found[it].boundsInRoot.left else -found[it].boundsInRoot.left }]
//                }
//                val scrollTo = { right: Boolean, text: String ->
//                    pane(right).performScrollToNode(hasText(text, substring = true))
//                    waitForIdle()
//                }
//                val dialogWidth = { onNode(hasText(page.abouts[page.editing]) and hasAnyAncestor(isDialog())).fetchSemanticsNode().boundsInRoot.width }
//
//                state.nav.openUi("splash")
//                waitUntilAtLeastOneExists(hasText("Search apps", substring = true), timeoutMillis = 30_000)
//                waitUntilAtLeastOneExists(hasText("Rota"), timeoutMillis = 30_000)
//                shot("splash")
//                onAllNodesWithText("Rota")[0].performClick()
//                waitUntilAtLeastOneExists(hasText("What this is"), timeoutMillis = 30_000)
//                shot("rota-login")
//                facts["the splash tile opens the HCL rota login, stack ${stack()}"] = stack() == listOf("splash", "rota/login")
//                onNode(hasText("Continue") and hasClickAction()).performClick()
//                waitUntilAtLeastOneExists(hasText("Password", substring = true), timeoutMillis = 10_000)
//                field().fetchSemanticsNodes().size.let { field()[it - 1].performTextInput("not-the-password") }
//                onNode(hasText("Login") and hasClickAction()).performClick()
//                settle()
//                facts["a wrong password logs nobody in"] = state.rotaUserListId.size == 0
//                field().fetchSemanticsNodes().size.let { field()[it - 1].performTextReplacement(rotaPassword) }
//                onNode(hasText("Login") and hasClickAction()).performClick()
//                waitUntil(timeoutMillis = 30_000) { page.loaded }
//                settle()
//                shot("rota-page")
//                facts["the rota password logs in to the rota store only"] = state.rotaUserListId.size > 0 && state.userListId.size == 0 && state.timesheetUserListId.size == 0
//                facts["the login replaced itself with the rota page, stack ${stack()}"] = stack() == listOf("splash", "rota")
//                facts["the page opens with no rotas and no error: '${page.error}'"] = page.results.isEmpty() && page.error.isEmpty()
//                facts["the page is not the chat list"] = onAllNodes(hasContentDescription("New chat")).fetchSemanticsNodes().isEmpty() && onAllNodesWithText("What is this chat about?").fetchSemanticsNodes().isEmpty()
//                facts["a desktop window shows the dials on the left and the rotas pane on the right, with the empty state before the first rota"] = onAllNodesWithText("No rotas yet").fetchSemanticsNodes().size == 1 && onNode(hasText("No rotas yet")).fetchSemanticsNode().boundsInRoot.left > onAllNodesWithText("Strictness", substring = true)[0].fetchSemanticsNode().boundsInRoot.right
//
//                scrollTo(false, "Compute")
//                facts["the page shows the four dials and no day control"] = listOf("Strictness", "Favor", "Lawless", "Compute").all { onAllNodesWithText(it, substring = true).fetchSemanticsNodes().isNotEmpty() } && onAllNodesWithText("Mon").fetchSemanticsNodes().isEmpty()
//                val sliders = onAllNodes(SemanticsMatcher.keyIsDefined(SemanticsActions.SetProgress))
//                sliders[sliders.fetchSemanticsNodes().size - 1].performSemanticsAction(SemanticsActions.SetProgress) { it(2f) }
//                waitForIdle()
//                facts["the compute dial reads 2"] = page.compute == 2f
//
//                scrollTo(false, "Clock records")
//                facts["the three inputs are fields on the page"] = page.inputs.all { onAllNodes(hasText(it) and hasClickAction()).fetchSemanticsNodes().size == 1 }
//                onNode(hasText("Rules") and hasClickAction()).performClick()
//                waitUntil(timeoutMillis = 10_000) { page.editing == 0 }
//                waitForIdle()
//                shot("rules-dialog")
//                facts["a tap on the empty rules field opens its dialog on Upload file, with Write instead beside it"] = !page.writing && onAllNodes(hasText("Upload file") and hasClickAction()).fetchSemanticsNodes().size == 1 && onAllNodes(hasText("Write instead") and hasClickAction()).fetchSemanticsNodes().size == 1
//                val uploadWidth = dialogWidth()
//                onNode(hasText("Write instead") and hasClickAction()).performClick()
//                waitForIdle()
//                onNode(hasSetTextAction() and hasAnyAncestor(isDialog())).performTextInput(rulesText)
//                waitForIdle()
//                shot("rules-writing")
//                facts["the dialog keeps its width when it turns to writing: ${uploadWidth} and ${dialogWidth()}"] = uploadWidth == dialogWidth()
//                onNode(hasText("Done") and hasClickAction()).performClick()
//                waitUntil(timeoutMillis = 10_000) { page.editing == -1 }
//                waitForIdle()
//                facts["the written rules went in as text, shown by their first line and the written-text icon"] = page.texts[0] == rulesText && page.files[0] == "" && onAllNodes(hasContentDescription("Written text")).fetchSemanticsNodes().size == 1 && onAllNodes(hasText(rulesText.lineSequence().first())).fetchSemanticsNodes().isNotEmpty()
//                onNode(hasText("Rules") and hasClickAction()).performClick()
//                waitUntil(timeoutMillis = 10_000) { page.editing == 0 }
//                waitForIdle()
//                facts["a tap on the written rules reopens the dialog on the text"] = page.writing && onAllNodes(hasSetTextAction() and hasAnyAncestor(isDialog())).fetchSemanticsNodes().size == 1
//                onNode(hasText("Done") and hasClickAction()).performClick()
//                waitUntil(timeoutMillis = 10_000) { page.editing == -1 }
//
//                runOnUiThread { runBlocking { page.upload(1, PlatformFile(File(fixtures, "journeys.txt"))) } }
//                waitForIdle()
//                facts["the uploaded travel file went in, shown by its file name and the text-file icon"] = page.texts[1] == travelText && page.files[1] == "journeys.txt" && onAllNodes(hasText("journeys.txt")).fetchSemanticsNodes().isNotEmpty() && onAllNodes(hasContentDescription("Text file")).fetchSemanticsNodes().size == 1
//                onNode(hasText("Travel times and postcodes") and hasClickAction()).performClick()
//                waitUntil(timeoutMillis = 10_000) { page.editing == 1 }
//                waitForIdle()
//                shot("travel-dialog")
//                facts["a tap on the uploaded travel file reopens its dialog on Upload file"] = !page.writing && onAllNodes(hasText("Upload file") and hasClickAction()).fetchSemanticsNodes().size == 1
//                onNode(hasText("Write instead") and hasClickAction()).performClick()
//                waitForIdle()
//                onNode(hasText("Done") and hasClickAction()).performClick()
//                waitUntil(timeoutMillis = 10_000) { page.editing == -1 }
//                waitForIdle()
//                facts["reading the travel file in the dialog leaves it a file"] = page.files[1] == "journeys.txt" && page.texts[1] == travelText
//                scrollTo(false, "Generate")
//                shot("filled-in")
//
//                onNode(hasText("Generate") and hasClickAction()).performClick()
//                waitUntil(timeoutMillis = 180_000) { !page.working && page.results.size >= 2 }
//                settle()
//                shot("two-rotas")
//                println("PROOF generate: ${page.results.size} rotas, error '${page.error}', first '${page.results[0].third.lineSequence().first()}'")
//                facts["Generate with compute 2 made two rotas in one chat, no error: '${page.error}'"] = page.results.size == 2 && page.error.isEmpty() && page.results[0].first == page.results[1].first
//                facts["both rotas are Monday's, the day the rules name, with a cost"] = page.results.all { it.third.lineSequence().first().startsWith("Riverside Care, Monday: cost") }
//                val firstLine = page.results[0].third.lineSequence().first()
//                val row = onAllNodes(hasText(firstLine))[0].fetchSemanticsNode().boundsInRoot
//                val button = onNode(hasText("Generate") and hasClickAction()).fetchSemanticsNode().boundsInRoot
//                facts["on a desktop window the rotas list in the right pane, beside the dials and inputs"] = row.left > button.right
//                val chatId = page.results[0].first
//                val rows = onAllNodes(hasClickAction() and hasText("Rota $chatId")).fetchSemanticsNodes()
//                facts["the rota rows sit 2 dp apart on a container colour, as the care chat's rows do: ${rows.size} rows"] = rows.size == 2 && rows[1].boundsInRoot.top - rows[0].boundsInRoot.bottom in 1.5f..2.5f && onAllNodesWithText("No rotas yet").fetchSemanticsNodes().isEmpty()
//
//                onAllNodes(hasText(firstLine))[0].performClick()
//                waitUntil(timeoutMillis = 30_000) { view.loaded && stack() == listOf("splash", "rota", "rota/view") }
//                settle()
//                shot("rota-view")
//                val blocks = view.timelineDatas.keys.filter { it.second > 0 }
//                println("PROOF view: title '${view.title}', rows ${view.rows}, blocks ${blocks.size}, error '${view.error}'")
//                facts["the rota view draws the three carers as rows"] = view.rows == 3 && view.error.isEmpty()
//                facts["the rota view draws every seat of Monday as a block that ends after it starts"] = blocks.size == 6 && blocks.all { view.timelineDatas.getValue(it).endMs > it.second }
//                facts["the rota view's subtitle is the rota's cost line"] = view.title.startsWith("Riverside Care, Monday: cost") && onAllNodesWithText(view.title).fetchSemanticsNodes().isNotEmpty()
//                facts["every block shows its service user and its times, as the carer rota's blocks do"] = blocks.all { onAllNodesWithText(view.callUsers[view.timelineDatas.getValue(it).id.toInt()]).fetchSemanticsNodes().isNotEmpty() && onAllNodesWithText("${clockOf(it.second / 60_000)}–${clockOf(view.timelineDatas.getValue(it).endMs / 60_000)}").fetchSemanticsNodes().isNotEmpty() }
//                val doubled = view.callUsers.indices.filter { i -> view.callUsers.indices.any { j -> j != i && view.callUsers[j] == view.callUsers[i] && view.callParts[j] == view.callParts[i] && view.callRows[j] != view.callRows[i] && view.callStarts[j] < view.callEnds[i] && view.callStarts[i] < view.callEnds[j] } }
//                facts["the two seats of Mr Hill's morning each carry the other carer's chip"] = doubled.size == 2 && doubled.all { i -> onAllNodes(hasClickAction() and hasText(view.timelineDatas.getValue(view.callRows[doubled.first { it != i }] to 0).label)).fetchSemanticsNodes().isNotEmpty() }
//                facts["every late arrival carries its +minutes badge"] = view.callLates.all { it == 0 || onAllNodesWithText("+${it}m").fetchSemanticsNodes().isNotEmpty() }
//                val early = blocks.filter { it.second >= 7 * 3_600_000 }.minBy { it.second }
//                val earlyRange = "${clockOf(early.second / 60_000)}–${clockOf(view.timelineDatas.getValue(early).endMs / 60_000)}"
//                onAllNodes(hasClickAction() and hasText(earlyRange))[0].performClick()
//                waitForIdle()
//                shot("rota-view-chosen")
//                facts["a tap on a block shows its row with the service user and the times, as the carer rota does"] = view.chosen?.second == early.second && onAllNodesWithText("$earlyRange · double-up").fetchSemanticsNodes().isNotEmpty() && onAllNodesWithText(view.callUsers[view.timelineDatas.getValue(early).id.toInt()]).fetchSemanticsNodes().size > 2
//                onNode(hasContentDescription("Chat")).performClick()
//                waitUntil(timeoutMillis = 30_000) { thread.loaded && thread.title == "Rota $chatId" && thread.messages.size >= 5 }
//                settle()
//                shot("rota-chat")
//                println("PROOF chat: ${thread.messages.size} messages, last '${thread.messages.last().third.take(80)}'")
//                facts["the chat button opens the rota's chat with the opener, the generate line, the engine's answer and both rotas"] = stack() == listOf("splash", "rota", "rota/view", "rota/thread") && thread.messages.size >= 5 && thread.messages.last().third.startsWith("Riverside Care, Monday: cost")
//                for ((message, expected) in listOf(
//                    "edit_rota Mr Ali tea: Beth" to "applied: the change keeps every rule",
//                    "edit_rota Mrs Green morning: Mo" to "Mo is not permitted at Mrs Green\nnothing is changed yet",
//                    "confirm edit_rota Mrs Green morning: Mo" to "applied as the manager confirmed",
//                    "edit_rota Mr Hill lunch: Mo, starts 09:20" to "Mo would be at Mrs Green until 09:30 and at Mr Hill from 09:20\nnothing is changed yet",
//                    "Please could you have a look at the whole rota for Monday and see whether anything could be moved around so that Linda has a quieter morning, Mo gets the lunch calls, Beth takes whatever is left, nobody travels too far between calls, and everyone still gets their breaks on time, thank you very much indeed." to "A change is one short message of up to 280 characters; this one is ",
//                )) {
//                    val before = thread.messages.size
//                    onNode(hasSetTextAction()).performTextInput(message)
//                    onNode(hasContentDescription("Send")).performClick()
//                    waitUntil(timeoutMillis = 60_000) { !thread.sending && thread.messages.size >= before + 2 && thread.messages.last().third.contains(expected) }
//                    settle()
//                }
//                shot("rota-chat-edited")
//                println("PROOF edits: ${thread.messages.size} messages, last '${thread.messages.last().third.take(160).replace("\n", " / ")}'")
//                facts["a chat edit answers in one short message and pastes no rota: ${thread.messages.size} messages"] = thread.messages.size == 15 && thread.messages.takeLast(10).none { it.third.contains("calls 5, blocks used") } && thread.messages[thread.messages.size - 3].third.contains("Mr Hill's lunch call starts at 09:20; the rules allow 12:00 to 13:00") && thread.messages.last().third.endsWith("Say which call goes to whom, like 'Randall M tea: Suruchi Gurung'.")
//                state.nav.goBack()
//                waitUntil(timeoutMillis = 30_000) { stack() == listOf("splash", "rota", "rota/view") }
//                state.nav.goBack()
//                waitUntil(timeoutMillis = 30_000) { stack() == listOf("splash", "rota") && page.loaded && page.results.size == 2 }
//                settle()
//                val changed = page.results.filter { it.third.lineSequence().first().endsWith("changed by hand") }
//                facts["the applied and confirmed changes replaced the chat's latest rota in place, the unconfirmed one did not: ${changed.size} changed rows"] = page.results.size == 2 && changed.size == 1 && changed[0].third.contains("  17:00-17:30  tea  Beth") && changed[0].third.contains("  09:00-09:30  morning  Mo") && !changed[0].third.contains("09:20-09:50")
//
//                scrollTo(false, "Compute")
//                val dials = onAllNodes(SemanticsMatcher.keyIsDefined(SemanticsActions.SetProgress))
//                dials[dials.fetchSemanticsNodes().size - 1].performSemanticsAction(SemanticsActions.SetProgress) { it(1f) }
//                waitForIdle()
//                for (more in 1..30) {
//                    scrollTo(false, "Generate")
//                    onNode(hasText("Generate") and hasClickAction()).performClick()
//                    waitUntil(timeoutMillis = 180_000) { !page.working && page.results.size == 2 + more }
//                }
//                settle()
//                shot("rotas-at-scale")
//                val chats = page.results.map { it.first }.toSet()
//                println("PROOF scale: ${page.results.size} rotas in ${chats.size} chats, error '${page.error}'")
//                facts["30 more generates with compute 1 each made a rota in a chat of its own: 32 rotas, 31 chats"] = page.results.size == 32 && chats.size == 31 && page.error.isEmpty()
//                facts["every rota at scale is Monday's with a cost"] = page.results.all { it.third.lineSequence().first().startsWith("Riverside Care, Monday: cost") }
//                pane(true).performScrollToNode(hasText(page.results.last().third.lineSequence().first()))
//                waitForIdle()
//                shot("rotas-at-scale-bottom")
//            }
//            runDesktopComposeUiTest(width = 400, height = 800) {
//                val kv = RealKvService(PreferencesSettings(node))
//                kv.apiUrl = "http://127.0.0.1:${System.getenv("SCRATCH_PORT")}"
//                val state = State(kv = kv)
//                val page = state.rotaApp.rotaGenerateState
//                val view = state.rotaApp.rotaViewState
//                val thread = state.rotaApp.rotaChatThreadState
//                setContent {
//                    val seed = state.theme.seedColor
//                    MaterialTheme(colorScheme = rememberDynamicColorScheme(seedColor = if (seed == null) Color(0xFF6750A4) else seed, isDark = false)) { Router(state) }
//                }
//                var shots = 20
//                val shot = { name: String ->
//                    shots += 1
//                    mainClock.advanceTimeBy(1_200)
//                    waitForIdle()
//                    ImageIO.write(onAllNodes(isRoot())[0].captureToImage().toAwtImage(), "png", File(out, "rota-${shots.toString().padStart(2, '0')}-$name.png"))
//                }
//                val stack = { state.nav.backStack.map { (it as UiRoute).name } }
//                state.nav.openUi("splash")
//                waitUntilAtLeastOneExists(hasText("Rota"), timeoutMillis = 30_000)
//                shot("phone-splash")
//                onAllNodesWithText("Rota")[0].performClick()
//                waitUntil(timeoutMillis = 30_000) { page.loaded && page.results.size == 32 }
//                mainClock.advanceTimeBy(3_000)
//                waitForIdle()
//                shot("phone-page")
//                facts["the saved rota password logs in again and the login replaces itself, stack ${stack()}"] = stack() == listOf("splash", "rota") && state.rotaUserListId.size > 0
//                facts["a phone has every rota made"] = page.results.size == 32
//                facts["a phone shows the form alone, with no rota rows under it and the rotas icon at the top"] = onAllNodes(hasScrollAction()).fetchSemanticsNodes().size == 1 && onAllNodes(hasClickAction() and hasText("Rota ", substring = true)).fetchSemanticsNodes().isEmpty() && onAllNodes(hasContentDescription("Rotas")).fetchSemanticsNodes().size == 1
//                runOnUiThread { runBlocking { page.upload(0, PlatformFile(File(fixtures, "rules.txt"))); page.upload(1, PlatformFile(File(fixtures, "journeys.txt"))) } }
//                waitForIdle()
//                onAllNodes(hasScrollAction())[0].performScrollToNode(hasText("Generate"))
//                waitForIdle()
//                shot("phone-form-filled")
//                onNode(hasText("Generate") and hasClickAction()).performClick()
//                waitUntil(timeoutMillis = 180_000) { !page.working && page.results.size == 33 && stack() == listOf("splash", "rota", "rota/rotas") }
//                mainClock.advanceTimeBy(3_000)
//                waitForIdle()
//                shot("phone-rotas-after-generate")
//                val firstLine = page.results[0].third.lineSequence().first()
//                facts["Generate on a phone opens the rotas as their own screen with a back arrow, the newest first, stack ${stack()}"] = stack() == listOf("splash", "rota", "rota/rotas") && onAllNodesWithText("Strictness", substring = true).fetchSemanticsNodes().isEmpty() && onAllNodes(hasClickAction() and hasText("Rota ${page.results[0].first}")).fetchSemanticsNodes().isNotEmpty() && onAllNodes(hasContentDescription("Back")).fetchSemanticsNodes().size == 1
//                onNode(hasContentDescription("Back")).performClick()
//                waitUntil(timeoutMillis = 30_000) { stack() == listOf("splash", "rota") && page.loaded }
//                mainClock.advanceTimeBy(3_000)
//                waitForIdle()
//                shot("phone-form-again")
//                facts["back on the rotas screen returns to the form"] = stack() == listOf("splash", "rota") && onAllNodes(hasClickAction() and hasText("Rota ", substring = true)).fetchSemanticsNodes().isEmpty() && onAllNodes(hasContentDescription("Rotas")).fetchSemanticsNodes().size == 1
//                onNode(hasContentDescription("Rotas")).performClick()
//                waitUntil(timeoutMillis = 30_000) { stack() == listOf("splash", "rota", "rota/rotas") && page.results.size == 33 }
//                mainClock.advanceTimeBy(3_000)
//                waitForIdle()
//                shot("phone-rotas")
//                facts["the rotas icon opens the rotas screen"] = onAllNodes(hasClickAction() and hasText(firstLine)).fetchSemanticsNodes().isNotEmpty()
//                onAllNodes(hasClickAction() and hasText(firstLine))[0].performClick()
//                waitUntil(timeoutMillis = 30_000) { view.loaded && stack() == listOf("splash", "rota", "rota/rotas", "rota/view") }
//                mainClock.advanceTimeBy(3_000)
//                waitForIdle()
//                Thread.sleep(1_500)
//                mainClock.advanceTimeBy(1_200)
//                waitForIdle()
//                shot("phone-rota-view")
//                facts["a phone opens a rota as its own page with the carers as rows"] = view.rows == 3 && view.error.isEmpty()
//                onNode(hasContentDescription("Chat")).performClick()
//                waitUntil(timeoutMillis = 30_000) { thread.loaded && thread.messages.isNotEmpty() && stack() == listOf("splash", "rota", "rota/rotas", "rota/view", "rota/thread") }
//                mainClock.advanceTimeBy(3_000)
//                waitForIdle()
//                shot("phone-rota-chat")
//                facts["a phone's chat button opens the rota's chat as its own page"] = thread.messages.size >= 3
//            }
//            for ((name, value) in facts) println("PROOF $name: $value")
//            if (facts.values.any { !it }) error("a rota fact is false: ${facts.filterValues { !it }.keys}")
//        } finally {
//            node.removeNode()
//        }
//    }
//
//    @Test
//    fun aRealRotaForTomorrow() {
//        val node = Preferences.userRoot().node("market-femi-scratch-rota-real")
//        node.clear()
//        val out = File(System.getenv("SCRATCH_OUT"))
//        val rotaPassword = File(System.getenv("SCRATCH_PASSWORD_FILE")).readText().trim()
//        val rules = File(System.getenv("SCRATCH_REAL_RULES"))
//        val travel = File(System.getenv("SCRATCH_REAL_TRAVEL"))
//        val knobs = listOf(
//            listOf(50f, 0f, 0f, 1f),
//            listOf(100f, 0f, 0f, 1f),
//            listOf(0f, 0f, 0f, 1f),
//            listOf(50f, 0f, 100f, 1f),
//            listOf(50f, 0f, 0f, 4f),
//        )
//        try {
//            runDesktopComposeUiTest(width = 1200, height = 800, testTimeout = 3.hours) {
//                val kv = RealKvService(PreferencesSettings(node))
//                kv.apiUrl = "http://127.0.0.1:${System.getenv("SCRATCH_PORT")}"
//                kv.rotaPassword = rotaPassword
//                val state = State(kv = kv)
//                val page = state.rotaApp.rotaGenerateState
//                val view = state.rotaApp.rotaViewState
//                setContent {
//                    val seed = state.theme.seedColor
//                    MaterialTheme(colorScheme = rememberDynamicColorScheme(seedColor = if (seed == null) Color(0xFF6750A4) else seed, isDark = false)) { Router(state) }
//                }
//                var shots = 40
//                val shot = { name: String ->
//                    shots += 1
//                    mainClock.advanceTimeBy(1_200)
//                    waitForIdle()
//                    ImageIO.write(onAllNodes(isRoot())[0].captureToImage().toAwtImage(), "png", File(out, "rota-${shots.toString().padStart(2, '0')}-$name.png"))
//                }
//                state.nav.openUi("rota")
//                waitUntil(timeoutMillis = 60_000) { page.loaded }
//                runOnUiThread { runBlocking { page.upload(0, PlatformFile(rules)); page.upload(1, PlatformFile(travel)) } }
//                waitForIdle()
//                shot("real-inputs")
//                for ((run, knob) in knobs.withIndex()) {
//                    runOnUiThread {
//                        page.strictness = knob[0]
//                        page.favor = knob[1]
//                        page.lawless = knob[2]
//                        page.compute = knob[3]
//                        page.error = ""
//                    }
//                    waitForIdle()
//                    val before = page.results.size
//                    val posts = runBlocking { state.chat.listPost(namespace = NAMESPACE_ROTA, userId = state.rotaUserListId.id().toLong(), postType = CHAT_LIST_POST_POST_TYPE_ROTA, ops = ChatService.ListPost.OPS_USER_ID_EQ or ChatService.ListPost.OPS_POST_TYPE_EQ) }
//                    val newest = if (posts.size == 0) 0L else posts.id(posts.size - 1).toLong()
//                    val started = System.currentTimeMillis()
//                    val forms = onAllNodes(hasScrollAction())
//                    val found = forms.fetchSemanticsNodes()
//                    forms[found.indices.minBy { found[it].boundsInRoot.left }].performScrollToNode(hasText("Generate"))
//                    onNode(hasText("Generate") and hasClickAction()).performClick()
//                    waitUntil(timeoutMillis = 1_800_000) { runOnUiThread { !page.working && (page.error.isNotEmpty() || (page.results.size > 0 && page.results[0].first > newest)) } }
//                    val rotas = runOnUiThread {
//                        var count = 0
//                        while (page.error.isEmpty() && count < page.results.size && page.results[count].first == page.results[0].first) count += 1
//                        count
//                    }
//                    waitUntil(timeoutMillis = 60_000) { page.results.size >= before + rotas }
//                    mainClock.advanceTimeBy(3_000)
//                    waitForIdle()
//                    println("REAL run ${run + 1}: strictness ${knob[0].toInt()}, favor ${knob[1].toInt()}, lawless ${knob[2].toInt()}, compute ${knob[3].toInt()}: ${(System.currentTimeMillis() - started) / 1000} s, $rotas rotas, error '${page.error}'")
//                    for (index in 0 until rotas) println("REAL run ${run + 1} rota: ${page.results[index].third.lines().take(2).joinToString(" | ")}")
//                    val chats = runBlocking { state.chat.listPost(namespace = NAMESPACE_ROTA, userId = state.rotaUserListId.id().toLong(), postType = CHAT_LIST_POST_POST_TYPE_ROTA, ops = ChatService.ListPost.OPS_USER_ID_EQ or ChatService.ListPost.OPS_POST_TYPE_EQ) }
//                    val chat = chats.id(chats.size - 1).toLong()
//                    if (chat > newest) {
//                        val comments = runBlocking { chatComments(state, NAMESPACE_ROTA, state.chat.listReply(namespace = NAMESPACE_ROTA, postId = chat, ops = ChatService.ListReply.OPS_POST_ID_EQ), chat.toULong()) }
//                        File(out, "real-run-${run + 1}-chat.txt").writeText(comments.joinToString("\n\n----\n\n") { it.second[1] })
//                        for (comment in comments) println("REAL run ${run + 1} chat $chat: ${comment.second[1].take(300).replace("\n", " / ")}")
//                    }
//                    shot("real-run-${run + 1}")
//                }
//                if (page.results.isNotEmpty()) {
//                    onAllNodes(hasClickAction() and hasText(page.results[0].third.lineSequence().first()))[0].performClick()
//                    waitUntil(timeoutMillis = 60_000) { view.loaded }
//                    mainClock.advanceTimeBy(3_000)
//                    waitForIdle()
//                    shot("real-view")
//                    println("REAL view: ${view.title}, rows ${view.rows}, blocks ${view.timelineDatas.keys.count { it.second > 0 }}, error '${view.error}', no rota '${view.noRota.replace("\n", " / ")}'")
//                }
//            }
//        } finally {
//            node.removeNode()
//        }
//    }
//
//    @Test
//    fun aViewReopens() {
//        val node = Preferences.userRoot().node("market-femi-scratch-rota-view-reopens")
//        node.clear()
//        val rotaPassword = File(System.getenv("SCRATCH_PASSWORD_FILE")).readText().trim()
//        try {
//            runDesktopComposeUiTest(width = 1200, height = 800, testTimeout = 3.hours) {
//                val kv = RealKvService(PreferencesSettings(node))
//                kv.apiUrl = "http://127.0.0.1:${System.getenv("SCRATCH_PORT")}"
//                kv.rotaPassword = rotaPassword
//                val state = State(kv = kv)
//                val page = state.rotaApp.rotaGenerateState
//                val view = state.rotaApp.rotaViewState
//                val thread = state.rotaApp.rotaChatThreadState
//                val stack = { state.nav.backStack.map { (it as UiRoute).name } }
//                val said = { where: String -> println("REOPEN $where: stack ${stack()}, title '${view.title}', loaded ${view.loaded}, cells ${view.timelineDatas.keys.count { it.second > 0 }}, ids ${view.timelineDatas.values.filter { !it.id.startsWith("carer") }.map { it.id.toInt() }.maxOrNull()}, users ${view.callUsers.size}, rows ${view.rows}, error '${view.error}'") }
//                setContent {
//                    val seed = state.theme.seedColor
//                    MaterialTheme(colorScheme = rememberDynamicColorScheme(seedColor = if (seed == null) Color(0xFF6750A4) else seed, isDark = false)) { Router(state) }
//                }
//                try {
//                    state.nav.openUi("rota")
//                    waitUntil(timeoutMillis = 60_000) { page.loaded && page.results.isNotEmpty() }
//                    val row = page.results.first { it.third.lineSequence().first().endsWith("changed by hand") }.third.lineSequence().first()
//                    println("REOPEN rows: ${page.results.map { it.third.lineSequence().first() }}")
//                    onAllNodes(hasClickAction() and hasText(row))[0].performClick()
//                    waitUntil(timeoutMillis = 60_000) { view.loaded && view.title.endsWith("changed by hand") }
//                    mainClock.advanceTimeBy(1_000)
//                    waitForIdle()
//                    said("first open")
//                    onNode(hasContentDescription("Chat")).performClick()
//                    waitUntil(timeoutMillis = 60_000) { thread.loaded && thread.messages.size >= 4 }
//                    said("chat open")
//                    state.nav.goBack()
//                    waitUntil(timeoutMillis = 30_000) { stack().last() == "rota/view" }
//                    mainClock.advanceTimeBy(1_000)
//                    waitForIdle()
//                    said("back to view")
//                    state.nav.goBack()
//                    waitUntil(timeoutMillis = 60_000) { runOnUiThread { stack().last() == "rota" && page.loaded } }
//                    mainClock.advanceTimeBy(1_000)
//                    waitForIdle()
//                    said("back to page")
//                    val shown = runBlocking { chatComments(state, NAMESPACE_ROTA, state.chat.listReply(namespace = NAMESPACE_ROTA, postId = page.results[0].first, ops = ChatService.ListReply.OPS_POST_ID_EQ), page.results[0].first.toULong()) }.map { it.second[1] }.first { it.lineSequence().first().contains(": cost ") }
//                    val grown = shown.lines().toMutableList()
//                    grown.add(grown.indexOfFirst { it.endsWith(":") } + 1, "  23:00-23:30  Randall M  evening")
//                    runOnUiThread { view.show(grown.joinToString("\n")) }
//                    waitForIdle()
//                    said("grown by one call")
//                    onAllNodes(hasClickAction() and hasText(row))[0].performClick()
//                    waitUntil(timeoutMillis = 60_000) { view.loaded && view.title.endsWith("changed by hand") }
//                    mainClock.advanceTimeBy(1_000)
//                    waitForIdle()
//                    said("second open")
//                } catch (e: Throwable) {
//                    said("at ${e.javaClass.simpleName} ${e.message}")
//                    throw e
//                }
//            }
//        } finally {
//            node.removeNode()
//        }
//    }
//
//    @Test
//    fun aRealChatEdit() {
//        val node = Preferences.userRoot().node("market-femi-scratch-rota-real-edit")
//        node.clear()
//        val out = File(System.getenv("SCRATCH_OUT"))
//        val rotaPassword = File(System.getenv("SCRATCH_PASSWORD_FILE")).readText().trim()
//        val rules = File(System.getenv("SCRATCH_REAL_RULES"))
//        val travel = File(System.getenv("SCRATCH_REAL_TRAVEL"))
//        val facts = LinkedHashMap<String, Boolean>()
//        try {
//            runDesktopComposeUiTest(width = 1200, height = 800, testTimeout = 3.hours) {
//                val kv = RealKvService(PreferencesSettings(node))
//                kv.apiUrl = "http://127.0.0.1:${System.getenv("SCRATCH_PORT")}"
//                kv.rotaPassword = rotaPassword
//                val state = State(kv = kv)
//                val page = state.rotaApp.rotaGenerateState
//                val view = state.rotaApp.rotaViewState
//                val thread = state.rotaApp.rotaChatThreadState
//                val stack = { state.nav.backStack.map { (it as UiRoute).name } }
//                setContent {
//                    val seed = state.theme.seedColor
//                    MaterialTheme(colorScheme = rememberDynamicColorScheme(seedColor = if (seed == null) Color(0xFF6750A4) else seed, isDark = false)) { Router(state) }
//                }
//                var shots = 60
//                val shot = { name: String ->
//                    shots += 1
//                    mainClock.advanceTimeBy(1_200)
//                    waitForIdle()
//                    ImageIO.write(onAllNodes(isRoot())[0].captureToImage().toAwtImage(), "png", File(out, "rota-${shots.toString().padStart(2, '0')}-$name.png"))
//                }
//                state.nav.openUi("rota")
//                waitUntil(timeoutMillis = 60_000) { page.loaded }
//                runOnUiThread { runBlocking { page.upload(0, PlatformFile(rules)); page.upload(1, PlatformFile(travel)) } }
//                waitForIdle()
//                runOnUiThread {
//                    page.strictness = 50f
//                    page.favor = 0f
//                    page.lawless = 0f
//                    page.compute = 1f
//                    page.error = ""
//                }
//                waitForIdle()
//                val forms = onAllNodes(hasScrollAction())
//                val found = forms.fetchSemanticsNodes()
//                forms[found.indices.minBy { found[it].boundsInRoot.left }].performScrollToNode(hasText("Generate"))
//                onNode(hasText("Generate") and hasClickAction()).performClick()
//                waitUntil(timeoutMillis = 1_800_000) { runOnUiThread { !page.working && (page.error.isNotEmpty() || page.results.isNotEmpty()) } }
//                mainClock.advanceTimeBy(3_000)
//                waitForIdle()
//                println("REAL edit generate: ${page.results.size} rotas, error '${page.error}', first '${if (page.results.isEmpty()) "" else page.results[0].third.lineSequence().first()}'")
//                facts["the real model made a rota to edit: '${page.error}'"] = page.error.isEmpty() && page.results.isNotEmpty() && page.results[0].third.contains(": cost ")
//                shot("real-edit-generated")
//                val chatId = page.results[0].first
//                val latest = {
//                    val comments = runBlocking { chatComments(state, NAMESPACE_ROTA, state.chat.listReply(namespace = NAMESPACE_ROTA, postId = chatId, ops = ChatService.ListReply.OPS_POST_ID_EQ), chatId.toULong()) }
//                    File(out, "real-edit-chat.txt").writeText(comments.joinToString("\n\n----\n\n") { it.second[1] })
//                    comments.map { it.second[1] }.filter { it.lineSequence().first().contains(": cost ") }.last()
//                }
//                onAllNodes(hasClickAction() and hasText(page.results[0].third.lineSequence().first()))[0].performClick()
//                waitUntil(timeoutMillis = 60_000) { view.loaded }
//                onNode(hasContentDescription("Chat")).performClick()
//                waitUntil(timeoutMillis = 60_000) { thread.loaded && thread.title == "Rota $chatId" && thread.messages.size >= 4 }
//                val sinceGenerate = thread.messages.size
//                val say = { text: String ->
//                    val before = thread.messages.size
//                    onNode(hasSetTextAction()).performTextInput(text)
//                    onNode(hasContentDescription("Send")).performClick()
//                    waitUntil(timeoutMillis = 900_000) { runOnUiThread { !thread.sending && thread.messages.size >= before + 2 && thread.messages.last().third.isNotEmpty() } }
//                    mainClock.advanceTimeBy(3_000)
//                    waitForIdle()
//                    println("REAL edit manager: $text")
//                    println("REAL edit assistant: ${thread.messages.last().third.take(600).replace("\n", " / ")}")
//                }
//                for ((sentence, expected) in listOf(
//                    "Please give Randall M's tea call to Suruchi Gurung instead." to Regex("Randall M:\n(  .*\n)*  [0-9:+-]+  tea  Suruchi Gurung"),
//                    "Now move Randall M's morning call to Minhaz Koli." to Regex("Randall M:\n(  .*\n)*  [0-9:+-]+  morning  Minhaz Koli"),
//                )) {
//                    say(sentence)
//                    var rota = latest()
//                    val askedFirst = !expected.containsMatchIn(rota)
//                    if (askedFirst) {
//                        say("Yes, go ahead anyway.")
//                        rota = latest()
//                    }
//                    println("REAL edit applied after ${if (askedFirst) "confirmation" else "one message"}: ${expected.containsMatchIn(rota)}")
//                    facts["'$sentence' ended in the rota on the rota page${if (askedFirst) " after the manager confirmed" else ""}"] = expected.containsMatchIn(rota)
//                }
//                val twoLunch = Regex("James Crane:\n(  .*\n)*  [0-9:+-]+  lunch  .*Basanti Moktan")
//                val twoEvening = Regex("James Crane:\n(  .*\n)*  [0-9:+-]+  evening  .*Aramide Akinyemi")
//                say("Give James Crane's lunch call to Basanti Moktan and his evening call to Aramide Akinyemi.")
//                var two = latest()
//                var confirmations = 0
//                while (!(twoLunch.containsMatchIn(two) && twoEvening.containsMatchIn(two)) && thread.messages.last().third.contains('?') && confirmations < 3) {
//                    say("Yes, go ahead anyway.")
//                    two = latest()
//                    confirmations += 1
//                }
//                println("REAL edit two changes in one sentence: lunch ${twoLunch.containsMatchIn(two)}, evening ${twoEvening.containsMatchIn(two)}")
//                facts["two changes in one sentence both ended in the rota"] = twoLunch.containsMatchIn(two) && twoEvening.containsMatchIn(two)
//                val glory = Regex("Randall M:\n(  .*\n)*  [0-9:+-]+  morning  Glory Effiong")
//                say("Move Randal M's mornin call to Glory Efiong.")
//                var spelt = latest()
//                val speltAnswers = StringBuilder(thread.messages.last().third)
//                if (!glory.containsMatchIn(spelt)) {
//                    say("Yes, go ahead anyway.")
//                    spelt = latest()
//                    speltAnswers.append(thread.messages.last().third)
//                }
//                println("REAL edit misspelt names: applied ${glory.containsMatchIn(spelt)}, unknown-name answer ${speltAnswers.contains("no care worker named")}")
//                facts["a misspelt service user and care worker were read as the real names and the change ended in the rota"] = glory.containsMatchIn(spelt) && !speltAnswers.contains("no care worker named")
//                say("Undo that.")
//                val undone = latest()
//                val undoAnswer = thread.messages.last().third
//                println("REAL edit undo: Glory still on Randall M's morning ${glory.containsMatchIn(undone)}, asked ${undoAnswer.contains('?')}")
//                facts["'Undo that.' either put Randall M's morning call back or asked whom to give it to"] = !glory.containsMatchIn(undone) || undoAnswer.contains('?')
//                for (loose in listOf("Can you move things around a bit for Randall tomorrow?", "asdf qwer zxcv")) {
//                    val before = latest()
//                    say(loose)
//                    val after = latest()
//                    val answer = thread.messages.last().third
//                    println("REAL edit loose '$loose': rota unchanged ${after == before}, asked ${answer.contains('?')}")
//                    facts["'$loose' changed nothing and was answered with a question"] = after == before && answer.contains('?')
//                }
//                val beforeLong = latest()
//                say("Please could you have a look at the whole rota for Saturday and see whether anything could be moved around so that Suruchi has a quieter morning, Minhaz gets the lunch calls, Glory takes whatever is left, nobody travels too far between calls, and everyone still gets their breaks on time, thank you very much indeed.")
//                val longAnswer = thread.messages.last().third
//                println("REAL edit over the cap: '${longAnswer.take(120)}'")
//                facts["a message over the cap was answered by the server with the cap and changed nothing"] = longAnswer.contains("up to 280 characters") && latest() == beforeLong
//                shot("real-edit-chat")
//                facts["no rota text was pasted into the chat by the edits"] = thread.messages.drop(sinceGenerate).none { it.third.contains("uncovered seats") }
//                facts["the change to Minhaz Koli, whom the rules do not permit at Randall M, was applied only after the manager confirmed"] = facts.keys.any { it.contains("Minhaz") && it.contains("confirmed") }
//                state.nav.goBack()
//                waitUntil(timeoutMillis = 30_000) { stack().last() == "rota/view" }
//                state.nav.goBack()
//                waitUntil(timeoutMillis = 60_000) { runOnUiThread { stack().last() == "rota" && page.loaded && page.results.any { it.third.lineSequence().first().endsWith("changed by hand") } } }
//                mainClock.advanceTimeBy(3_000)
//                waitForIdle()
//                shot("real-edit-page")
//                onAllNodes(hasClickAction() and hasText(page.results.first { it.third.lineSequence().first().endsWith("changed by hand") }.third.lineSequence().first()))[0].performClick()
//                waitUntil(timeoutMillis = 60_000) { view.loaded && view.title.endsWith("changed by hand") }
//                mainClock.advanceTimeBy(3_000)
//                waitForIdle()
//                shot("real-edit-view")
//                println("REAL edit view: ${view.title}, rows ${view.rows}, blocks ${view.timelineDatas.keys.count { it.second > 0 }}, error '${view.error}'")
//                facts["the rota page's row and the view show the changed rota"] = view.title.endsWith("changed by hand") && view.error.isEmpty() && view.rows > 0
//                for ((name, value) in facts) println("PROOF $name: $value")
//            }
//            if (facts.values.any { !it }) error("a real edit fact is false: ${facts.filterValues { !it }.keys}")
//        } finally {
//            node.removeNode()
//        }
//    }
//}
//