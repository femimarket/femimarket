//package market.femi.rota.chat
//
//import androidx.compose.animation.AnimatedVisibility
//import androidx.compose.animation.core.MutableTransitionState
//import androidx.compose.animation.core.RepeatMode
//import androidx.compose.animation.core.Spring
//import androidx.compose.animation.core.animateFloat
//import androidx.compose.animation.core.infiniteRepeatable
//import androidx.compose.animation.core.rememberInfiniteTransition
//import androidx.compose.animation.core.spring
//import androidx.compose.animation.core.tween
//import androidx.compose.animation.expandVertically
//import androidx.compose.animation.fadeIn
//import androidx.compose.animation.fadeOut
//import androidx.compose.animation.scaleIn
//import androidx.compose.animation.scaleOut
//import androidx.compose.animation.shrinkVertically
//import androidx.compose.foundation.ExperimentalFoundationApi
//import androidx.compose.foundation.background
//import androidx.compose.foundation.clickable
//import androidx.compose.foundation.combinedClickable
//import androidx.compose.foundation.layout.Arrangement
//import androidx.compose.foundation.layout.Box
//import androidx.compose.foundation.layout.Column
//import androidx.compose.foundation.layout.PaddingValues
//import androidx.compose.foundation.layout.Row
//import androidx.compose.foundation.layout.Spacer
//import androidx.compose.foundation.layout.fillMaxHeight
//import androidx.compose.foundation.layout.fillMaxSize
//import androidx.compose.foundation.layout.fillMaxWidth
//import androidx.compose.foundation.layout.height
//import androidx.compose.foundation.layout.imePadding
//import androidx.compose.foundation.layout.navigationBarsPadding
//import androidx.compose.foundation.layout.offset
//import androidx.compose.foundation.layout.padding
//import androidx.compose.foundation.layout.size
//import androidx.compose.foundation.layout.width
//import androidx.compose.foundation.layout.widthIn
//import androidx.compose.foundation.layout.wrapContentWidth
//import androidx.compose.foundation.lazy.LazyColumn
//import androidx.compose.foundation.shape.CircleShape
//import androidx.compose.foundation.shape.RoundedCornerShape
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.Reply
//import androidx.compose.material.icons.automirrored.filled.Send
//import androidx.compose.material.icons.filled.ArrowDownward
//import androidx.compose.material.icons.filled.AttachFile
//import androidx.compose.material.icons.filled.Close
//import androidx.compose.material.icons.filled.Description
//import androidx.compose.material.icons.filled.PhotoLibrary
//import androidx.compose.material3.DropdownMenu
//import androidx.compose.material3.DropdownMenuItem
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
//import androidx.compose.material3.ExtendedFloatingActionButton
//import androidx.compose.material3.FilledIconButton
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.IconButtonDefaults
//import androidx.compose.material3.ListItem
//import androidx.compose.material3.ListItemDefaults
//import androidx.compose.material3.LocalContentColor
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.ModalBottomSheet
//import androidx.compose.material3.Surface
//import androidx.compose.material3.Text
//import androidx.compose.material3.TextButton
//import androidx.compose.material3.TextField
//import androidx.compose.material3.TextFieldDefaults
//import androidx.compose.material3.toShape
//import androidx.compose.runtime.Composable
//import androidx.compose.runtime.LaunchedEffect
//import androidx.compose.runtime.derivedStateOf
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
//import androidx.compose.ui.graphics.Color
//import androidx.compose.ui.hapticfeedback.HapticFeedbackType
//import androidx.compose.ui.platform.LocalHapticFeedback
//import androidx.compose.ui.text.style.TextOverflow
//import androidx.compose.ui.unit.dp
//import androidx.window.core.layout.WindowSizeClass
//import coil3.compose.AsyncImage
//import io.github.vinceglb.filekit.FileKit
//import io.github.vinceglb.filekit.dialogs.FileKitType
//import io.github.vinceglb.filekit.dialogs.openFilePicker
//import io.github.vinceglb.filekit.readBytes
//import kotlinx.coroutines.launch
//import kotlinx.datetime.DateTimeUnit
//import kotlinx.datetime.TimeZone
//import kotlinx.datetime.plus
//import kotlinx.datetime.toLocalDateTime
//import kotlin.time.Clock
//import kotlin.time.Instant
//import market.femi.NAMESPACE_ROTA
//import market.femi.State
//import market.femi.chat.AppChatConvo
//import market.femi.chat.CHAT_COMMENT
//import market.femi.chat.CHAT_FIELD
//import market.femi.chat.CHAT_SHAPES
//import market.femi.chat.chatComments
//import market.femi.models.ASSET_LIST_FILE_MIME_IMAGE_JPG
//import market.femi.models.ASSET_LIST_FILE_MIME_IMAGE_PNG
//import market.femi.models.ASSET_LIST_FILE_MIME_TEXT_PLAIN
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CHAT_REPLY
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_CHAT_LIST_POST_RECIPIENT
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_ROTA
//import market.femi.models.GraphListLinkRef
//import market.femi.services.AssetService
//import market.femi.services.ChatService
//import market.femi.services.GraphService
//
//object RotaChatConvo : AppChatConvo {
//    @OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class, ExperimentalFoundationApi::class)
//    @Composable
//    operator fun invoke(state: State, postId: Long, modifier: Modifier) {
//        val chat = state.rotaApp.rotaChatThreadState
//        var error by remember(postId) { mutableStateOf("") }
//        var draft by remember(postId) { mutableStateOf("") }
//        var replyTo by remember(postId) { mutableStateOf<Int?>(null) }
//        val title = chat.title
//        val me = state.rotaUserListId.id()
//        val scope = rememberCoroutineScope()
//        val haptics = LocalHapticFeedback.current
//        val zone = TimeZone.currentSystemDefault()
//        val today = Clock.System.now().toLocalDateTime(zone).date
//        val clock = { time: Long ->
//            val local = Instant.fromEpochMilliseconds(time).toLocalDateTime(zone)
//            "${local.hour.toString().padStart(2, '0')}:${local.minute.toString().padStart(2, '0')}"
//        }
//        val day = { time: Long ->
//            val date = Instant.fromEpochMilliseconds(time).toLocalDateTime(zone).date
//            if (date == today) "Today" else if (date.plus(1, DateTimeUnit.DAY) == today) "Yesterday" else date.toString()
//        }
//        var answering by remember(postId) { mutableStateOf(false) }
//        var recipients by remember(postId) { mutableStateOf(GraphListLinkRef(ByteArray(0))) }
//        var bot by remember(postId) { mutableIntStateOf(-1) }
//        var reload by remember(postId) { mutableIntStateOf(0) }
//        var readTo by remember(postId) { mutableStateOf(0L) }
//        var shown by remember(postId) { mutableStateOf(false) }
//        LaunchedEffect(chat.messages.size) {
//            if (chat.follow) chat.listState.animateScrollToItem(chat.runs.size + 1)
//        }
//        LaunchedEffect(chat.listState.canScrollForward) {
//            if (!chat.listState.canScrollForward) chat.fresh = 0
//        }
//        val send = { text: String, reaction: String, quote: Long, picked: ByteArray? ->
//            scope.launch {
//                chat.sending = true
//                try {
//                    val attached = if (picked == null) emptyList() else {
//                        listOf(state.assetService.createListFile(namespace = chat.namespace, bytes = picked).id(0).toLong())
//                    }
//                    if (text.isNotEmpty() || reaction.isNotEmpty() || attached.isNotEmpty()) {
//                        val message = (listOf(text.replace(CHAT_FIELD, "").replace(CHAT_COMMENT, "")) + attached.map { it.toString() } + List(10 - attached.size) { "0" } + listOf(reaction, quote.toString())).joinToString(CHAT_FIELD) + CHAT_COMMENT
//                        val fields = state.chat.reply(namespace = chat.namespace, postId = postId, linkType = GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CHAT_REPLY, bytes = message.encodeToByteArray()).removeSuffix(CHAT_COMMENT).split(CHAT_FIELD)
//                        if (text.isNotEmpty()) {
//                            draft = ""
//                            replyTo = null
//                        }
//                        chat.add(me, fields)
//                    }
//                    if (bot >= 0 && reaction.isEmpty() && (text.isNotEmpty() || attached.isNotEmpty())) {
//                        chat.messages.add(Triple(chat.messages.last().first, recipients.bId(bot), ""))
//                        answering = true
//                        try {
//                            state.rotaService.aiRules(namespace = NAMESPACE_ROTA, postId = postId)
//                        } finally {
//                            reload += 1
//                            state.rotaApp.rotaGenerateState.reload += 1
//                        }
//                    }
//                } catch (e: Exception) {
//                    state.logger.e(e) { "[RotaChatConvo] ${e.message}" }
//                    error = e.toString()
//                }
//                chat.sending = false
//            }
//        }
//        LaunchedEffect(postId, reload) {
//            try {
//                if (reload == 0) {
//                    val reads = state.chat.listRead(namespace = chat.namespace, userId = me.toLong(), postId = postId, ops = ChatService.ListRead.OPS_USER_ID_EQ or ChatService.ListRead.OPS_POST_ID_EQ)
//                    readTo = if (reads.size == 0) 0L else reads.timestamp(0).toLong()
//                }
//                chat.show(chatComments(state, chat.namespace, state.chat.listReply(namespace = chat.namespace, postId = postId, ops = ChatService.ListReply.OPS_POST_ID_EQ), postId.toULong()))
//                shown = true
//                if (reload == 0) {
//                    recipients = state.graphService.listLink(namespace = chat.namespace, aId = postId, linkType = GRAPH_LIST_LINK_LINK_TYPE_CHAT_LIST_POST_RECIPIENT, ops = GraphService.ListLink.OPS_A_ID_EQ or GraphService.ListLink.OPS_LINK_TYPE_EQ)
//                    val bots = state.graphService.listLink(namespace = chat.namespace, linkType = GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_ROTA, ops = GraphService.ListLink.OPS_LINK_TYPE_EQ)
//                    val sentTo = (0 until recipients.size).firstOrNull { link -> (0 until bots.size).firstOrNull { bots.aId(it) == recipients.bId(link) } != null }
//                    bot = if (sentTo == null) -1 else sentTo
//                }
//            } catch (e: Exception) {
//                state.logger.e(e) { "[RotaChatConvo] ${e.message}" }
//                error = e.toString()
//            }
//            chat.loaded = true
//            answering = false
//        }
//        val seen by remember(postId) {
//            derivedStateOf {
//                val runs = chat.listState.layoutInfo.visibleItemsInfo.map { it.key }.filterIsInstance<Int>().filter { it < chat.messages.size }
//                if (!shown || runs.isEmpty()) 0L else {
//                    val next = chat.runs.indexOfFirst { it > runs.max() }
//                    chat.messages[(if (next == -1) chat.messages.size else chat.runs[next]) - 1].first
//                }
//            }
//        }
//        LaunchedEffect(seen) {
//            if (seen > readTo) {
//                try {
//                    val reads = state.chat.listRead(namespace = chat.namespace, userId = me.toLong(), postId = postId, ops = ChatService.ListRead.OPS_USER_ID_EQ or ChatService.ListRead.OPS_POST_ID_EQ)
//                    if (reads.size == 0) {
//                        state.chat.createListRead(namespace = chat.namespace, userId = me.toLong(), postId = postId, timestamp = seen.toULong())
//                    } else {
//                        state.chat.patchListReadTimestamp(namespace = chat.namespace, id = reads.id(0).toLong(), timestamp = seen.toULong())
//                    }
//                    readTo = seen
//                } catch (e: Exception) {
//                    state.logger.e(e) { "[RotaChatConvo] ${e.message}" }
//                    error = e.toString()
//                }
//            }
//        }
//        val tones = listOf(
//            MaterialTheme.colorScheme.primaryContainer to MaterialTheme.colorScheme.onPrimaryContainer,
//            MaterialTheme.colorScheme.secondaryContainer to MaterialTheme.colorScheme.onSecondaryContainer,
//            MaterialTheme.colorScheme.tertiaryContainer to MaterialTheme.colorScheme.onTertiaryContainer,
//        )
//        val initials = title.split(" ").take(2).joinToString("") { it.take(1) }.uppercase()
//        if (chat.sheet) {
//            ModalBottomSheet(onDismissRequest = { chat.sheet = false }) {
//                for ((label, icon) in listOf(
//                    "Photo library" to Icons.Filled.PhotoLibrary,
//                    "Document" to Icons.Filled.Description,
//                )) {
//                    ListItem(
//                        headlineContent = { Text(label) },
//                        leadingContent = { Icon(icon, contentDescription = null) },
//                        colors = ListItemDefaults.colors(containerColor = Color.Transparent),
//                        modifier = Modifier.clickable {
//                            chat.sheet = false
//                            scope.launch {
//                                val file = FileKit.openFilePicker(type = if (icon == Icons.Filled.PhotoLibrary) FileKitType.Image else FileKitType.File("txt", "csv"))
//                                if (file != null) {
//                                    chat.follow = true
//                                    send("", "", 0, file.readBytes())
//                                }
//                            }
//                        },
//                    )
//                }
//                Spacer(modifier = Modifier.height(24.dp))
//            }
//        }
//        Column(modifier = modifier) {
//            Box(modifier = Modifier.weight(1f).fillMaxWidth()) {
//                LazyColumn(
//                    state = chat.listState,
//                    modifier = Modifier
//                        .fillMaxSize()
//                        .wrapContentWidth(Alignment.CenterHorizontally)
//                        .widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)
//                        .fillMaxWidth(),
//                    contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 4.dp, bottom = 16.dp),
//                ) {
//                    if (error.isNotEmpty()) {
//                        item(key = "error") {
//                            Text(error, color = MaterialTheme.colorScheme.error, modifier = Modifier.padding(vertical = 16.dp))
//                        }
//                    }
//                    items(chat.runs.size, key = { chat.runs[it] }) { run ->
//                        val start = chat.runs[run]
//                        val end = if (run == chat.runs.size - 1) chat.messages.size else chat.runs[run + 1]
//                        val sender = chat.messages[start].second
//                        val mine = sender == me
//                        val tone = tones[(sender % tones.size.toULong()).toInt()]
//                        val shape = CHAT_SHAPES[(sender % CHAT_SHAPES.size.toULong()).toInt()]
//                        val newDay = run == 0 || day(chat.messages[start - 1].first) != day(chat.messages[start].first)
//                        Column(modifier = Modifier.animateItem().fillMaxWidth()) {
//                            if (newDay) {
//                                Box(modifier = Modifier.fillMaxWidth().padding(top = 12.dp), contentAlignment = Alignment.Center) {
//                                    Surface(shape = CircleShape, color = MaterialTheme.colorScheme.surfaceContainerHigh) {
//                                        Text(
//                                            day(chat.messages[start].first),
//                                            style = MaterialTheme.typography.labelMedium,
//                                            color = MaterialTheme.colorScheme.onSurfaceVariant,
//                                            modifier = Modifier.padding(horizontal = 12.dp, vertical = 4.dp),
//                                        )
//                                    }
//                                }
//                            }
//                            Box(modifier = Modifier.fillMaxWidth().padding(top = 14.dp)) {
//                                if (!mine) {
//                                    Box(modifier = Modifier.matchParentSize()) {
//                                        Column(
//                                            modifier = Modifier
//                                                .width(40.dp)
//                                                .fillMaxHeight()
//                                                .clip(RoundedCornerShape(20.dp))
//                                                .background(tone.first.copy(alpha = 0.35f)),
//                                            horizontalAlignment = Alignment.CenterHorizontally,
//                                        ) {
//                                            Box(
//                                                modifier = Modifier.size(40.dp).clip(shape.toShape()).background(tone.first),
//                                                contentAlignment = Alignment.Center,
//                                            ) {
//                                                Text(initials, style = MaterialTheme.typography.labelLarge, color = tone.second)
//                                            }
//                                        }
//                                    }
//                                }
//                                Column(
//                                    modifier = Modifier.fillMaxWidth().padding(start = if (mine) 0.dp else 50.dp),
//                                    horizontalAlignment = if (mine) Alignment.End else Alignment.Start,
//                                    verticalArrangement = Arrangement.spacedBy(2.dp),
//                                ) {
//                                    if (!mine) {
//                                        Text(
//                                            title,
//                                            style = MaterialTheme.typography.labelMedium,
//                                            color = MaterialTheme.colorScheme.onSurfaceVariant,
//                                            modifier = Modifier.padding(start = 4.dp, top = 2.dp),
//                                        )
//                                    }
//                                    for (position in start until end) {
//                                        val message = chat.messages[position]
//                                        val visible = remember { MutableTransitionState(position < chat.seeded) }.apply { targetState = true }
//                                        AnimatedVisibility(
//                                            visibleState = visible,
//                                            enter = fadeIn(tween(220)) +
//                                                scaleIn(spring(dampingRatio = Spring.DampingRatioMediumBouncy), initialScale = 0.85f),
//                                        ) {
//                                            Column(horizontalAlignment = if (mine) Alignment.End else Alignment.Start) {
//                                                var menu by remember { mutableStateOf(false) }
//                                                val bubble = if (mine) {
//                                                    RoundedCornerShape(
//                                                        topStart = 20.dp,
//                                                        topEnd = if (position == start) 20.dp else 6.dp,
//                                                        bottomEnd = if (position == end - 1) 20.dp else 6.dp,
//                                                        bottomStart = 20.dp,
//                                                    )
//                                                } else {
//                                                    RoundedCornerShape(
//                                                        topStart = if (position == start) 20.dp else 6.dp,
//                                                        topEnd = 20.dp,
//                                                        bottomEnd = 20.dp,
//                                                        bottomStart = if (position == end - 1) 20.dp else 6.dp,
//                                                    )
//                                                }
//                                                Box {
//                                                    Surface(
//                                                        shape = bubble,
//                                                        color = if (mine) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.surfaceContainerHigh,
//                                                        contentColor = if (mine) MaterialTheme.colorScheme.onPrimary else MaterialTheme.colorScheme.onSurface,
//                                                        modifier = Modifier
//                                                            .widthIn(max = 320.dp)
//                                                            .clip(bubble)
//                                                            .combinedClickable(
//                                                                onClick = {},
//                                                                onLongClick = {
//                                                                    haptics.performHapticFeedback(HapticFeedbackType.LongPress)
//                                                                    menu = true
//                                                                },
//                                                            ),
//                                                    ) {
//                                                        Column(modifier = Modifier.padding(horizontal = 14.dp, vertical = 10.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
//                                                            chat.quotes[position]?.let { quoted ->
//                                                                Surface(shape = MaterialTheme.shapes.small, color = LocalContentColor.current.copy(alpha = 0.12f)) {
//                                                                    Column(modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp)) {
//                                                                        Text(if (chat.messages[quoted].second == me) "You" else title, style = MaterialTheme.typography.labelMedium)
//                                                                        Text(chat.messages[quoted].third, style = MaterialTheme.typography.bodySmall, maxLines = 2, overflow = TextOverflow.Ellipsis)
//                                                                    }
//                                                                }
//                                                            }
//                                                            chat.attachments[position]?.let { attached ->
//                                                                for (file in attached) {
//                                                                    LaunchedEffect(file) {
//                                                                        if (chat.mimes[file] == null) {
//                                                                            try {
//                                                                                val files = state.assetService.listFile(namespace = chat.namespace, id = file, ops = AssetService.ListFile.OPS_ID_EQ)
//                                                                                if (files.size != 1) error("attachment $file is not one file you may read")
//                                                                                chat.mimes[file] = files.mime(0)
//                                                                            } catch (e: Exception) {
//                                                                                state.logger.e(e) { "[RotaChatConvo] ${e.message}" }
//                                                                                error = e.toString()
//                                                                            }
//                                                                        }
//                                                                    }
//                                                                    chat.mimes[file]?.let { mime ->
//                                                                        when (mime) {
//                                                                            ASSET_LIST_FILE_MIME_IMAGE_PNG, ASSET_LIST_FILE_MIME_IMAGE_JPG -> AsyncImage(
//                                                                                model = "${state.kv.apiUrl}/${chat.namespace}/$file.${if (mime == ASSET_LIST_FILE_MIME_IMAGE_PNG) "png" else "jpg"}",
//                                                                                contentDescription = null,
//                                                                                modifier = Modifier.widthIn(max = 280.dp).clip(MaterialTheme.shapes.medium),
//                                                                            )
//                                                                            ASSET_LIST_FILE_MIME_TEXT_PLAIN -> Surface(shape = MaterialTheme.shapes.small, color = LocalContentColor.current.copy(alpha = 0.12f)) {
//                                                                                Row(modifier = Modifier.padding(horizontal = 10.dp, vertical = 8.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
//                                                                                    Icon(Icons.Filled.Description, contentDescription = null)
//                                                                                    Text("$file.txt", style = MaterialTheme.typography.bodyMedium)
//                                                                                }
//                                                                            }
//                                                                            else -> error("attachment $file is not a png, jpg or text file")
//                                                                        }
//                                                                    }
//                                                                }
//                                                            }
//                                                            if (answering && position == chat.messages.size - 1) {
//                                                                val pulse = rememberInfiniteTransition()
//                                                                Row(modifier = Modifier.padding(vertical = 6.dp), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
//                                                                    for (dot in 0 until 3) {
//                                                                        val glow by pulse.animateFloat(
//                                                                            initialValue = 0.3f,
//                                                                            targetValue = 1f,
//                                                                            animationSpec = infiniteRepeatable(tween(durationMillis = 600, delayMillis = dot * 200), RepeatMode.Reverse),
//                                                                        )
//                                                                        Box(modifier = Modifier.size(8.dp).alpha(glow).background(MaterialTheme.colorScheme.onSurfaceVariant, CircleShape))
//                                                                    }
//                                                                }
//                                                            } else if (message.third.isNotEmpty()) Text(message.third, style = MaterialTheme.typography.bodyLarge)
//                                                        }
//                                                    }
//                                                    DropdownMenu(expanded = menu, onDismissRequest = { menu = false }) {
//                                                        Row(modifier = Modifier.padding(horizontal = 8.dp)) {
//                                                            for (emoji in listOf("👍", "❤️", "🙏", "✅")) {
//                                                                TextButton(onClick = {
//                                                                    menu = false
//                                                                    send("", emoji, message.first, null)
//                                                                }) {
//                                                                    Text(emoji, style = MaterialTheme.typography.titleMedium)
//                                                                }
//                                                            }
//                                                        }
//                                                        DropdownMenuItem(
//                                                            text = { Text("Reply") },
//                                                            leadingIcon = { Icon(Icons.AutoMirrored.Filled.Reply, contentDescription = null) },
//                                                            onClick = {
//                                                                replyTo = position
//                                                                menu = false
//                                                            },
//                                                        )
//                                                    }
//                                                }
//                                                chat.reactions[position]?.let { emoji ->
//                                                    Surface(
//                                                        shape = CircleShape,
//                                                        color = MaterialTheme.colorScheme.surfaceContainerHighest,
//                                                        shadowElevation = 1.dp,
//                                                        modifier = Modifier.offset(y = (-8).dp).padding(horizontal = 10.dp),
//                                                    ) {
//                                                        Text(emoji, modifier = Modifier.padding(horizontal = 8.dp, vertical = 2.dp))
//                                                    }
//                                                }
//                                            }
//                                        }
//                                    }
//                                    Text(
//                                        if (mine && end == chat.messages.size) "${clock(chat.messages[end - 1].first)} · Delivered" else clock(chat.messages[end - 1].first),
//                                        style = MaterialTheme.typography.labelSmall,
//                                        color = MaterialTheme.colorScheme.onSurfaceVariant,
//                                        modifier = Modifier.padding(horizontal = 8.dp, vertical = 4.dp),
//                                    )
//                                }
//                            }
//                        }
//                    }
//                }
//                androidx.compose.animation.AnimatedVisibility(
//                    visible = chat.listState.canScrollForward,
//                    enter = scaleIn(spring(dampingRatio = Spring.DampingRatioMediumBouncy)) + fadeIn(),
//                    exit = scaleOut() + fadeOut(),
//                    modifier = Modifier.align(Alignment.BottomEnd).padding(16.dp),
//                ) {
//                    ExtendedFloatingActionButton(
//                        onClick = {
//                            chat.follow = true
//                            chat.fresh = 0
//                            scope.launch { chat.listState.animateScrollToItem(chat.runs.size + 1) }
//                        },
//                        icon = { Icon(Icons.Filled.ArrowDownward, contentDescription = null) },
//                        text = { Text(if (chat.fresh > 0) "${chat.fresh} new" else "Latest") },
//                    )
//                }
//            }
//            Surface(color = MaterialTheme.colorScheme.surfaceContainer) {
//                Column(
//                    modifier = Modifier
//                        .fillMaxWidth()
//                        .navigationBarsPadding()
//                        .imePadding()
//                        .wrapContentWidth(Alignment.CenterHorizontally)
//                        .widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)
//                        .fillMaxWidth()
//                        .padding(horizontal = 12.dp, vertical = 8.dp),
//                    verticalArrangement = Arrangement.spacedBy(8.dp),
//                ) {
//                    AnimatedVisibility(visible = replyTo != null, enter = expandVertically() + fadeIn(), exit = shrinkVertically() + fadeOut()) {
//                        replyTo?.let { quoted ->
//                            Surface(shape = MaterialTheme.shapes.large, color = MaterialTheme.colorScheme.surfaceContainerHighest) {
//                                Row(modifier = Modifier.padding(start = 16.dp), verticalAlignment = Alignment.CenterVertically) {
//                                    Column(modifier = Modifier.weight(1f).padding(vertical = 10.dp)) {
//                                        Text(
//                                            if (chat.messages[quoted].second == me) "Replying to yourself" else "Replying to $title",
//                                            style = MaterialTheme.typography.labelMedium,
//                                            color = MaterialTheme.colorScheme.primary,
//                                        )
//                                        Text(chat.messages[quoted].third, style = MaterialTheme.typography.bodySmall, maxLines = 1, overflow = TextOverflow.Ellipsis)
//                                    }
//                                    IconButton(onClick = { replyTo = null }) {
//                                        Icon(Icons.Filled.Close, contentDescription = "Cancel reply")
//                                    }
//                                }
//                            }
//                        }
//                    }
//                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(4.dp)) {
//                        IconButton(onClick = { chat.sheet = true }) {
//                            Icon(Icons.Filled.AttachFile, contentDescription = "Attach")
//                        }
//                        TextField(
//                            value = draft,
//                            onValueChange = { draft = it },
//                            placeholder = { Text("Message") },
//                            maxLines = 5,
//                            shape = MaterialTheme.shapes.extraLarge,
//                            colors = TextFieldDefaults.colors(
//                                focusedIndicatorColor = Color.Transparent,
//                                unfocusedIndicatorColor = Color.Transparent,
//                                disabledIndicatorColor = Color.Transparent,
//                            ),
//                            modifier = Modifier.weight(1f),
//                        )
//                        FilledIconButton(
//                            onClick = {
//                                haptics.performHapticFeedback(HapticFeedbackType.Confirm)
//                                val quoted = replyTo
//                                send(draft.trim(), "", if (quoted == null) 0 else chat.messages[quoted].first, null)
//                                chat.follow = true
//                            },
//                            enabled = !chat.sending && draft.isNotBlank(),
//                            shapes = IconButtonDefaults.shapes(),
//                        ) {
//                            Icon(Icons.AutoMirrored.Filled.Send, contentDescription = "Send")
//                        }
//                    }
//                }
//            }
//        }
//    }
//}
//