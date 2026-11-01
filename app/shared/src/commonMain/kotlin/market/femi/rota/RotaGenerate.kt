//package market.femi.rota
//
//import androidx.compose.foundation.clickable
//import androidx.compose.foundation.interaction.MutableInteractionSource
//import androidx.compose.foundation.interaction.PressInteraction
//import androidx.compose.foundation.layout.Arrangement
//import androidx.compose.foundation.layout.Column
//import androidx.compose.foundation.layout.PaddingValues
//import androidx.compose.foundation.layout.consumeWindowInsets
//import androidx.compose.foundation.layout.fillMaxSize
//import androidx.compose.foundation.layout.fillMaxWidth
//import androidx.compose.foundation.layout.padding
//import androidx.compose.foundation.layout.size
//import androidx.compose.foundation.layout.width
//import androidx.compose.foundation.layout.widthIn
//import androidx.compose.foundation.layout.wrapContentWidth
//import androidx.compose.foundation.lazy.LazyColumn
//import androidx.compose.foundation.shape.RoundedCornerShape
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.ArrowBack
//import androidx.compose.material.icons.automirrored.filled.List
//import androidx.compose.material.icons.filled.CalendarMonth
//import androidx.compose.material.icons.filled.Description
//import androidx.compose.material.icons.filled.EditNote
//import androidx.compose.material.icons.filled.UploadFile
//import androidx.compose.material3.AlertDialog
//import androidx.compose.material3.Button
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.LinearProgressIndicator
//import androidx.compose.material3.ListItem
//import androidx.compose.material3.ListItemDefaults
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.OutlinedTextField
//import androidx.compose.material3.Scaffold
//import androidx.compose.material3.Slider
//import androidx.compose.material3.Text
//import androidx.compose.material3.TextButton
//import androidx.compose.material3.TopAppBar
//import androidx.compose.material3.TopAppBarDefaults
//import androidx.compose.material3.adaptive.ExperimentalMaterial3AdaptiveApi
//import androidx.compose.material3.adaptive.layout.AnimatedPane
//import androidx.compose.material3.adaptive.layout.ListDetailPaneScaffold
//import androidx.compose.material3.adaptive.navigation.rememberListDetailPaneScaffoldNavigator
//import androidx.compose.runtime.Composable
//import androidx.compose.runtime.LaunchedEffect
//import androidx.compose.runtime.getValue
//import androidx.compose.runtime.mutableFloatStateOf
//import androidx.compose.runtime.mutableIntStateOf
//import androidx.compose.runtime.mutableStateListOf
//import androidx.compose.runtime.mutableStateOf
//import androidx.compose.runtime.remember
//import androidx.compose.runtime.rememberCoroutineScope
//import androidx.compose.runtime.setValue
//import androidx.compose.ui.Alignment
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.draw.clip
//import androidx.compose.ui.unit.dp
//import androidx.window.core.layout.WindowSizeClass
//import io.github.vinceglb.filekit.FileKit
//import io.github.vinceglb.filekit.PlatformFile
//import io.github.vinceglb.filekit.dialogs.FileKitType
//import io.github.vinceglb.filekit.dialogs.openFilePicker
//import io.github.vinceglb.filekit.name
//import io.github.vinceglb.filekit.readBytes
//import kotlinx.coroutines.launch
//import kotlin.math.roundToInt
//import market.femi.NAMESPACE_ROTA
//import market.femi.State
//import market.femi.chat.CHAT_COMMENT
//import market.femi.chat.CHAT_FIELD
//import market.femi.chat.chatComments
//import market.femi.models.CHAT_LIST_POST_POST_TYPE_ROTA
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CHAT_REPLY
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_CHAT_LIST_POST_RECIPIENT
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_ROTA
//import market.femi.models.GraphListLinkRef
//import market.femi.services.ChatService
//import market.femi.services.GraphService
//import market.femi.services.UserService
//
//class RotaGenerateState(private val state: State) {
//    val namespace = NAMESPACE_ROTA
//    var bots by mutableStateOf(GraphListLinkRef(ByteArray(0)))
//    var strictness by mutableFloatStateOf(50f)
//    var favor by mutableFloatStateOf(0f)
//    var lawless by mutableFloatStateOf(0f)
//    var compute by mutableFloatStateOf(1f)
//    val inputs = listOf("Rules", "Travel times and postcodes", "Clock records")
//    val abouts = listOf(
//        "The provider's rules in words: the carers, the service users and their calls, and the day or days to make rotas for.",
//        "The travel times between the carers and the service users, by car, bike, foot and public transport.",
//        "Each carer's past arrivals, one call per line: arrived at a time, or missed. Favor sets how much they count.",
//    )
//    val texts = mutableStateListOf("", "", "")
//    val files = mutableStateListOf("", "", "")
//    var editing by mutableIntStateOf(-1)
//    var writing by mutableStateOf(false)
//    var working by mutableStateOf(false)
//    var error by mutableStateOf("")
//    var loaded by mutableStateOf(false)
//    var reload by mutableIntStateOf(0)
//    val results = mutableStateListOf<Triple<Long, Int, String>>()
//
//    fun open(index: Int) {
//        writing = files[index].isEmpty() && texts[index].isNotEmpty()
//        editing = index
//    }
//
//    suspend fun upload(index: Int, file: PlatformFile) {
//        texts[index] = file.readBytes().decodeToString()
//        files[index] = file.name
//        writing = false
//        editing = -1
//    }
//
//    suspend fun load(me: ULong) {
//        try {
//            val posts = state.chat.listPost(namespace = namespace, userId = me.toLong(), postType = CHAT_LIST_POST_POST_TYPE_ROTA, ops = ChatService.ListPost.OPS_USER_ID_EQ or ChatService.ListPost.OPS_POST_TYPE_EQ)
//            val replies = state.chat.listReply(namespace = namespace)
//            bots = state.graphService.listLink(namespace = namespace, linkType = GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_ROTA, ops = GraphService.ListLink.OPS_LINK_TYPE_EQ)
//            results.clear()
//            for (index in posts.size - 1 downTo 0) {
//                val comments = chatComments(state, namespace, replies, posts.id(index))
//                for (at in comments.indices.reversed()) {
//                    var fromBot = false
//                    for (bot in 0 until bots.size) if (bots.aId(bot) == comments[at].first) fromBot = true
//                    val text = comments[at].second[1]
//                    val first = text.lineSequence().first()
//                    if (fromBot && (first.contains(": cost ") || first.startsWith("no rota"))) results.add(Triple(posts.id(index).toLong(), at, text))
//                }
//            }
//            error = ""
//        } catch (e: Exception) {
//            state.logger.e(e) { "[RotaGenerate] ${e.message}" }
//            error = e.toString()
//        }
//        loaded = true
//    }
//}
//
//object RotaGenerate {
//    @OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3AdaptiveApi::class)
//    @Composable
//    operator fun invoke(state: State) {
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
//        val page = state.rotaApp.rotaGenerateState
//        val me = state.rotaUserListId.id()
//        val scope = rememberCoroutineScope()
//        val navigator = rememberListDetailPaneScaffoldNavigator<Long>()
//        val wide = navigator.scaffoldDirective.maxHorizontalPartitions > 1
//        LaunchedEffect(page.reload) { page.load(me) }
//        val generate = {
//            scope.launch {
//                page.working = true
//                page.error = ""
//                try {
//                    if (page.bots.size == 0) error("no rota assistant is set up on this server")
//                    val rulesId = state.assetService.createListFile(namespace = page.namespace, bytes = page.texts[0].encodeToByteArray()).id(0).toLong()
//                    val travelId = state.assetService.createListFile(namespace = page.namespace, bytes = page.texts[1].encodeToByteArray()).id(0).toLong()
//                    val recordsId = if (page.texts[2].isBlank()) 0L else state.assetService.createListFile(namespace = page.namespace, bytes = page.texts[2].encodeToByteArray()).id(0).toLong()
//                    val created = state.chat.createListPost(namespace = page.namespace, userId = me.toLong(), postType = CHAT_LIST_POST_POST_TYPE_ROTA, timestamp = 0u).id(0).toLong()
//                    state.graphService.createListLink(namespace = page.namespace, aId = created, bId = page.bots.aId(0).toLong(), linkType = GRAPH_LIST_LINK_LINK_TYPE_CHAT_LIST_POST_RECIPIENT)
//                    val opener = (listOf("Rota $created") + List(10) { "0" } + listOf("", "0")).joinToString(CHAT_FIELD) + CHAT_COMMENT
//                    state.chat.reply(namespace = page.namespace, postId = created, linkType = GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CHAT_REPLY, bytes = opener.encodeToByteArray())
//                    val records = if (recordsId == 0L) "" else ", collate the third as clock records"
//                    val line = "generate: strictness ${page.strictness.roundToInt()}, favor ${page.favor.roundToInt()}, lawless ${page.lawless.roundToInt()}, compute ${page.compute.roundToInt()}. Write the rules file from the first attached text and the travel file from the second$records; make no rota."
//                    val message = (listOf(line, rulesId.toString(), travelId.toString(), recordsId.toString()) + List(7) { "0" } + listOf("", "0")).joinToString(CHAT_FIELD) + CHAT_COMMENT
//                    state.chat.reply(namespace = page.namespace, postId = created, linkType = GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CHAT_REPLY, bytes = message.encodeToByteArray())
//                    state.rotaService.aiRules(namespace = page.namespace, postId = created)
//                    state.rotaService.generate(
//                        namespace = page.namespace,
//                        postId = created,
//                        recordsTextId = recordsId,
//                        strictness = page.strictness.roundToInt().toUByte(),
//                        favor = page.favor.roundToInt().toUByte(),
//                        lawless = page.lawless.roundToInt().toUByte(),
//                        compute = page.compute.roundToInt().toUByte(),
//                    )
//                    if (wide) page.reload += 1 else state.nav.openUi("rota/rotas")
//                } catch (e: Exception) {
//                    state.logger.e(e) { "[RotaGenerate] ${e.message}" }
//                    page.error = e.toString()
//                }
//                page.working = false
//            }
//        }
//        val pick = { index: Int ->
//            scope.launch {
//                val file = FileKit.openFilePicker(type = FileKitType.File("txt", "csv"))
//                if (file != null) page.upload(index, file)
//            }
//        }
//        Scaffold(
//            topBar = {
//                TopAppBar(
//                    title = { Text("Rota") },
//                    actions = {
//                        if (!wide) {
//                            IconButton(onClick = { state.nav.openUi("rota/rotas") }) {
//                                Icon(Icons.AutoMirrored.Filled.List, contentDescription = "Rotas")
//                            }
//                        }
//                    },
//                    colors = TopAppBarDefaults.topAppBarColors(
//                        containerColor = MaterialTheme.colorScheme.primaryContainer,
//                        titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
//                    ),
//                )
//            },
//        ) { padding ->
//            ListDetailPaneScaffold(
//                directive = navigator.scaffoldDirective,
//                value = navigator.scaffoldValue,
//                modifier = Modifier.padding(padding).consumeWindowInsets(padding),
//                listPane = {
//                    AnimatedPane {
//                        LazyColumn(
//                            modifier = Modifier.fillMaxSize().wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp).fillMaxWidth(),
//                            contentPadding = PaddingValues(16.dp),
//                            verticalArrangement = Arrangement.spacedBy(16.dp),
//                        ) {
//                            item {
//                                Text("Rota", style = MaterialTheme.typography.headlineSmall)
//                                Text("Upload the provider's rules and the travel times as text files, set the four dials and generate. The rules say which day or days to make rotas for. Every rota made is listed with its summary; open one to see it, and chat from there to change it.", style = MaterialTheme.typography.bodyLarge)
//                            }
//                            item {
//                                Text("Strictness ${page.strictness.roundToInt()}", style = MaterialTheme.typography.titleMedium)
//                                Text("Timing room. 50 keeps the engine's usual costs for a late carer and a moved start; higher charges more for each minute, lower charges less.", style = MaterialTheme.typography.bodyMedium)
//                                Slider(value = page.strictness, onValueChange = { page.strictness = it }, valueRange = 0f..100f, steps = 99)
//                            }
//                            item {
//                                Text("Favor ${page.favor.roundToInt()}", style = MaterialTheme.typography.titleMedium)
//                                Text("How much the clock records count. Each missed or late call in the records makes a carer costlier to give calls to; 0 reads no records.", style = MaterialTheme.typography.bodyMedium)
//                                Slider(value = page.favor, onValueChange = { page.favor = it }, valueRange = 0f..100f, steps = 99)
//                            }
//                            item {
//                                Text("Lawless ${page.lawless.roundToInt()}", style = MaterialTheme.typography.titleMedium)
//                                Text("How far the working hours bend. Breaks go at 50; night rest and the longest stretch shrink to nothing at 100, and leaving early costs nothing there.", style = MaterialTheme.typography.bodyMedium)
//                                Slider(value = page.lawless, onValueChange = { page.lawless = it }, valueRange = 0f..100f, steps = 99)
//                            }
//                            item {
//                                Text("Compute ${page.compute.roundToInt()}", style = MaterialTheme.typography.titleMedium)
//                                Text("How many strategies solve at the same time, each with that many times the solve seconds. Every one becomes a rota.", style = MaterialTheme.typography.bodyMedium)
//                                Slider(value = page.compute, onValueChange = { page.compute = it }, valueRange = 1f..4f, steps = 2)
//                            }
//                            items(page.inputs.size) { index ->
//                                val source = remember { MutableInteractionSource() }
//                                LaunchedEffect(source) { source.interactions.collect { if (it is PressInteraction.Release) page.open(index) } }
//                                OutlinedTextField(
//                                    value = if (page.files[index].isEmpty()) page.texts[index].lineSequence().first() else page.files[index],
//                                    onValueChange = {},
//                                    readOnly = true,
//                                    label = { Text(page.inputs[index]) },
//                                    leadingIcon = if (page.texts[index].isEmpty()) null else {
//                                        { Icon(if (page.files[index].isEmpty()) Icons.Filled.EditNote else Icons.Filled.Description, contentDescription = if (page.files[index].isEmpty()) "Written text" else "Text file") }
//                                    },
//                                    trailingIcon = { IconButton(onClick = { page.open(index) }) { Icon(Icons.Filled.UploadFile, contentDescription = "Add ${page.inputs[index]}") } },
//                                    singleLine = true,
//                                    interactionSource = source,
//                                    modifier = Modifier.fillMaxWidth(),
//                                )
//                            }
//                            item {
//                                Button(onClick = { generate() }, enabled = !page.working && page.texts[0].isNotBlank() && page.texts[1].isNotBlank()) { Text("Generate") }
//                                if (page.working) LinearProgressIndicator(modifier = Modifier.fillMaxWidth())
//                                if (page.error.isNotEmpty()) Text(page.error, color = MaterialTheme.colorScheme.error)
//                            }
//                        }
//                    }
//                },
//                detailPane = {
//                    AnimatedPane {
//                        Rotas(state, Modifier.fillMaxSize())
//                    }
//                },
//            )
//        }
//        if (page.editing != -1) {
//            AlertDialog(
//                onDismissRequest = { page.editing = -1 },
//                modifier = Modifier.width(280.dp),
//                title = { Text(page.inputs[page.editing]) },
//                text = {
//                    Column(verticalArrangement = Arrangement.spacedBy(16.dp)) {
//                        Text(page.abouts[page.editing])
//                        if (page.writing) {
//                            OutlinedTextField(
//                                value = page.texts[page.editing],
//                                onValueChange = {
//                                    page.texts[page.editing] = it
//                                    page.files[page.editing] = ""
//                                },
//                                label = { Text(page.inputs[page.editing]) },
//                                minLines = 6,
//                                maxLines = 10,
//                            )
//                        }
//                    }
//                },
//                confirmButton = {
//                    if (page.writing) {
//                        TextButton(onClick = { page.editing = -1 }) { Text("Done") }
//                    } else {
//                        TextButton(onClick = { pick(page.editing) }) { Text("Upload file") }
//                    }
//                },
//                dismissButton = {
//                    if (page.writing) {
//                        TextButton(onClick = { pick(page.editing) }) { Text("Upload file") }
//                    } else {
//                        TextButton(onClick = { page.writing = true }) { Text("Write instead") }
//                    }
//                },
//            )
//        }
//    }
//
//    @Composable
//    fun Rotas(state: State, modifier: Modifier) {
//        val page = state.rotaApp.rotaGenerateState
//        if (page.loaded && page.results.isEmpty()) {
//            Column(
//                modifier = modifier,
//                horizontalAlignment = Alignment.CenterHorizontally,
//                verticalArrangement = Arrangement.spacedBy(12.dp, Alignment.CenterVertically),
//            ) {
//                Icon(Icons.Filled.CalendarMonth, contentDescription = null, modifier = Modifier.size(64.dp), tint = MaterialTheme.colorScheme.primary)
//                Text("No rotas yet", style = MaterialTheme.typography.titleLarge)
//                Text("The rotas you generate are listed here.", style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
//            }
//        } else {
//            LazyColumn(
//                modifier = modifier.wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp).fillMaxWidth(),
//                contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 16.dp, bottom = 96.dp),
//                verticalArrangement = Arrangement.spacedBy(2.dp),
//            ) {
//                items(page.results.size) { index ->
//                    val (postId, at, text) = page.results[index]
//                    val lines = text.lines()
//                    val roundedCornerShape = RoundedCornerShape(
//                        topStart = if (index == 0) 24.dp else 4.dp,
//                        topEnd = if (index == 0) 24.dp else 4.dp,
//                        bottomStart = if (index == page.results.size - 1) 24.dp else 4.dp,
//                        bottomEnd = if (index == page.results.size - 1) 24.dp else 4.dp,
//                    )
//                    ListItem(
//                        overlineContent = { Text("Rota $postId") },
//                        headlineContent = { Text(lines[0]) },
//                        supportingContent = { if (lines.size > 1) Text(lines[1]) },
//                        colors = ListItemDefaults.colors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
//                        modifier = Modifier.clip(roundedCornerShape).fillMaxWidth().clickable { state.nav.openUi("rota/view", postId, "comment = $at") },
//                    )
//                }
//            }
//        }
//    }
//}
//
//object RotaRotas {
//    @OptIn(ExperimentalMaterial3Api::class)
//    @Composable
//    operator fun invoke(state: State) {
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
//        LaunchedEffect(Unit) { state.rotaApp.rotaGenerateState.load(state.rotaUserListId.id()) }
//        Scaffold(
//            topBar = {
//                TopAppBar(
//                    title = { Text("Rotas") },
//                    navigationIcon = {
//                        IconButton(onClick = { state.nav.goBack() }) {
//                            Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back")
//                        }
//                    },
//                    colors = TopAppBarDefaults.topAppBarColors(
//                        containerColor = MaterialTheme.colorScheme.primaryContainer,
//                        titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
//                    ),
//                )
//            },
//        ) { padding ->
//            RotaGenerate.Rotas(state, Modifier.fillMaxSize().padding(padding))
//        }
//    }
//}
//