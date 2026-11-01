package market.femi.chat

import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.consumeWindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.input.clearText
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.automirrored.filled.Chat
import androidx.compose.material.icons.automirrored.filled.Login
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.Clear
import androidx.compose.material.icons.filled.Forum
import androidx.compose.material.icons.filled.MarkChatRead
import androidx.compose.material.icons.filled.PushPin
import androidx.compose.material.icons.filled.Search
import androidx.compose.material.icons.filled.SearchOff
import androidx.compose.material.icons.filled.Work
import androidx.compose.material3.Badge
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FloatingActionButtonMenu
import androidx.compose.material3.FloatingActionButtonMenuItem
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ListItem
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialShapes
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SearchBar
import androidx.compose.material3.SearchBarDefaults
import androidx.compose.material3.SwipeToDismissBox
import androidx.compose.material3.SwipeToDismissBoxValue
import androidx.compose.material3.Text
import androidx.compose.material3.ToggleFloatingActionButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.adaptive.ExperimentalMaterial3AdaptiveApi
import androidx.compose.material3.adaptive.layout.AnimatedPane
import androidx.compose.material3.adaptive.layout.ListDetailPaneScaffold
import androidx.compose.material3.adaptive.navigation.rememberListDetailPaneScaffoldNavigator
import androidx.compose.material3.rememberSearchBarState
import androidx.compose.material3.rememberSwipeToDismissBoxState
import androidx.compose.material3.toShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.window.core.layout.WindowSizeClass
import femi.app.shared.generated.resources.Res
import femi.app.shared.generated.resources.care_nav_chat
import femi.app.shared.generated.resources.chat_find_a_job
import femi.app.shared.generated.resources.chat_staff_login
import femi.app.shared.generated.resources.chat_start_chat
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import market.femi.State
import org.jetbrains.compose.resources.stringResource

val CHAT_DEMO_TITLES = listOf("Clock out - Ivy", "Nadia Brooks", "Clock in - Ivy", "Office", "Tom Reid", "Night handover", "Ola Ade", "Priya Shah")
val CHAT_DEMO_LAST = listOf(
    "You're clocked out. Thanks, Sam, have a good afternoon.",
    "Could you swap Thursday evening with me?",
    "You're clocked in at 09:31. Enjoy the visit.",
    "Next week's rota is out. Please check your Tuesday.",
    "Keys are back in the key safe 👍",
    "Slept well, fluids charted at 06:00.",
    "See you at the handover 🙂",
    "Can you bring the spare gloves?",
)
val CHAT_DEMO_TIMES = listOf("10:34", "10:12", "09:31", "Yesterday", "Mon", "Mon", "Sun", "Sun")
val CHAT_DEMO_UNREAD = listOf(0, 2, 0, 1, 0, 0, 0, 3)
val CHAT_DEMO_TODAY = 3
val CHAT_DEMO_ON_SHIFT = listOf(1, 4, 6, 7)

@OptIn(ExperimentalMaterial3ExpressiveApi::class)
val CHAT_DEMO_SHAPES = listOf(
    MaterialShapes.Cookie9Sided,
    MaterialShapes.Circle,
    MaterialShapes.Clover4Leaf,
    MaterialShapes.Sunny,
    MaterialShapes.Cookie6Sided,
    MaterialShapes.Arch,
    MaterialShapes.SoftBurst,
    MaterialShapes.Pill,
)

