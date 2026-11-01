//package market.femi.rota
//
//import androidx.compose.foundation.gestures.detectTapGestures
//import androidx.compose.foundation.layout.Arrangement
//import androidx.compose.foundation.layout.Column
//import androidx.compose.foundation.layout.Row
//import androidx.compose.foundation.layout.fillMaxSize
//import androidx.compose.foundation.layout.fillMaxWidth
//import androidx.compose.foundation.layout.padding
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.ArrowBack
//import androidx.compose.material.icons.automirrored.filled.Chat
//import androidx.compose.material3.AlertDialog
//import androidx.compose.material3.Badge
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
//import androidx.compose.material3.FloatingActionButton
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.LocalMinimumInteractiveComponentSize
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.Scaffold
//import androidx.compose.material3.SuggestionChip
//import androidx.compose.material3.Text
//import androidx.compose.material3.TextButton
//import androidx.compose.material3.TopAppBar
//import androidx.compose.material3.TopAppBarDefaults
//import androidx.compose.runtime.Composable
//import androidx.compose.runtime.CompositionLocalProvider
//import androidx.compose.runtime.LaunchedEffect
//import androidx.compose.runtime.getValue
//import androidx.compose.runtime.mutableStateListOf
//import androidx.compose.runtime.mutableStateMapOf
//import androidx.compose.runtime.mutableStateOf
//import androidx.compose.runtime.remember
//import androidx.compose.runtime.setValue
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.input.pointer.pointerInput
//import androidx.compose.ui.text.font.FontFamily
//import androidx.compose.ui.text.font.FontWeight
//import androidx.compose.ui.text.style.TextOverflow
//import androidx.compose.ui.unit.Dp
//import androidx.compose.ui.unit.dp
//import kotlin.time.Duration.Companion.hours
//import market.femi.NAMESPACE_ROTA
//import market.femi.State
//import market.femi.Timeline
//import market.femi.TimelineData
//import market.femi.carer.rota.clockOf
//import market.femi.chat.chatComments
//import market.femi.services.ChatService
//import market.femi.services.UserService
//
//class RotaViewState(private val state: State) {
//    var title by mutableStateOf("")
//    var loaded by mutableStateOf(false)
//    var error by mutableStateOf("")
//    var noRota by mutableStateOf("")
//    var rows by mutableStateOf(0)
//    val timelineDatas = mutableStateMapOf<Pair<Int, Int>, TimelineData>()
//    var chosen by mutableStateOf<Pair<Int, Int>?>(null)
//    val callRows = mutableStateListOf<Int>()
//    val callStarts = mutableStateListOf<Int>()
//    val callEnds = mutableStateListOf<Int>()
//    val callUsers = mutableStateListOf<String>()
//    val callParts = mutableStateListOf<String>()
//    val callLates = mutableStateListOf<Int>()
//    val callTaxis = mutableStateListOf<Boolean>()
//    private val parts = listOf("morning", "lunch", "tea", "evening", "night", "block")
//
//    private fun minutesOf(clock: String): Int {
//        val (hours, minutes) = clock.split(":")
//        return hours.toInt() * 60 + minutes.toInt()
//    }
//
//    fun show(text: String) {
//        timelineDatas.clear()
//        callRows.clear()
//        callStarts.clear()
//        callEnds.clear()
//        callUsers.clear()
//        callParts.clear()
//        callLates.clear()
//        callTaxis.clear()
//        chosen = null
//        val lines = text.lines()
//        title = lines[0]
//        noRota = if (lines[0].startsWith("no rota")) text else ""
//        var row = -1
//        var index = 2
//        while (noRota.isEmpty() && index < lines.size) {
//            val line = lines[index]
//            index += 1
//            if (line.isBlank()) continue
//            if (!line.startsWith("  ") && line.endsWith(":")) {
//                var next = index
//                while (next < lines.size && lines[next].isBlank()) next += 1
//                val fields = if (next < lines.size) lines[next].trim().split(Regex(" {2,}")) else emptyList()
//                if (fields.size > 1 && fields[1] in parts) break
//                row += 1
//                timelineDatas[row to 0] = TimelineData(id = "carer-$row", endMs = 0, label = line.dropLast(1))
//                continue
//            }
//            if (row < 0) error("a call line comes before any carer: $line")
//            val fields = line.trim().split(Regex(" {2,}"))
//            val (from, to) = fields[0].split("-")
//            val startMs = minutesOf(from) * 60_000
//            var endMs = minutesOf(to.removeSuffix("+1")) * 60_000
//            if (endMs <= startMs) endMs = 24 * 60 * 60_000
//            var late = 0
//            for (field in fields) if (field.startsWith("late ")) late = field.removePrefix("late ").removeSuffix("m").toInt()
//            timelineDatas[row to startMs] = TimelineData(id = "${callUsers.size}", endMs = endMs, label = "")
//            callRows.add(row)
//            callStarts.add(startMs)
//            callEnds.add(endMs)
//            callUsers.add(fields[1])
//            callParts.add(fields[2])
//            callLates.add(late)
//            callTaxis.add("by taxi" in fields)
//        }
//        rows = row + 1
//    }
//}
//
//object RotaView {
//    @OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
//    @Composable
//    operator fun invoke(state: State, postId: Long, comment: Int) {
//        var notLoggedIn by remember { mutableStateOf(false) }
//        LaunchedEffect(Unit) {
//            if (state.rotaUserListId.size == 0 && state.kv.rotaPassword.isNotEmpty()) state.rotaUserListId = state.user.listId(namespace = NAMESPACE_ROTA, password = state.kv.rotaPassword, ops = UserService.ListId.OPS_PASSWORD_EQ)
//            notLoggedIn = state.rotaUserListId.size == 0
//        }
//        if (notLoggedIn) {
//            AlertDialog(
//                onDismissRequest = {},
//                title = { Text("You are not logged in") },
//                text = { Text("Log in to open this page.") },
//                confirmButton = { TextButton(onClick = { notLoggedIn = false; state.nav.openUi("rota/login") }) { Text("OK") } },
//            )
//        }
//        if (state.rotaUserListId.size == 0) return
//        val view = state.rotaApp.rotaViewState
//        LaunchedEffect(postId, comment) {
//            view.loaded = false
//            try {
//                val replies = state.chat.listReply(namespace = NAMESPACE_ROTA, postId = postId, ops = ChatService.ListReply.OPS_POST_ID_EQ)
//                val comments = chatComments(state, NAMESPACE_ROTA, replies, postId.toULong())
//                view.show(comments[comment].second[1])
//                view.error = ""
//            } catch (e: Exception) {
//                state.logger.e(e) { "[RotaView] ${e.message}" }
//                view.error = e.toString()
//            }
//            view.loaded = true
//        }
//
//        Scaffold(
//            modifier = Modifier.fillMaxSize(),
//            topBar = {
//                TopAppBar(
//                    title = { Text("Rota $postId", maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                    subtitle = { Text(view.title, maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                    navigationIcon = {
//                        if (state.nav.backStack.size > 1) {
//                            IconButton(onClick = { state.nav.goBack() }) {
//                                Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back")
//                            }
//                        }
//                    },
//                    colors = TopAppBarDefaults.topAppBarColors(
//                        containerColor = MaterialTheme.colorScheme.primaryContainer,
//                        titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
//                    ),
//                )
//            },
//            floatingActionButton = {
//                FloatingActionButton(
//                    onClick = { /* state.nav.openRotaChatThread(postId) */ },
//                ) {
//                    Icon(Icons.AutoMirrored.Filled.Chat, contentDescription = "Chat")
//                }
//            },
//        ) { innerPadding ->
//            Column(modifier = Modifier.fillMaxSize().padding(innerPadding)) {
//                if (view.error.isNotEmpty()) Text(view.error, color = MaterialTheme.colorScheme.error, modifier = Modifier.padding(16.dp))
//                if (view.noRota.isNotEmpty()) Text(view.noRota, style = MaterialTheme.typography.bodyLarge, modifier = Modifier.padding(16.dp))
//                if (view.noRota.isEmpty()) Timeline(
//                    cells = view.timelineDatas,
//                    length = 24.hours,
//                    rows = view.rows,
//                    viewFrom = 7.hours,
//                    onSelect = { coord, _ -> view.chosen = coord },
//                    modifier = Modifier.fillMaxWidth().weight(1f),
//                    topLeft = { _, data ->
//                        Text(
//                            text = view.callUsers[data.id.toInt()],
//                            style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.SemiBold),
//                            color = MaterialTheme.colorScheme.onTertiaryContainer,
//                            maxLines = 1,
//                            overflow = TextOverflow.Ellipsis,
//                        )
//                    },
//                    topRight = { _, data ->
//                        val late = view.callLates[data.id.toInt()]
//                        if (late > 0) {
//                            Badge(containerColor = MaterialTheme.colorScheme.error, contentColor = MaterialTheme.colorScheme.onError) {
//                                Text(text = "+${late}m", fontFamily = FontFamily.Monospace)
//                            }
//                        }
//                    },
//                    bottomLeft = { coord, data ->
//                        val index = data.id.toInt()
//                        val partner = (0 until view.callUsers.size).indexOfFirst { it != index && view.callUsers[it] == view.callUsers[index] && view.callParts[it] == view.callParts[index] && view.callRows[it] != view.callRows[index] && view.callStarts[it] < view.callEnds[index] && view.callStarts[index] < view.callEnds[it] }
//                        Column {
//                            Text(
//                                text = "${clockOf(coord.second / 60_000)}–${clockOf(data.endMs / 60_000)}",
//                                style = MaterialTheme.typography.labelSmall.copy(fontFamily = FontFamily.Monospace),
//                                color = MaterialTheme.colorScheme.onTertiaryContainer,
//                                maxLines = 1,
//                            )
//                            if (partner != -1) {
//                                CompositionLocalProvider(LocalMinimumInteractiveComponentSize provides Dp.Unspecified) {
//                                    SuggestionChip(
//                                        onClick = {},
//                                        label = { Text(text = view.timelineDatas.getValue(view.callRows[partner] to 0).label, maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                                    )
//                                }
//                            }
//                        }
//                    },
//                    bottomRight = { _, data ->
//                        if (view.callTaxis[data.id.toInt()]) {
//                            Badge(containerColor = MaterialTheme.colorScheme.tertiary, contentColor = MaterialTheme.colorScheme.onTertiary) {
//                                Text(text = "taxi")
//                            }
//                        }
//                    },
//                    editable = false,
//                )
//                view.chosen?.let { coord ->
//                    view.timelineDatas[coord]?.let { data ->
//                        val index = data.id.toInt()
//                        val partner = (0 until view.callUsers.size).indexOfFirst { it != index && view.callUsers[it] == view.callUsers[index] && view.callParts[it] == view.callParts[index] && view.callRows[it] != view.callRows[index] && view.callStarts[it] < view.callEnds[index] && view.callStarts[index] < view.callEnds[it] }
//                        val startMinute = coord.second / 60_000
//                        Row(
//                            modifier = Modifier
//                                .fillMaxWidth()
//                                .padding(16.dp),
//                            horizontalArrangement = Arrangement.SpaceBetween,
//                        ) {
//                            Column {
//                                Text(view.callUsers[index], style = MaterialTheme.typography.titleMedium)
//                                Text(
//                                    text = "${clockOf(startMinute)}–${clockOf(data.endMs / 60_000)}" +
//                                        if (partner != -1) " · double-up" else "",
//                                    style = MaterialTheme.typography.bodyMedium.copy(fontFamily = FontFamily.Monospace),
//                                )
//                            }
//                            Text(
//                                text = "close",
//                                style = MaterialTheme.typography.labelLarge,
//                                modifier = Modifier.pointerInput(Unit) { detectTapGestures { view.chosen = null } },
//                            )
//                        }
//                    }
//                }
//            }
//        }
//    }
//}
//