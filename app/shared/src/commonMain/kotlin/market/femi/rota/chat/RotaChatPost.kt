//package market.femi.rota.chat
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
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.ArrowBack
//import androidx.compose.material.icons.filled.AddComment
//import androidx.compose.material.icons.filled.Forum
//import androidx.compose.material3.AlertDialog
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.ListItem
//import androidx.compose.material3.ListItemDefaults
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.Scaffold
//import androidx.compose.material3.Text
//import androidx.compose.material3.TextButton
//import androidx.compose.material3.TopAppBar
//import androidx.compose.material3.TopAppBarDefaults
//import androidx.compose.material3.adaptive.ExperimentalMaterial3AdaptiveApi
//import androidx.compose.material3.adaptive.layout.AnimatedPane
//import androidx.compose.material3.adaptive.layout.ListDetailPaneScaffold
//import androidx.compose.material3.adaptive.navigation.rememberListDetailPaneScaffoldNavigator
//import androidx.compose.material3.toShape
//import androidx.compose.runtime.Composable
//import androidx.compose.runtime.LaunchedEffect
//import androidx.compose.runtime.getValue
//import androidx.compose.runtime.mutableIntStateOf
//import androidx.compose.runtime.mutableStateOf
//import androidx.compose.runtime.remember
//import androidx.compose.runtime.rememberCoroutineScope
//import androidx.compose.runtime.setValue
//import androidx.compose.ui.Alignment
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.draw.alpha
//import androidx.compose.ui.draw.clip
//import androidx.compose.ui.text.style.TextOverflow
//import androidx.compose.ui.unit.dp
//import androidx.window.core.layout.WindowSizeClass
//import kotlinx.coroutines.launch
//import kotlinx.datetime.DateTimeUnit
//import kotlinx.datetime.TimeZone
//import kotlinx.datetime.plus
//import kotlinx.datetime.toLocalDateTime
//import kotlin.time.Clock
//import kotlin.time.Instant
//import market.femi.NAMESPACE_ROTA
//import market.femi.State
//import market.femi.chat.AppChatPost
//import market.femi.chat.CHAT_COMMENT
//import market.femi.chat.CHAT_FIELD
//import market.femi.chat.CHAT_SHAPES
//import market.femi.chat.chatComments
//import market.femi.models.CHAT_LIST_POST_POST_TYPE_ROTA
//import market.femi.models.ChatListPostRef
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CHAT_REPLY
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_CHAT_LIST_POST_RECIPIENT
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_ROTA
//import market.femi.models.GraphListLinkRef
//import market.femi.services.ChatService
//import market.femi.services.GraphService
//import market.femi.services.UserService
//
//class RotaChatPostState(private val state: State) {
//    val namespace = NAMESPACE_ROTA
//    var posts by mutableStateOf(ChatListPostRef(ByteArray(0)))
//    var comments by mutableStateOf(mapOf<ULong, List<Pair<ULong, List<String>>>>())
//    var loaded by mutableStateOf(false)
//    var error by mutableStateOf("")
//    var reload by mutableIntStateOf(0)
//    var working by mutableStateOf(false)
//    var bots by mutableStateOf(GraphListLinkRef(ByteArray(0)))
//}
//
//object RotaChatPost : AppChatPost {
//    @OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class, ExperimentalMaterial3AdaptiveApi::class)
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
//        val chat = state.rotaApp.rotaChatPostState
//        val me = state.rotaUserListId.id()
//        val scope = rememberCoroutineScope()
//        var postId by remember { mutableStateOf(0L) }
//        val navigator = rememberListDetailPaneScaffoldNavigator<Long>()
//        val wide = navigator.scaffoldDirective.maxHorizontalPartitions > 1
//        val zone = TimeZone.currentSystemDefault()
//        val today = Clock.System.now().toLocalDateTime(zone).date
//        LaunchedEffect(chat.reload) {
//            try {
//                val posts = state.chat.listPost(namespace = chat.namespace, userId = me.toLong(), postType = CHAT_LIST_POST_POST_TYPE_ROTA, ops = ChatService.ListPost.OPS_USER_ID_EQ or ChatService.ListPost.OPS_POST_TYPE_EQ)
//                val replies = state.chat.listReply(namespace = chat.namespace)
//                val comments = HashMap<ULong, List<Pair<ULong, List<String>>>>()
//                for (index in 0 until posts.size) comments[posts.id(index)] = chatComments(state, chat.namespace, replies, posts.id(index))
//                chat.bots = state.graphService.listLink(namespace = chat.namespace, linkType = GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_ROTA, ops = GraphService.ListLink.OPS_LINK_TYPE_EQ)
//                chat.comments = comments
//                chat.posts = posts
//            } catch (e: Exception) {
//                state.logger.e(e) { "[RotaChatPost] ${e.message}" }
//                chat.error = e.toString()
//            }
//            chat.loaded = true
//        }
//        val comments = { post: ULong -> chat.comments.getValue(post) }
//        val lastTime = { post: ULong -> if (comments(post).isEmpty()) 0L else comments(post).last().second[0].toLong() }
//        val title = { post: ULong -> if (comments(post).isEmpty()) "New chat" else comments(post).first().second[1] }
//        val last = { post: ULong ->
//            if (comments(post).size <= 1) "Nothing said yet" else comments(post).last().second.let { fields -> if (fields[12].isNotEmpty()) "Reacted ${fields[12]}" else if (fields[1].isEmpty()) "Attachment" else fields[1] }
//        }
//        val label = { time: Long ->
//            val local = Instant.fromEpochMilliseconds(time).toLocalDateTime(zone)
//            if (local.date == today) "${local.hour.toString().padStart(2, '0')}:${local.minute.toString().padStart(2, '0')}"
//            else if (local.date.plus(1, DateTimeUnit.DAY) == today) "Yesterday" else local.date.toString()
//        }
//        val shown = (0 until chat.posts.size).sortedByDescending { lastTime(chat.posts.id(it)) }
//        val tones = listOf(
//            MaterialTheme.colorScheme.primaryContainer to MaterialTheme.colorScheme.onPrimaryContainer,
//            MaterialTheme.colorScheme.secondaryContainer to MaterialTheme.colorScheme.onSecondaryContainer,
//            MaterialTheme.colorScheme.tertiaryContainer to MaterialTheme.colorScheme.onTertiaryContainer,
//        )
//        val act = { work: suspend () -> Unit ->
//            scope.launch {
//                chat.working = true
//                try {
//                    work()
//                } catch (e: Exception) {
//                    state.logger.e(e) { "[RotaChatPost] ${e.message}" }
//                    chat.error = e.toString()
//                }
//                chat.working = false
//                chat.reload += 1
//            }
//        }
//        val pick = { post: ULong ->
//            if (comments(post).any { it.first != me }) act {
//                val reads = state.chat.listRead(namespace = chat.namespace, userId = me.toLong(), postId = post.toLong(), ops = ChatService.ListRead.OPS_USER_ID_EQ or ChatService.ListRead.OPS_POST_ID_EQ)
//                if (reads.size == 0) {
//                    state.chat.createListRead(namespace = chat.namespace, userId = me.toLong(), postId = post.toLong(), timestamp = lastTime(post).toULong())
//                } else {
//                    state.chat.patchListReadTimestamp(namespace = chat.namespace, id = reads.id(0).toLong(), timestamp = lastTime(post).toULong())
//                }
//            }
//            postId = post.toLong()
//            // if (!wide) state.nav.openRotaChatThread(post.toLong())
//        }
//        val start = {
//            act {
//                if (chat.bots.size == 0) error("no rota assistant is set up on this server")
//                val created = state.chat.createListPost(namespace = chat.namespace, userId = me.toLong(), postType = CHAT_LIST_POST_POST_TYPE_ROTA, timestamp = 0u).id(0).toLong()
//                state.graphService.createListLink(namespace = chat.namespace, aId = created, bId = chat.bots.aId(0).toLong(), linkType = GRAPH_LIST_LINK_LINK_TYPE_CHAT_LIST_POST_RECIPIENT)
//                val opener = (listOf("Rota $created") + List(10) { "0" } + listOf("", "0")).joinToString(CHAT_FIELD) + CHAT_COMMENT
//                state.chat.reply(namespace = chat.namespace, postId = created, linkType = GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CHAT_REPLY, bytes = opener.encodeToByteArray())
//                postId = created
//                // if (!wide) state.nav.openRotaChatThread(created)
//            }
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
//                    title = { Text("Rota", maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                    subtitle = { Text("Your rules, in your words, become your rota") },
//                    navigationIcon = {
//                        IconButton(onClick = { state.nav.goBack() }) {
//                            Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back")
//                        }
//                    },
//                    actions = {
//                        IconButton(onClick = { start() }, enabled = !chat.working) {
//                            Icon(Icons.Filled.AddComment, contentDescription = "New chat")
//                        }
//                    },
//                    colors = TopAppBarDefaults.topAppBarColors(
//                        containerColor = MaterialTheme.colorScheme.primaryContainer,
//                        titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
//                        subtitleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
//                        actionIconContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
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
//                            modifier = Modifier
//                                .fillMaxSize()
//                                .wrapContentWidth(Alignment.CenterHorizontally)
//                                .widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)
//                                .fillMaxWidth(),
//                            contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 16.dp, bottom = 96.dp),
//                            verticalArrangement = Arrangement.spacedBy(2.dp),
//                        ) {
//                            item(key = "blog") {
//                                Column(verticalArrangement = Arrangement.spacedBy(12.dp), modifier = Modifier.padding(bottom = 16.dp)) {
//                                    Text("A rota written from your own rules", style = MaterialTheme.typography.headlineSmall)
//                                    Text(
//                                        "Tell the assistant about your care workers, your service users and their visits, the way you would tell a new coordinator. Drop in the files you already have. It asks about anything missing, writes the rules down, and builds the rota from them.",
//                                        style = MaterialTheme.typography.bodyLarge,
//                                    )
//                                }
//                            }
//                            if (chat.error.isNotEmpty()) item(key = "error") {
//                                Text(chat.error, color = MaterialTheme.colorScheme.error, modifier = Modifier.padding(vertical = 16.dp))
//                            }
//                            if (!chat.loaded || chat.working) {
//                                for (placeholder in 0 until 3) item(key = "placeholder$placeholder") {
//                                    ListItem(
//                                        headlineContent = { Box(modifier = Modifier.width(140.dp).height(14.dp).alpha(glow).clip(CircleShape).background(MaterialTheme.colorScheme.surfaceContainerHighest)) },
//                                        supportingContent = { Box(modifier = Modifier.padding(top = 8.dp).width(220.dp).height(12.dp).alpha(glow).clip(CircleShape).background(MaterialTheme.colorScheme.surfaceContainerHighest)) },
//                                        leadingContent = { Box(modifier = Modifier.size(48.dp).alpha(glow).clip(CircleShape).background(MaterialTheme.colorScheme.surfaceContainerHighest)) },
//                                        colors = ListItemDefaults.colors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
//                                        modifier = Modifier.clip(
//                                            RoundedCornerShape(
//                                                topStart = if (placeholder == 0) 24.dp else 4.dp,
//                                                topEnd = if (placeholder == 0) 24.dp else 4.dp,
//                                                bottomStart = if (placeholder == 2) 24.dp else 4.dp,
//                                                bottomEnd = if (placeholder == 2) 24.dp else 4.dp,
//                                            ),
//                                        ),
//                                    )
//                                }
//                            }
//                            if (chat.loaded && !chat.working && shown.isEmpty()) item(key = "empty") {
//                                Column(
//                                    modifier = Modifier.fillMaxWidth().padding(vertical = 48.dp),
//                                    horizontalAlignment = Alignment.CenterHorizontally,
//                                    verticalArrangement = Arrangement.spacedBy(12.dp),
//                                ) {
//                                    Icon(Icons.Filled.Forum, contentDescription = null, modifier = Modifier.size(48.dp), tint = MaterialTheme.colorScheme.onSurfaceVariant)
//                                    Text("No chats yet", style = MaterialTheme.typography.titleMedium)
//                                    Text("New chat, top right, opens one with the assistant.", style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
//                                }
//                            }
//                            if (chat.loaded && !chat.working && shown.isNotEmpty()) {
//                                item(key = "chats") {
//                                    Text(
//                                        text = "Chats",
//                                        style = MaterialTheme.typography.labelLarge,
//                                        color = MaterialTheme.colorScheme.primary,
//                                        modifier = Modifier.animateItem().padding(start = 8.dp, top = 20.dp, bottom = 8.dp),
//                                    )
//                                }
//                                for ((position, index) in shown.withIndex()) item(key = "chat${chat.posts.id(index)}") {
//                                    val post = chat.posts.id(index)
//                                    val tone = tones[(post % tones.size.toULong()).toInt()]
//                                    val rowShape = RoundedCornerShape(
//                                        topStart = if (position == 0) 24.dp else 4.dp,
//                                        topEnd = if (position == 0) 24.dp else 4.dp,
//                                        bottomStart = if (position == shown.size - 1) 24.dp else 4.dp,
//                                        bottomEnd = if (position == shown.size - 1) 24.dp else 4.dp,
//                                    )
//                                    ListItem(
//                                        headlineContent = { Text(title(post), maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                                        supportingContent = { Text(last(post), maxLines = 1, overflow = TextOverflow.Ellipsis, color = MaterialTheme.colorScheme.onSurfaceVariant) },
//                                        leadingContent = {
//                                            Box(
//                                                modifier = Modifier.size(48.dp).clip(CHAT_SHAPES[(post % CHAT_SHAPES.size.toULong()).toInt()].toShape()).background(tone.first),
//                                                contentAlignment = Alignment.Center,
//                                            ) {
//                                                Text(
//                                                    text = title(post).split(" ").take(2).joinToString("") { it.take(1) }.uppercase(),
//                                                    style = MaterialTheme.typography.titleMedium,
//                                                    color = tone.second,
//                                                )
//                                            }
//                                        },
//                                        trailingContent = {
//                                            if (lastTime(post) != 0L) Text(label(lastTime(post)), style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
//                                        },
//                                        colors = ListItemDefaults.colors(
//                                            containerColor = if (wide && postId == post.toLong()) MaterialTheme.colorScheme.secondaryContainer else MaterialTheme.colorScheme.surfaceContainerLow,
//                                        ),
//                                        modifier = Modifier
//                                            .animateItem()
//                                            .clip(rowShape)
//                                            .fillMaxWidth()
//                                            .clickable { pick(post) },
//                                    )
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
//                                verticalArrangement = Arrangement.spacedBy(12.dp, Alignment.CenterVertically),
//                            ) {
//                                Icon(Icons.Filled.Forum, contentDescription = null, modifier = Modifier.size(64.dp), tint = MaterialTheme.colorScheme.primary)
//                                Text("Pick a chat", style = MaterialTheme.typography.titleLarge)
//                                Text("Your conversations open here.", style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
//                            }
//                        } else {
//                            RotaChatConvo(state, postId, Modifier.fillMaxSize())
//                        }
//                    }
//                },
//            )
//        }
//    }
//}
//