@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class, ExperimentalMaterial3AdaptiveApi::class)
@Composable
fun ChatPost(state: State) {
    var expanded by remember { mutableStateOf(false) }
    var unreadOnly by remember { mutableStateOf(false) }
    var loaded by remember { mutableStateOf(false) }
    val unreadCounts = remember { mutableStateListOf(*CHAT_DEMO_UNREAD.toTypedArray()) }
    val pinned = remember { mutableStateListOf<Int>() }
    val searchBarState = rememberSearchBarState()
    val textFieldState = rememberTextFieldState()
    val navigator = rememberListDetailPaneScaffoldNavigator<Long>()
    val scope = rememberCoroutineScope()
    val wide = navigator.scaffoldDirective.maxHorizontalPartitions > 1
    var selected by remember { mutableStateOf<Long?>(null) }
    val query = textFieldState.text.toString().trim()
    val shown = CHAT_DEMO_TITLES.indices.filter { index ->
        (!unreadOnly || unreadCounts[index] > 0) &&
            (query.isEmpty() || CHAT_DEMO_TITLES[index].contains(query, ignoreCase = true) || CHAT_DEMO_LAST[index].contains(query, ignoreCase = true))
    }
    val sections = listOf(
        "Pinned" to pinned.filter { it in shown },
        "Today" to shown.filter { it < CHAT_DEMO_TODAY && it !in pinned },
        "Earlier" to shown.filter { it >= CHAT_DEMO_TODAY && it !in pinned },
    )
    val unread = unreadCounts.sum()
    val tones = listOf(
        MaterialTheme.colorScheme.primaryContainer to MaterialTheme.colorScheme.onPrimaryContainer,
        MaterialTheme.colorScheme.secondaryContainer to MaterialTheme.colorScheme.onSecondaryContainer,
        MaterialTheme.colorScheme.tertiaryContainer to MaterialTheme.colorScheme.onTertiaryContainer,
    )
    val open = { index: Int ->
        unreadCounts[index] = 0
        if (wide) {
            selected = (index + 1).toLong()
        } else {
            // state.nav.openChatThread((index + 1).toLong())
        }
        Unit
    }
    val shimmer = rememberInfiniteTransition()
    val glow by shimmer.animateFloat(
        initialValue = 0.4f,
        targetValue = 1f,
        animationSpec = infiniteRepeatable(tween(durationMillis = 700), RepeatMode.Reverse),
    )
    LaunchedEffect(Unit) {
        delay(700)
        loaded = true
    }
    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text(stringResource(Res.string.care_nav_chat), maxLines = 1, overflow = TextOverflow.Ellipsis) },
                subtitle = { Text(if (unread == 0) "${CHAT_DEMO_TITLES.size} conversations" else "${CHAT_DEMO_TITLES.size} conversations · $unread unread") },
                navigationIcon = {
                    IconButton(onClick = { state.nav.goBack() }) {
                        Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back")
                    }
                },
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = MaterialTheme.colorScheme.primaryContainer,
                    titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
                    subtitleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
                ),
            )
        },
        floatingActionButton = {
            FloatingActionButtonMenu(
                expanded = expanded,
                button = {
                    ToggleFloatingActionButton(checked = expanded, onCheckedChange = { expanded = it }) {
                        Icon(Icons.Filled.Add, contentDescription = null)
                    }
                },
            ) {
                FloatingActionButtonMenuItem(
                    onClick = {
                        expanded = false
                        // state.nav.openChatThread(null)
                    },
                    text = { Text(stringResource(Res.string.chat_staff_login)) },
                    icon = { Icon(Icons.AutoMirrored.Filled.Login, contentDescription = null) },
                )
                FloatingActionButtonMenuItem(
                    onClick = {},
                    text = { Text(stringResource(Res.string.chat_find_a_job)) },
                    icon = { Icon(Icons.Filled.Work, contentDescription = null) },
                )
                FloatingActionButtonMenuItem(
                    onClick = {},
                    text = { Text(stringResource(Res.string.chat_start_chat)) },
                    icon = { Icon(Icons.AutoMirrored.Filled.Chat, contentDescription = null) },
                )
            }
        },
    ) { padding ->
        ListDetailPaneScaffold(
            directive = navigator.scaffoldDirective,
            value = navigator.scaffoldValue,
            modifier = Modifier.padding(padding).consumeWindowInsets(padding),
            listPane = {
                AnimatedPane {
                    LazyColumn(
                        modifier = Modifier
                            .fillMaxSize()
                            .wrapContentWidth(Alignment.CenterHorizontally)
                            .widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)
                            .fillMaxWidth(),
                        contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 16.dp, bottom = 96.dp),
                        verticalArrangement = Arrangement.spacedBy(2.dp),
                    ) {
                        item(key = "search") {
                            SearchBar(
                                state = searchBarState,
                                modifier = Modifier.fillMaxWidth(),
                                inputField = {
                                    SearchBarDefaults.InputField(
                                        modifier = Modifier.fillMaxWidth(),
                                        textFieldState = textFieldState,
                                        searchBarState = searchBarState,
                                        onSearch = {},
                                        placeholder = { Text("Search chats") },
                                        leadingIcon = { Icon(Icons.Filled.Search, contentDescription = null) },
                                        trailingIcon = {
                                            if (query.isNotEmpty()) {
                                                IconButton(onClick = { textFieldState.clearText() }) {
                                                    Icon(Icons.Filled.Clear, contentDescription = "Clear search")
                                                }
                                            }
                                        },
                                        shape = MaterialTheme.shapes.extraLarge,
                                    )
                                },
                            )
                        }
                        item(key = "filters") {
                            Row(modifier = Modifier.padding(top = 10.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                FilterChip(selected = !unreadOnly, onClick = { unreadOnly = false }, label = { Text("All") })
                                FilterChip(selected = unreadOnly, onClick = { unreadOnly = true }, label = { Text("Unread") })
                            }
                        }
                        if (query.isEmpty() && !unreadOnly) item(key = "shift") {
                            Column(modifier = Modifier.animateItem().padding(top = 16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                                Text("On shift now", style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.primary, modifier = Modifier.padding(start = 8.dp))
                                LazyRow(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                                    items(CHAT_DEMO_ON_SHIFT.size) { position ->
                                        val index = CHAT_DEMO_ON_SHIFT[position]
                                        val tone = tones[index % tones.size]
                                        Column(
                                            modifier = Modifier
                                                .clip(MaterialTheme.shapes.large)
                                                .clickable { open(index) }
                                                .padding(8.dp),
                                            horizontalAlignment = Alignment.CenterHorizontally,
                                            verticalArrangement = Arrangement.spacedBy(6.dp),
                                        ) {
                                            Box {
                                                Box(
                                                    modifier = Modifier.size(60.dp).clip(CHAT_DEMO_SHAPES[index].toShape()).background(tone.first),
                                                    contentAlignment = Alignment.Center,
                                                ) {
                                                    Text(
                                                        CHAT_DEMO_TITLES[index].split(" ").take(2).joinToString("") { it.take(1) }.uppercase(),
                                                        style = MaterialTheme.typography.titleMedium,
                                                        color = tone.second,
                                                    )
                                                }
                                                Box(
                                                    modifier = Modifier
                                                        .align(Alignment.BottomEnd)
                                                        .size(16.dp)
                                                        .clip(CircleShape)
                                                        .background(MaterialTheme.colorScheme.tertiary)
                                                        .border(3.dp, MaterialTheme.colorScheme.surface, CircleShape),
                                                )
                                            }
                                            Text(CHAT_DEMO_TITLES[index].split(" ").first(), style = MaterialTheme.typography.labelMedium)
                                        }
                                    }
                                }
                            }
                        }
                        if (!loaded) {
                            for (placeholder in 0 until 4) item(key = "placeholder$placeholder") {
                                ListItem(
                                    headlineContent = { Box(modifier = Modifier.width(140.dp).height(14.dp).alpha(glow).clip(CircleShape).background(MaterialTheme.colorScheme.surfaceContainerHighest)) },
                                    supportingContent = { Box(modifier = Modifier.padding(top = 8.dp).width(220.dp).height(12.dp).alpha(glow).clip(CircleShape).background(MaterialTheme.colorScheme.surfaceContainerHighest)) },
                                    leadingContent = { Box(modifier = Modifier.size(48.dp).alpha(glow).clip(CircleShape).background(MaterialTheme.colorScheme.surfaceContainerHighest)) },
                                    colors = ListItemDefaults.colors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
                                    modifier = Modifier
                                        .padding(top = if (placeholder == 0) 16.dp else 0.dp)
                                        .clip(
                                            RoundedCornerShape(
                                                topStart = if (placeholder == 0) 24.dp else 4.dp,
                                                topEnd = if (placeholder == 0) 24.dp else 4.dp,
                                                bottomStart = if (placeholder == 3) 24.dp else 4.dp,
                                                bottomEnd = if (placeholder == 3) 24.dp else 4.dp,
                                            ),
                                        ),
                                )
                            }
                        }
                        if (loaded && shown.isEmpty()) item(key = "empty") {
                            Column(
                                modifier = Modifier.fillMaxWidth().padding(vertical = 48.dp),
                                horizontalAlignment = Alignment.CenterHorizontally,
                                verticalArrangement = Arrangement.spacedBy(12.dp),
                            ) {
                                Icon(Icons.Filled.SearchOff, contentDescription = null, modifier = Modifier.size(48.dp), tint = MaterialTheme.colorScheme.onSurfaceVariant)
                                Text("No chats match", style = MaterialTheme.typography.titleMedium)
                                Text("Try a name or a word from a message.", style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
                            }
                        }
                        if (loaded) for ((label, rows) in sections) {
                            if (rows.isEmpty()) continue
                            item(key = label) {
                                Text(
                                    text = label,
                                    style = MaterialTheme.typography.labelLarge,
                                    color = MaterialTheme.colorScheme.primary,
                                    modifier = Modifier.animateItem().padding(start = 8.dp, top = 20.dp, bottom = 8.dp),
                                )
                            }
                            for ((position, index) in rows.withIndex()) item(key = "chat$index") {
                                val tone = tones[index % tones.size]
                                val waiting = unreadCounts[index] > 0
                                val rowShape = RoundedCornerShape(
                                    topStart = if (position == 0) 24.dp else 4.dp,
                                    topEnd = if (position == 0) 24.dp else 4.dp,
                                    bottomStart = if (position == rows.size - 1) 24.dp else 4.dp,
                                    bottomEnd = if (position == rows.size - 1) 24.dp else 4.dp,
                                )
                                val swipe = rememberSwipeToDismissBoxState()
                                SwipeToDismissBox(
                                    state = swipe,
                                    modifier = Modifier.animateItem().clip(rowShape),
                                    onDismiss = { direction ->
                                        if (direction == SwipeToDismissBoxValue.StartToEnd) {
                                            unreadCounts[index] = if (unreadCounts[index] > 0) 0 else 1
                                        } else if (index in pinned) {
                                            pinned.remove(index)
                                        } else {
                                            pinned.add(index)
                                        }
                                        scope.launch { swipe.reset() }
                                    },
                                    backgroundContent = {
                                        val startToEnd = swipe.dismissDirection == SwipeToDismissBoxValue.StartToEnd
                                        Row(
                                            modifier = Modifier
                                                .fillMaxSize()
                                                .background(if (startToEnd) MaterialTheme.colorScheme.secondaryContainer else MaterialTheme.colorScheme.tertiaryContainer)
                                                .padding(horizontal = 24.dp),
                                            verticalAlignment = Alignment.CenterVertically,
                                            horizontalArrangement = if (startToEnd) Arrangement.Start else Arrangement.End,
                                        ) {
                                            if (startToEnd) {
                                                Icon(Icons.Filled.MarkChatRead, contentDescription = null, tint = MaterialTheme.colorScheme.onSecondaryContainer)
                                                Spacer(modifier = Modifier.width(12.dp))
                                                Text(if (waiting) "Mark read" else "Mark unread", color = MaterialTheme.colorScheme.onSecondaryContainer, style = MaterialTheme.typography.labelLarge)
                                            } else {
                                                Text(if (index in pinned) "Unpin" else "Pin", color = MaterialTheme.colorScheme.onTertiaryContainer, style = MaterialTheme.typography.labelLarge)
                                                Spacer(modifier = Modifier.width(12.dp))
                                                Icon(Icons.Filled.PushPin, contentDescription = null, tint = MaterialTheme.colorScheme.onTertiaryContainer)
                                            }
                                        }
                                    },
                                ) {
                                    ListItem(
                                        headlineContent = { Text(CHAT_DEMO_TITLES[index], maxLines = 1, overflow = TextOverflow.Ellipsis) },
                                        supportingContent = {
                                            Text(
                                                CHAT_DEMO_LAST[index],
                                                maxLines = 1,
                                                overflow = TextOverflow.Ellipsis,
                                                color = if (waiting) MaterialTheme.colorScheme.onSurface else MaterialTheme.colorScheme.onSurfaceVariant,
                                            )
                                        },
                                        leadingContent = {
                                            Box(
                                                modifier = Modifier.size(48.dp).clip(CHAT_DEMO_SHAPES[index].toShape()).background(tone.first),
                                                contentAlignment = Alignment.Center,
                                            ) {
                                                Text(
                                                    text = CHAT_DEMO_TITLES[index].split(" ").take(2).joinToString("") { it.take(1) }.uppercase(),
                                                    style = MaterialTheme.typography.titleMedium,
                                                    color = tone.second,
                                                )
                                            }
                                        },
                                        trailingContent = {
                                            Column(horizontalAlignment = Alignment.End, verticalArrangement = Arrangement.spacedBy(6.dp)) {
                                                Text(
                                                    CHAT_DEMO_TIMES[index],
                                                    style = MaterialTheme.typography.labelMedium,
                                                    color = if (waiting) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant,
                                                )
                                                if (waiting) Badge { Text("${unreadCounts[index]}") }
                                            }
                                        },
                                        colors = ListItemDefaults.colors(
                                            containerColor = if (wide && selected == (index + 1).toLong()) MaterialTheme.colorScheme.secondaryContainer else MaterialTheme.colorScheme.surfaceContainerLow,
                                        ),
                                        modifier = Modifier
                                            .fillMaxWidth()
                                            .clickable { open(index) },
                                    )
                                }
                            }
                        }
                    }
                }
            },
            detailPane = {
                AnimatedPane {
                    if (selected == null) {
                        Column(
                            modifier = Modifier.fillMaxSize(),
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.spacedBy(12.dp, Alignment.CenterVertically),
                        ) {
                            Icon(Icons.Filled.Forum, contentDescription = null, modifier = Modifier.size(64.dp), tint = MaterialTheme.colorScheme.primary)
                            Text("Pick a chat", style = MaterialTheme.typography.titleLarge)
                            Text("Your conversations open here.", style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                    } else {
                        key(selected) {
                            ChatConversation(remember(selected) { ChatThreadState(selected) }, Modifier.fillMaxSize())
                        }
                    }
                }
            },
        )
    }
}
