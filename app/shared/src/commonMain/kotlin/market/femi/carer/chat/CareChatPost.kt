//package market.femi.carer.chat
//
//import androidx.compose.animation.core.RepeatMode
//import androidx.compose.animation.core.animateFloat
//import androidx.compose.animation.core.infiniteRepeatable
//import androidx.compose.animation.core.rememberInfiniteTransition
//import androidx.compose.animation.core.tween
//import androidx.compose.foundation.background
//import androidx.compose.foundation.clickable
//import androidx.compose.foundation.layout.Arrangement
//import androidx.compose.foundation.layout.Box
//import androidx.compose.foundation.layout.Column
//import androidx.compose.foundation.layout.PaddingValues
//import androidx.compose.foundation.layout.Row
//import androidx.compose.foundation.layout.Spacer
//import androidx.compose.foundation.layout.consumeWindowInsets
//import androidx.compose.foundation.layout.fillMaxSize
//import androidx.compose.foundation.layout.fillMaxWidth
//import androidx.compose.foundation.layout.height
//import androidx.compose.foundation.layout.padding
//import androidx.compose.foundation.layout.size
//import androidx.compose.foundation.layout.width
//import androidx.compose.foundation.layout.widthIn
//import androidx.compose.foundation.layout.wrapContentWidth
//import androidx.compose.foundation.lazy.LazyColumn
//import androidx.compose.foundation.shape.CircleShape
//import androidx.compose.foundation.shape.RoundedCornerShape
//import androidx.compose.foundation.text.input.clearText
//import androidx.compose.foundation.text.input.rememberTextFieldState
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.ArrowBack
//import androidx.compose.material.icons.automirrored.filled.Chat
//import androidx.compose.material.icons.automirrored.filled.Login
//import androidx.compose.material.icons.filled.Add
//import androidx.compose.material.icons.filled.Clear
//import androidx.compose.material.icons.filled.Forum
//import androidx.compose.material.icons.filled.MarkChatRead
//import androidx.compose.material.icons.filled.PushPin
//import androidx.compose.material.icons.filled.Search
//import androidx.compose.material.icons.filled.SearchOff
//import androidx.compose.material.icons.filled.Work
//import androidx.compose.material3.Badge
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
//import androidx.compose.material3.FilterChip
//import androidx.compose.material3.FloatingActionButtonMenu
//import androidx.compose.material3.FloatingActionButtonMenuItem
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.ListItem
//import androidx.compose.material3.ListItemDefaults
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.Scaffold
//import androidx.compose.material3.SearchBar
//import androidx.compose.material3.SearchBarDefaults
//import androidx.compose.material3.SwipeToDismissBox
//import androidx.compose.material3.SwipeToDismissBoxValue
//import androidx.compose.material3.Text
//import androidx.compose.material3.TextButton
//import androidx.compose.material3.ToggleFloatingActionButton
//import androidx.compose.material3.TopAppBar
//import androidx.compose.material3.TopAppBarDefaults
//import androidx.compose.material3.adaptive.ExperimentalMaterial3AdaptiveApi
//import androidx.compose.material3.adaptive.layout.AnimatedPane
//import androidx.compose.material3.adaptive.layout.ListDetailPaneScaffold
//import androidx.compose.material3.adaptive.navigation.rememberListDetailPaneScaffoldNavigator
//import androidx.compose.material3.rememberSearchBarState
//import androidx.compose.material3.rememberSwipeToDismissBoxState
//import androidx.compose.material3.toShape
//import androidx.compose.runtime.Composable
//import androidx.compose.runtime.LaunchedEffect
//import androidx.compose.runtime.getValue
//import androidx.compose.runtime.key
//import androidx.compose.runtime.mutableIntStateOf
//import androidx.compose.runtime.mutableStateOf
//import androidx.compose.runtime.remember
//import androidx.compose.runtime.rememberCoroutineScope
//import androidx.compose.runtime.saveable.rememberSaveable
//import androidx.compose.runtime.setValue
//import androidx.compose.ui.Alignment
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.draw.alpha
//import androidx.compose.ui.draw.clip
//import androidx.compose.ui.text.style.TextOverflow
//import androidx.compose.ui.unit.dp
//import androidx.window.core.layout.WindowSizeClass
//import femi.app.shared.generated.resources.Res
//import femi.app.shared.generated.resources.chat_find_a_job
//import femi.app.shared.generated.resources.chat_staff_login
//import femi.app.shared.generated.resources.chat_start_chat
//import kotlinx.coroutines.launch
//import kotlinx.datetime.DateTimeUnit
//import kotlinx.datetime.TimeZone
//import kotlinx.datetime.plus
//import kotlinx.datetime.toLocalDateTime
//import kotlin.time.Clock
//import kotlin.time.Instant
//import market.femi.State
//import market.femi.models.ChatListPostRef
//import market.femi.models.ChatPinRef
//import market.femi.models.ChatListReadRef
//import market.femi.services.ChatService
//import org.jetbrains.compose.resources.stringResource
//import androidx.compose.material3.AlertDialog
//import androidx.compose.material3.RadioButton
//import femi.app.shared.generated.resources.care_nav_chat
//import market.femi.NAMESPACE_CARE
//import market.femi.chat.AppChatPost
//import market.femi.ui.number
//import market.femi.ui.text
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_CHAT_LIST_POST_RECIPIENT
//import market.femi.models.CHAT_LIST_POST_POST_TYPE_CLOCK_IN
//import market.femi.models.CHAT_LIST_POST_POST_TYPE_CLOCK_OUT
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_CLOCK_IN
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_CLOCK_OUT
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_CHAT_POST_SHIFT
//import market.femi.models.GraphListLinkRef
//import market.femi.services.GraphService
//import market.femi.services.UserService
//import market.femi.chat.CHAT_SHAPES
//import market.femi.chat.chatComments
//import market.femi.chat.chatRead
//
//class CareChatPostState(private val state: State) {
//    val namespace = NAMESPACE_CARE
//    var posts by mutableStateOf(ChatListPostRef(ByteArray(0)))
//    var comments by mutableStateOf(mapOf<ULong, List<Pair<ULong, List<String>>>>())
//    var reads by mutableStateOf(ChatListReadRef(ByteArray(0)))
//    var pins by mutableStateOf(ChatPinRef(ByteArray(0)))
//    var loaded by mutableStateOf(false)
//    var error by mutableStateOf("")
//    var reload by mutableIntStateOf(0)
//    var expanded by mutableStateOf(false)
//    var unreadOnly by mutableStateOf(false)
//    var clocking by mutableStateOf(false)
//}
//
//object CareChatPost : AppChatPost {
//    @OptIn(
//        ExperimentalMaterial3Api::class,
//        ExperimentalMaterial3ExpressiveApi::class,
//        ExperimentalMaterial3AdaptiveApi::class
//    )
//    @Composable
//    operator fun invoke(state: State, args: Map<String, Any?>) {
//        var notLoggedIn by remember { mutableStateOf(false) }
//        LaunchedEffect(Unit) {
//            if (state.userListId.size == 0 && state.kv.password.isNotEmpty()) state.userListId =
//                state.user.listId(
//                    namespace = NAMESPACE_CARE,
//                    password = state.kv.password,
//                    ops = UserService.ListId.OPS_PASSWORD_EQ
//                )
//            notLoggedIn = state.userListId.size == 0
//        }
//        if (notLoggedIn) {
//            AlertDialog(
//                onDismissRequest = {},
//                title = { Text("You are not logged in") },
//                text = { Text("Log in to open this page.") },
//                confirmButton = {
//                    TextButton(onClick = {
//                        notLoggedIn = false; /* state.nav.openCare() */
//                    }) { Text("OK") }
//                },
//            )
//        }
//        if (state.userListId.size == 0) return
//        val chat = state.careApp.careChatPostState
//        val me = state.userListId.id()
//        val scope = rememberCoroutineScope()
//        val route: market.femi.ui.UiRoute? = null // state.nav.careChatPost
//        var searched by rememberSaveable(route) { mutableStateOf(false) }
//        var linked by rememberSaveable(route) { mutableStateOf(LongArray(0)) }
//        var choosing by rememberSaveable(route) { mutableStateOf(false) }
//        var postId by remember(route) { mutableStateOf(0L) }
//        var recipients by remember { mutableStateOf(GraphListLinkRef(ByteArray(0))) }
//        var recipient by remember { mutableStateOf(0uL) }
//        LaunchedEffect(route) {
//            if (route == null || route.a == 0L || searched) return@LaunchedEffect
//            chat.clocking = true
//            try {
//                val mine = state.chat.listPost(
//                    namespace = NAMESPACE_CARE,
//                    userId = me.toLong(),
//                    ops = ChatService.ListPost.OPS_USER_ID_EQ
//                )
//                val about = state.graphService.listLink(
//                    namespace = NAMESPACE_CARE,
//                    bId = route.a,
//                    ops = GraphService.ListLink.OPS_B_ID_EQ
//                )
//                val bots = state.graphService.listLink(
//                    namespace = NAMESPACE_CARE,
//                    linkType = number(args.getValue("graph_link_type")).toInt().toUByte(),
//                    ops = GraphService.ListLink.OPS_LINK_TYPE_EQ
//                )
//                val recipientLinks = state.graphService.listLink(
//                    namespace = NAMESPACE_CARE,
//                    linkType = GRAPH_LIST_LINK_LINK_TYPE_CHAT_LIST_POST_RECIPIENT,
//                    ops = GraphService.ListLink.OPS_LINK_TYPE_EQ
//                )
//                val found = LongArray(about.size) {
//                    about.aId(it).toLong()
//                }.filter { post ->
//                    (0 until mine.size).firstOrNull {
//                        mine.id(it).toLong() == post
//                    } != null && (0 until recipientLinks.size).firstOrNull { link ->
//                        recipientLinks.aId(
//                            link
//                        ).toLong() == post && (0 until bots.size).firstOrNull { bot ->
//                            bots.aId(bot) == recipientLinks.bId(
//                                link
//                            )
//                        } != null
//                    } != null
//                }
//                linked = found.toLongArray()
//                choosing = found.isEmpty()
//                searched = true
//            } catch (e: Exception) {
//                state.logger.e(e) { "[CareChatPost] ${e.message}" }
//                chat.error = e.toString()
//            }
//            chat.clocking = false
//        }
//        LaunchedEffect(choosing) {
//            if (route == null || !choosing) return@LaunchedEffect
//            try {
//                recipients = state.graphService.listLink(
//                    namespace = NAMESPACE_CARE,
//                    linkType = number(args.getValue("graph_link_type")).toInt().toUByte(),
//                    ops = GraphService.ListLink.OPS_LINK_TYPE_EQ
//                )
//            } catch (e: Exception) {
//                state.logger.e(e) { "[CareChatPost] ${e.message}" }
//                chat.error = e.toString()
//            }
//        }
//        val startChat = stringResource(Res.string.chat_start_chat)
//        val searchBarState = rememberSearchBarState()
//        val textFieldState = rememberTextFieldState()
//        val navigator = rememberListDetailPaneScaffoldNavigator<Long>()
//        val wide = navigator.scaffoldDirective.maxHorizontalPartitions > 1
//        val query = textFieldState.text.toString().trim()
//        val zone = TimeZone.currentSystemDefault()
//        val today = Clock.System.now().toLocalDateTime(zone).date
//        LaunchedEffect(chat.reload) {
//            try {
//                val posts = state.chat.listPost(namespace = chat.namespace)
//                val replies = state.chat.listReply(namespace = chat.namespace)
//                val comments = HashMap<ULong, List<Pair<ULong, List<String>>>>()
//                for (index in 0 until posts.size) comments[posts.id(index)] =
//                    chatComments(state, chat.namespace, replies, posts.id(index))
//                chat.reads = state.chat.listRead(
//                    namespace = chat.namespace,
//                    userId = me.toLong(),
//                    ops = ChatService.ListRead.OPS_USER_ID_EQ
//                )
//                chat.pins = state.chat.pin(
//                    namespace = chat.namespace,
//                    userId = me.toLong(),
//                    ops = ChatService.Pin.OPS_USER_ID_EQ
//                )
//                chat.comments = comments
//                chat.posts = posts
//            } catch (e: Exception) {
//                state.logger.e(e) { "[AppChatPost] ${e.message}" }
//                chat.error = e.toString()
//            }
//            chat.loaded = true
//        }
//        val count = chat.posts.size
//        val comments = { post: ULong -> chat.comments.getValue(post) }
//        val lastTime =
//            { post: ULong -> if (comments(post).isEmpty()) 0L else comments(post).last().second[0].toLong() }
//        val readAt = { post: ULong ->
//            val index = (0 until chat.reads.size).firstOrNull { chat.reads.postId(it) == post }
//            if (index == null) 0uL else chat.reads.timestamp(index)
//        }
//        val pinIndex =
//            { post: ULong -> (0 until chat.pins.size).firstOrNull { chat.pins.postId(it) == post } }
//        val pinned = { post: ULong ->
//            val index = pinIndex(post)
//            index != null && chat.pins.pinned(index) == 1.toUByte()
//        }
//        val unread = { post: ULong ->
//            comments(post).count {
//                it.first != me && it.second[0].toULong() > readAt(post)
//            }
//        }
//        val title =
//            { post: ULong -> if (comments(post).isEmpty()) "" else comments(post).first().second[1] }
//        val last = { post: ULong ->
//            if (comments(post).isEmpty()) "" else comments(post).last().second.let { fields -> if (fields[12].isNotEmpty()) "Reacted ${fields[12]}" else fields[1] }
//        }
//        val label = { time: Long ->
//            val local = Instant.fromEpochMilliseconds(time).toLocalDateTime(zone)
//            if (local.date == today) "${
//                local.hour.toString().padStart(2, '0')
//            }:${local.minute.toString().padStart(2, '0')}"
//            else if (local.date.plus(
//                    1,
//                    DateTimeUnit.DAY
//                ) == today
//            ) "Yesterday" else local.date.toString()
//        }
//        val shown = (0 until count)
//            .filter { index ->
//                val post = chat.posts.id(index)
//                (linked.isEmpty() || post.toLong() in linked) &&
//                        (!chat.unreadOnly || unread(post) > 0) &&
//                        (query.isEmpty() || title(post).contains(
//                            query,
//                            ignoreCase = true
//                        ) || comments(post).any { it.second[1].contains(query, ignoreCase = true) })
//            }
//            .sortedByDescending { lastTime(chat.posts.id(it)) }
//        val isToday = { index: Int ->
//            lastTime(chat.posts.id(index)) != 0L && Instant.fromEpochMilliseconds(
//                lastTime(
//                    chat.posts.id(
//                        index
//                    )
//                )
//            ).toLocalDateTime(zone).date == today
//        }
//        val sections = listOf(
//            "Pinned" to shown.filter { pinned(chat.posts.id(it)) },
//            "Today" to shown.filter { !pinned(chat.posts.id(it)) && isToday(it) },
//            "Earlier" to shown.filter { !pinned(chat.posts.id(it)) && !isToday(it) },
//        )
//        val unreadTotal = shown.sumOf { unread(chat.posts.id(it)) }
//        val tones = listOf(
//            MaterialTheme.colorScheme.primaryContainer to MaterialTheme.colorScheme.onPrimaryContainer,
//            MaterialTheme.colorScheme.secondaryContainer to MaterialTheme.colorScheme.onSecondaryContainer,
//            MaterialTheme.colorScheme.tertiaryContainer to MaterialTheme.colorScheme.onTertiaryContainer,
//        )
//        val act = { work: suspend () -> Unit ->
//            scope.launch {
//                try {
//                    work()
//                } catch (e: Exception) {
//                    state.logger.e(e) { "[CareChatPost] ${e.message}" }
//                    chat.error = e.toString()
//                }
//                chat.reload += 1
//            }
//        }
//        val pick = { post: ULong ->
//            if (unread(post) > 0) act {
//                chatRead(
//                    state,
//                    chat.namespace,
//                    post.toLong(),
//                    lastTime(post).toULong()
//                )
//            }
//            postId = post.toLong()
//            // if (!wide) state.nav.openCareChatThread(post.toLong())
//        }
//        if (choosing && route != null) {
//            AlertDialog(
//                onDismissRequest = { state.nav.goBack() },
//                title = { Text("Who do you want to talk to?") },
//                text = {
//                    Column {
//                        for (link in 0 until recipients.size) {
//                            ListItem(
//                                headlineContent = { Text(text(args.getValue("name"))) },
//                                leadingContent = {
//                                    RadioButton(
//                                        selected = recipient == recipients.aId(
//                                            link
//                                        ), onClick = null
//                                    )
//                                },
//                                modifier = Modifier.clickable { recipient = recipients.aId(link) },
//                            )
//                        }
//                    }
//                },
//                confirmButton = {
//                    TextButton(
//                        enabled = recipient != 0uL,
//                        onClick = {
//                            choosing = false
//                            act {
//                                chat.clocking = true
//                                try {
//                                    postId = state.chat.createListPost(
//                                        namespace = NAMESPACE_CARE,
//                                        userId = me.toLong(),
//                                        postType = when (number(args.getValue("graph_link_type")).toInt().toUByte()) {
//                                            GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_CLOCK_IN -> CHAT_LIST_POST_POST_TYPE_CLOCK_IN; GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_CLOCK_OUT -> CHAT_LIST_POST_POST_TYPE_CLOCK_OUT; else -> error(
//                                                "the post page opens only a clock-in or a clock-out chat"
//                                            )
//                                        },
//                                        timestamp = 0u,
//                                    ).id(0).toLong()
//                                    state.graphService.createListLink(
//                                        namespace = NAMESPACE_CARE,
//                                        aId = postId,
//                                        bId = recipient.toLong(),
//                                        linkType = GRAPH_LIST_LINK_LINK_TYPE_CHAT_LIST_POST_RECIPIENT
//                                    )
//                                    state.graphService.createListLink(
//                                        namespace = NAMESPACE_CARE,
//                                        aId = postId,
//                                        bId = route.a,
//                                        linkType = GRAPH_LIST_LINK_LINK_TYPE_CHAT_POST_SHIFT
//                                    )
//                                    linked = longArrayOf(postId)
//                                    // if (!wide) state.nav.openCareChatThread(postId)
//                                } finally {
//                                    chat.clocking = false
//                                }
//                            }
//                        },
//                    ) { Text("Start") }
//                },
//                dismissButton = { TextButton(onClick = { state.nav.goBack() }) { Text("Cancel") } },
//            )
//        }
//        val shimmer = rememberInfiniteTransition()
//        val glow by shimmer.animateFloat(
//            initialValue = 0.4f,
//            targetValue = 1f,
//            animationSpec = infiniteRepeatable(tween(durationMillis = 700), RepeatMode.Reverse),
//        )
//        Scaffold(
//            topBar = {
//                TopAppBar(
//                    title = {
//                        Text(
//                            stringResource(Res.string.care_nav_chat),
//                            maxLines = 1,
//                            overflow = TextOverflow.Ellipsis
//                        )
//                    },
//                    subtitle = { Text(if (unreadTotal == 0) "${shown.size} conversations" else "${shown.size} conversations · $unreadTotal unread") },
//                    navigationIcon = {
//                        IconButton(onClick = { state.nav.goBack() }) {
//                            Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back")
//                        }
//                    },
//                    colors = TopAppBarDefaults.topAppBarColors(
//                        containerColor = MaterialTheme.colorScheme.primaryContainer,
//                        titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
//                        subtitleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
//                    ),
//                )
//            },
//            //        floatingActionButton = {
//            //            FloatingActionButtonMenu(
//            //                expanded = chat.expanded,
//            //                button = {
//            //                    ToggleFloatingActionButton(checked = chat.expanded, onCheckedChange = { chat.expanded = it }) {
//            //                        Icon(Icons.Filled.Add, contentDescription = null)
//            //                    }
//            //                },
//            //            ) {
//            //                FloatingActionButtonMenuItem(
//            //                    onClick = {
//            //                        chat.expanded = false
//            //                        threadState.postId = null
//            //                        state.nav.openChatThread()
//            //                    },
//            //                    text = { Text(stringResource(Res.string.chat_staff_login)) },
//            //                    icon = { Icon(Icons.AutoMirrored.Filled.Login, contentDescription = null) },
//            //                )
//            //                FloatingActionButtonMenuItem(
//            //                    onClick = {},
//            //                    text = { Text(stringResource(Res.string.chat_find_a_job)) },
//            //                    icon = { Icon(Icons.Filled.Work, contentDescription = null) },
//            //                )
//            //                FloatingActionButtonMenuItem(
//            //                    onClick = {
//            //                        chat.expanded = false
//            //                        act {
//            //                            val created = state.chat.createListPost(namespace = chat.namespace, userId = me.toLong()).id(0)
//            //                            chatSend(state, created.toLong(), startChat, "", 0, emptyList())
//            //                            threadState.postId = created.toLong()
//            //                            if (!wide) state.nav.openChatThread()
//            //                        }
//            //                    },
//            //                    text = { Text(startChat) },
//            //                    icon = { Icon(Icons.AutoMirrored.Filled.Chat, contentDescription = null) },
//            //                )
//            //            }
//            //        },
//        ) { padding ->
//            ListDetailPaneScaffold(
//                directive = navigator.scaffoldDirective,
//                value = navigator.scaffoldValue,
//                modifier = Modifier.padding(padding).consumeWindowInsets(padding),
//                listPane = {
//                    AnimatedPane {
//                        LazyColumn(
//                            modifier = Modifier
//                                .fillMaxSize()
//                                .wrapContentWidth(Alignment.CenterHorizontally)
//                                .widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)
//                                .fillMaxWidth(),
//                            contentPadding = PaddingValues(
//                                start = 16.dp,
//                                end = 16.dp,
//                                top = 16.dp,
//                                bottom = 96.dp
//                            ),
//                            verticalArrangement = Arrangement.spacedBy(2.dp),
//                        ) {
//                            item(key = "search") {
//                                SearchBar(
//                                    state = searchBarState,
//                                    modifier = Modifier.fillMaxWidth(),
//                                    inputField = {
//                                        SearchBarDefaults.InputField(
//                                            modifier = Modifier.fillMaxWidth(),
//                                            textFieldState = textFieldState,
//                                            searchBarState = searchBarState,
//                                            onSearch = {},
//                                            placeholder = { Text("Search chats") },
//                                            leadingIcon = {
//                                                Icon(
//                                                    Icons.Filled.Search,
//                                                    contentDescription = null
//                                                )
//                                            },
//                                            trailingIcon = {
//                                                if (query.isNotEmpty()) {
//                                                    IconButton(onClick = { textFieldState.clearText() }) {
//                                                        Icon(
//                                                            Icons.Filled.Clear,
//                                                            contentDescription = "Clear search"
//                                                        )
//                                                    }
//                                                }
//                                            },
//                                            shape = MaterialTheme.shapes.extraLarge,
//                                        )
//                                    },
//                                )
//                            }
//                            item(key = "filters") {
//                                Row(
//                                    modifier = Modifier.padding(top = 10.dp),
//                                    horizontalArrangement = Arrangement.spacedBy(8.dp)
//                                ) {
//                                    FilterChip(
//                                        selected = !chat.unreadOnly,
//                                        onClick = { chat.unreadOnly = false },
//                                        label = { Text("All") })
//                                    FilterChip(
//                                        selected = chat.unreadOnly,
//                                        onClick = { chat.unreadOnly = true },
//                                        label = { Text("Unread") })
//                                }
//                            }
//                            if (chat.error.isNotEmpty()) item(key = "error") {
//                                Text(
//                                    chat.error,
//                                    color = MaterialTheme.colorScheme.error,
//                                    modifier = Modifier.padding(vertical = 16.dp)
//                                )
//                            }
//                            if (!chat.loaded || chat.clocking) {
//                                for (placeholder in 0 until 4) item(key = "placeholder$placeholder") {
//                                    ListItem(
//                                        headlineContent = {
//                                            Box(
//                                                modifier = Modifier.width(140.dp).height(14.dp)
//                                                    .alpha(glow).clip(CircleShape)
//                                                    .background(MaterialTheme.colorScheme.surfaceContainerHighest)
//                                            )
//                                        },
//                                        supportingContent = {
//                                            Box(
//                                                modifier = Modifier.padding(top = 8.dp)
//                                                    .width(220.dp).height(12.dp).alpha(glow)
//                                                    .clip(CircleShape)
//                                                    .background(MaterialTheme.colorScheme.surfaceContainerHighest)
//                                            )
//                                        },
//                                        leadingContent = {
//                                            Box(
//                                                modifier = Modifier.size(48.dp).alpha(glow)
//                                                    .clip(CircleShape)
//                                                    .background(MaterialTheme.colorScheme.surfaceContainerHighest)
//                                            )
//                                        },
//                                        colors = ListItemDefaults.colors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
//                                        modifier = Modifier
//                                            .padding(top = if (placeholder == 0) 16.dp else 0.dp)
//                                            .clip(
//                                                RoundedCornerShape(
//                                                    topStart = if (placeholder == 0) 24.dp else 4.dp,
//                                                    topEnd = if (placeholder == 0) 24.dp else 4.dp,
//                                                    bottomStart = if (placeholder == 3) 24.dp else 4.dp,
//                                                    bottomEnd = if (placeholder == 3) 24.dp else 4.dp,
//                                                ),
//                                            ),
//                                    )
//                                }
//                            }
//                            if (chat.loaded && !chat.clocking && shown.isEmpty()) item(key = "empty") {
//                                Column(
//                                    modifier = Modifier.fillMaxWidth().padding(vertical = 48.dp),
//                                    horizontalAlignment = Alignment.CenterHorizontally,
//                                    verticalArrangement = Arrangement.spacedBy(12.dp),
//                                ) {
//                                    Icon(
//                                        Icons.Filled.SearchOff,
//                                        contentDescription = null,
//                                        modifier = Modifier.size(48.dp),
//                                        tint = MaterialTheme.colorScheme.onSurfaceVariant
//                                    )
//                                    if (query.isEmpty() && !chat.unreadOnly) {
//                                        Text(
//                                            "No chats yet",
//                                            style = MaterialTheme.typography.titleMedium
//                                        )
//                                    } else {
//                                        Text(
//                                            "No chats match",
//                                            style = MaterialTheme.typography.titleMedium
//                                        )
//                                        Text(
//                                            "Try a name or a word from a message.",
//                                            style = MaterialTheme.typography.bodyMedium,
//                                            color = MaterialTheme.colorScheme.onSurfaceVariant
//                                        )
//                                    }
//                                }
//                            }
//                            if (chat.loaded && !chat.clocking) for ((section, rows) in sections) {
//                                if (rows.isEmpty()) continue
//                                item(key = section) {
//                                    Text(
//                                        text = section,
//                                        style = MaterialTheme.typography.labelLarge,
//                                        color = MaterialTheme.colorScheme.primary,
//                                        modifier = Modifier.animateItem()
//                                            .padding(start = 8.dp, top = 20.dp, bottom = 8.dp),
//                                    )
//                                }
//                                for ((position, index) in rows.withIndex()) item(
//                                    key = "chat${
//                                        chat.posts.id(
//                                            index
//                                        )
//                                    }"
//                                ) {
//                                    val post = chat.posts.id(index)
//                                    val tone = tones[(post % tones.size.toULong()).toInt()]
//                                    val waiting = unread(post) > 0
//                                    val rowShape = RoundedCornerShape(
//                                        topStart = if (position == 0) 24.dp else 4.dp,
//                                        topEnd = if (position == 0) 24.dp else 4.dp,
//                                        bottomStart = if (position == rows.size - 1) 24.dp else 4.dp,
//                                        bottomEnd = if (position == rows.size - 1) 24.dp else 4.dp,
//                                    )
//                                    val swipe = rememberSwipeToDismissBoxState()
//                                    SwipeToDismissBox(
//                                        state = swipe,
//                                        modifier = Modifier.animateItem().clip(rowShape),
//                                        onDismiss = { direction ->
//                                            if (direction == SwipeToDismissBoxValue.StartToEnd) {
//                                                act {
//                                                    chatRead(
//                                                        state,
//                                                        chat.namespace,
//                                                        post.toLong(),
//                                                        if (waiting) lastTime(post).toULong() else 0uL
//                                                    )
//                                                }
//                                            } else {
//                                                val index = pinIndex(post)
//                                                act {
//                                                    if (index == null) {
//                                                        state.chat.createPin(
//                                                            namespace = chat.namespace,
//                                                            userId = me.toLong(),
//                                                            postId = post.toLong(),
//                                                            pinned = 1u
//                                                        )
//                                                    } else {
//                                                        state.chat.patchPinPinned(
//                                                            namespace = chat.namespace,
//                                                            id = chat.pins.id(index).toLong(),
//                                                            pinned = if (pinned(post)) 0u else 1u
//                                                        )
//                                                    }
//                                                }
//                                            }
//                                            scope.launch { swipe.reset() }
//                                        },
//                                        backgroundContent = {
//                                            val startToEnd =
//                                                swipe.dismissDirection == SwipeToDismissBoxValue.StartToEnd
//                                            Row(
//                                                modifier = Modifier
//                                                    .fillMaxSize()
//                                                    .background(if (startToEnd) MaterialTheme.colorScheme.secondaryContainer else MaterialTheme.colorScheme.tertiaryContainer)
//                                                    .padding(horizontal = 24.dp),
//                                                verticalAlignment = Alignment.CenterVertically,
//                                                horizontalArrangement = if (startToEnd) Arrangement.Start else Arrangement.End,
//                                            ) {
//                                                if (startToEnd) {
//                                                    Icon(
//                                                        Icons.Filled.MarkChatRead,
//                                                        contentDescription = null,
//                                                        tint = MaterialTheme.colorScheme.onSecondaryContainer
//                                                    )
//                                                    Spacer(modifier = Modifier.width(12.dp))
//                                                    Text(
//                                                        if (waiting) "Mark read" else "Mark unread",
//                                                        color = MaterialTheme.colorScheme.onSecondaryContainer,
//                                                        style = MaterialTheme.typography.labelLarge
//                                                    )
//                                                } else {
//                                                    Text(
//                                                        if (pinned(post)) "Unpin" else "Pin",
//                                                        color = MaterialTheme.colorScheme.onTertiaryContainer,
//                                                        style = MaterialTheme.typography.labelLarge
//                                                    )
//                                                    Spacer(modifier = Modifier.width(12.dp))
//                                                    Icon(
//                                                        Icons.Filled.PushPin,
//                                                        contentDescription = null,
//                                                        tint = MaterialTheme.colorScheme.onTertiaryContainer
//                                                    )
//                                                }
//                                            }
//                                        },
//                                    ) {
//                                        ListItem(
//                                            headlineContent = {
//                                                Text(
//                                                    title(post),
//                                                    maxLines = 1,
//                                                    overflow = TextOverflow.Ellipsis
//                                                )
//                                            },
//                                            supportingContent = {
//                                                Text(
//                                                    last(post),
//                                                    maxLines = 1,
//                                                    overflow = TextOverflow.Ellipsis,
//                                                    color = if (waiting) MaterialTheme.colorScheme.onSurface else MaterialTheme.colorScheme.onSurfaceVariant,
//                                                )
//                                            },
//                                            leadingContent = {
//                                                Box(
//                                                    modifier = Modifier.size(48.dp)
//                                                        .clip(CHAT_SHAPES[(post % CHAT_SHAPES.size.toULong()).toInt()].toShape())
//                                                        .background(tone.first),
//                                                    contentAlignment = Alignment.Center,
//                                                ) {
//                                                    Text(
//                                                        text = title(post).split(" ").take(2)
//                                                            .joinToString("") { it.take(1) }
//                                                            .uppercase(),
//                                                        style = MaterialTheme.typography.titleMedium,
//                                                        color = tone.second,
//                                                    )
//                                                }
//                                            },
//                                            trailingContent = {
//                                                Column(
//                                                    horizontalAlignment = Alignment.End,
//                                                    verticalArrangement = Arrangement.spacedBy(6.dp)
//                                                ) {
//                                                    if (lastTime(post) != 0L) {
//                                                        Text(
//                                                            label(lastTime(post)),
//                                                            style = MaterialTheme.typography.labelMedium,
//                                                            color = if (waiting) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant,
//                                                        )
//                                                    }
//                                                    if (waiting) Badge { Text("${unread(post)}") }
//                                                }
//                                            },
//                                            colors = ListItemDefaults.colors(
//                                                containerColor = if (wide && postId == post.toLong()) MaterialTheme.colorScheme.secondaryContainer else MaterialTheme.colorScheme.surfaceContainerLow,
//                                            ),
//                                            modifier = Modifier
//                                                .fillMaxWidth()
//                                                .clickable { pick(post) },
//                                        )
//                                    }
//                                }
//                            }
//                        }
//                    }
//                },
//                detailPane = {
//                    AnimatedPane {
//                        if (postId == 0L) {
//                            Column(
//                                modifier = Modifier.fillMaxSize(),
//                                horizontalAlignment = Alignment.CenterHorizontally,
//                                verticalArrangement = Arrangement.spacedBy(
//                                    12.dp,
//                                    Alignment.CenterVertically
//                                ),
//                            ) {
//                                Icon(
//                                    Icons.Filled.Forum,
//                                    contentDescription = null,
//                                    modifier = Modifier.size(64.dp),
//                                    tint = MaterialTheme.colorScheme.primary
//                                )
//                                Text("Pick a chat", style = MaterialTheme.typography.titleLarge)
//                                Text(
//                                    "Your conversations open here.",
//                                    style = MaterialTheme.typography.bodyMedium,
//                                    color = MaterialTheme.colorScheme.onSurfaceVariant
//                                )
//                            }
//                        } else {
//                            CareChatConvo(state, postId, Modifier.fillMaxSize())
//                        }
//                    }
//                },
//            )
//        }
//    }
//}
//