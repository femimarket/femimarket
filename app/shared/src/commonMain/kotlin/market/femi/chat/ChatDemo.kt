//package market.femi.chat
//
//import androidx.compose.foundation.background
//import androidx.compose.foundation.clickable
//import androidx.compose.foundation.layout.Arrangement
//import androidx.compose.foundation.layout.Box
//import androidx.compose.foundation.layout.BoxWithConstraints
//import androidx.compose.foundation.horizontalScroll
//import androidx.compose.foundation.layout.Column
//import androidx.compose.foundation.rememberScrollState
//import androidx.compose.foundation.layout.ExperimentalLayoutApi
//import androidx.compose.foundation.layout.PaddingValues
//import androidx.compose.foundation.layout.Row
//import androidx.compose.foundation.layout.Spacer
//import androidx.compose.foundation.layout.fillMaxHeight
//import androidx.compose.foundation.layout.fillMaxSize
//import androidx.compose.foundation.layout.fillMaxWidth
//import androidx.compose.foundation.layout.padding
//import androidx.compose.foundation.layout.size
//import androidx.compose.foundation.layout.width
//import androidx.compose.foundation.layout.widthIn
//import androidx.compose.foundation.layout.wrapContentWidth
//import androidx.compose.foundation.lazy.LazyColumn
//import androidx.compose.foundation.lazy.LazyRow
//import androidx.compose.foundation.lazy.rememberLazyListState
//import androidx.compose.foundation.shape.RoundedCornerShape
//import androidx.compose.foundation.text.input.TextFieldLineLimits
//import androidx.compose.foundation.text.input.clearText
//import androidx.compose.foundation.text.input.rememberTextFieldState
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.ArrowBack
//import androidx.compose.material.icons.automirrored.filled.KeyboardArrowRight
//import androidx.compose.material.icons.automirrored.filled.Send
//import androidx.compose.material.icons.filled.BookmarkAdd
//import androidx.compose.material.icons.filled.ArrowDropDown
//import androidx.compose.material.icons.filled.Bookmarks
//import androidx.compose.material3.AlertDialog
//import androidx.compose.material.icons.filled.Clear
//import androidx.compose.material.icons.filled.FilterList
//import androidx.compose.material.icons.filled.MarkChatRead
//import androidx.compose.material.icons.filled.PushPin
//import androidx.compose.material.icons.filled.Search
//import androidx.compose.material3.Badge
//import androidx.compose.material3.BadgedBox
//import androidx.compose.material3.Button
//import androidx.compose.material3.InputChip
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
//import androidx.compose.material3.FilterChip
//import androidx.compose.material3.HorizontalDivider
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.RadioButton
//import androidx.compose.material3.ListItem
//import androidx.compose.material3.ListItemDefaults
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.OutlinedTextField
//import androidx.compose.material3.Scaffold
//import androidx.compose.material3.SearchBar
//import androidx.compose.material3.SearchBarDefaults
//import androidx.compose.material3.SwipeToDismissBox
//import androidx.compose.material3.SwipeToDismissBoxValue
//import androidx.compose.material3.Text
//import androidx.compose.material3.TextButton
//import androidx.compose.material3.TextField
//import androidx.compose.material3.TopAppBar
//import androidx.compose.material3.TopAppBarDefaults
//import androidx.compose.material3.rememberSearchBarState
//import androidx.compose.material3.rememberSwipeToDismissBoxState
//import androidx.compose.material3.toShape
//import androidx.compose.runtime.Composable
//import androidx.compose.runtime.LaunchedEffect
//import androidx.compose.runtime.getValue
//import androidx.compose.runtime.mutableIntStateOf
//import androidx.compose.runtime.mutableStateListOf
//import androidx.compose.runtime.mutableStateMapOf
//import androidx.compose.runtime.mutableStateOf
//import androidx.compose.runtime.remember
//import androidx.compose.runtime.rememberCoroutineScope
//import androidx.compose.runtime.setValue
//import androidx.compose.runtime.snapshots.SnapshotStateList
//import androidx.compose.runtime.snapshots.SnapshotStateMap
//import androidx.compose.ui.Alignment
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.draw.clip
//import androidx.compose.ui.text.style.TextOverflow
//import androidx.compose.ui.unit.dp
//import io.ktor.client.request.get
//import io.ktor.client.statement.bodyAsText
//import kotlinx.coroutines.launch
//import androidx.window.core.layout.WindowSizeClass
//import kotlin.time.Clock
//import market.femi.NAMESPACE_CARE
//import market.femi.State
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CHAT_REPLY
//import market.femi.services.ChatService
//
//@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class, ExperimentalLayoutApi::class)
//@Composable
//fun ChatDemo(state: State) {
//    val now = remember { (Clock.System.now().toEpochMilliseconds() / 60_000).toInt() }
//    val people = remember { mutableStateListOf<String>() }
//    val personIds = remember { mutableStateMapOf<String, List<Long>>() }
//    val postIds = remember { mutableStateListOf<Long>() }
//    val postOwner = remember { mutableStateListOf<String>() }
//    val postReplies = remember { mutableStateListOf<SnapshotStateList<Triple<String, String, Int>>>() }
//    val postReads = remember { mutableStateListOf<SnapshotStateMap<String, Int>>() }
//    val readIds = remember { mutableStateListOf<Long>() }
//    val postPinned = remember { mutableStateListOf<Boolean>() }
//    val pinIds = remember { mutableStateListOf<Long>() }
//    var loaded by remember { mutableStateOf(false) }
//    val count = postIds.size
//    val nameOf = { userId: ULong -> personIds.entries.firstOrNull { userId.toLong() in it.value }.let { if (it == null) "$userId" else it.key } }
//    val learn: suspend (List<Long>) -> List<String> = { ids ->
//        if (ids.isEmpty()) emptyList() else {
//            val names = state.user.getName1000(namespace = NAMESPACE_CARE, bytes = ids.joinToString(",").encodeToByteArray()).decodeToString().split("\u001f")
//            if (names.size != ids.size) error("getName1000 answered ${names.size} names for ${ids.size} ids")
//            for (slot in ids.indices) {
//                personIds[names[slot]] = (if (personIds.containsKey(names[slot])) personIds.getValue(names[slot]) else emptyList()).let { if (ids[slot] in it) it else it + ids[slot] }
//                if (names[slot] !in people) people.add(names[slot])
//            }
//            names
//        }
//    }
//    LaunchedEffect(Unit) {
//        if (state.userListId.size == 0) error("the chat demo needs a care login")
//        val me = state.userListId.id()
//        personIds["You"] = listOf(me.toLong())
//        people.add("You")
//        val posts = state.chat.listPost(namespace = NAMESPACE_CARE)
//        val replies = state.chat.listReply(namespace = NAMESPACE_CARE)
//        val reads = state.chat.listRead(namespace = NAMESPACE_CARE, userId = me.toLong(), ops = ChatService.ListRead.OPS_USER_ID_EQ)
//        val pins = state.chat.pin(namespace = NAMESPACE_CARE, userId = me.toLong(), ops = ChatService.Pin.OPS_USER_ID_EQ)
//        if (posts.size == 1000 || replies.size == 1000) error("a read of 1,000 posts or replies is cut short: ${posts.size} posts, ${replies.size} replies")
//        val senders = mutableListOf<Long>()
//        for (index in 0 until posts.size) if (posts.userId(index) != me && posts.userId(index).toLong() !in senders) senders.add(posts.userId(index).toLong())
//        for (reply in 0 until replies.size) if (replies.userId(reply) != me && replies.userId(reply).toLong() !in senders) senders.add(replies.userId(reply).toLong())
//        learn(senders)
//        for (index in 0 until posts.size) {
//            val comments = mutableStateListOf<Triple<String, String, Int>>()
//            val seen = mutableStateMapOf<String, Int>()
//            for (reply in 0 until replies.size) if (replies.postId(reply) == posts.id(index)) {
//                val file = state.http.client.get("${state.kv.apiUrl}/$NAMESPACE_CARE/${replies.assetId(reply)}.txt").bodyAsText()
//                for (comment in file.removeSuffix(CHAT_COMMENT).split(CHAT_COMMENT)) if (comment.isNotEmpty()) {
//                    val fields = comment.split(CHAT_FIELD)
//                    comments.add(Triple(nameOf(replies.userId(reply)), fields[1], (fields[0].toLong() / 60_000).toInt()))
//                    seen[nameOf(replies.userId(reply))] = maxOf(if (seen.containsKey(nameOf(replies.userId(reply)))) seen.getValue(nameOf(replies.userId(reply))) else 0, (fields[0].toLong() / 60_000).toInt())
//                }
//            }
//            val read = (0 until reads.size).firstOrNull { reads.postId(it) == posts.id(index) }
//            if (read != null) seen["You"] = maxOf(if (seen.containsKey("You")) seen.getValue("You") else 0, (reads.timestamp(read).toLong() / 60_000).toInt())
//            val pin = (0 until pins.size).firstOrNull { pins.postId(it) == posts.id(index) }
//            postIds.add(posts.id(index).toLong())
//            postOwner.add(nameOf(posts.userId(index)))
//            postReplies.add(comments)
//            postReads.add(seen)
//            readIds.add(if (read == null) 0 else reads.id(read).toLong())
//            postPinned.add(pin != null && pins.pinned(pin).toInt() == 1)
//            pinIds.add(if (pin == null) 0 else pins.id(pin).toLong())
//        }
//        loaded = true
//    }
//    val textFieldState = rememberTextFieldState()
//    val searchBarState = rememberSearchBarState()
//    val query = textFieldState.text.toString().trim()
//    var filter by remember { mutableStateOf("All") }
//    val pickedStarted = remember { mutableStateListOf<String>() }
//    val pickedReplied = remember { mutableStateListOf<String>() }
//    var time by remember { mutableStateOf("Any time") }
//    var page by remember { mutableStateOf("posts") }
//    var back by remember { mutableStateOf("filters") }
//    val personTextFieldState = rememberTextFieldState()
//    val personQuery = personTextFieldState.text.toString().trim()
//    val found = remember { mutableStateListOf<String>() }
//    var searching by remember { mutableStateOf(false) }
//    LaunchedEffect(personQuery, page) {
//        found.clear()
//        if ((page == "started" || page == "replied") && personQuery.isNotEmpty()) {
//            searching = true
//            val ids = state.user.nameSearch(namespace = NAMESPACE_CARE, bytes = personQuery.encodeToByteArray()).decodeToString().split(",").filter { it.isNotEmpty() }.map { it.toLong() }.filter { it != state.userListId.id().toLong() }
//            val names = learn(ids)
//            if (personQuery.split(" ", "-").filter { it.isNotEmpty() }.all { typed -> "You".startsWith(typed, ignoreCase = true) }) found.add("You")
//            for (name in names) if (name !in found) found.add(name)
//            searching = false
//        }
//    }
//    val savedStarted = remember { mutableStateListOf<List<String>>() }
//    val savedReplied = remember { mutableStateListOf<List<String>>() }
//    val savedTime = remember { mutableStateListOf<String>() }
//    val savedName = remember { mutableStateListOf<String>() }
//    val savedCounts = remember { mutableStateListOf<Int>() }
//    val nameTextFieldState = rememberTextFieldState()
//    var naming by remember { mutableStateOf(false) }
//    var open by remember { mutableIntStateOf(-1) }
//    var shownPost by remember { mutableIntStateOf(0) }
//    var draft by remember { mutableStateOf("") }
//    val filtered = remember { mutableStateListOf<Long>() }
//    var filteredFor by remember { mutableStateOf("") }
//    val scope = rememberCoroutineScope()
//    val tones = listOf(
//        MaterialTheme.colorScheme.primaryContainer to MaterialTheme.colorScheme.onPrimaryContainer,
//        MaterialTheme.colorScheme.secondaryContainer to MaterialTheme.colorScheme.onSecondaryContainer,
//        MaterialTheme.colorScheme.tertiaryContainer to MaterialTheme.colorScheme.onTertiaryContainer,
//    )
//    val label = { minutes: Int -> if (minutes < 60) "${minutes}m" else if (minutes < 1440) "${minutes / 60}h" else "${minutes / 1440}d" }
//    val newest = { index: Int -> postReads[index].values.fold(0) { a, b -> maxOf(a, b) } }
//    val myRead = { index: Int -> if (postReads[index].containsKey("You")) postReads[index].getValue("You") else 0 }
//    val unreadCount = { index: Int -> postReplies[index].count { it.first != "You" && it.third > myRead(index) } }
//    val repliedIn = { person: String, index: Int -> person != postOwner[index] && postReplies[index].any { it.first == person } }
//    val unreadTotal = (0 until count).count { unreadCount(it) > 0 }
//    val idsOf = { name: String -> if (personIds.containsKey(name)) personIds.getValue(name) else error("$name is not a person of the care data") }
//    val filterText = { started: List<String>, replied: List<String>, timeIs: String -> "started_by" + started.flatMap(idsOf).joinToString("") { "$CHAT_FIELD$it" } + CHAT_COMMENT + "replied_by" + replied.flatMap(idsOf).joinToString("") { "$CHAT_FIELD$it" } + CHAT_COMMENT + "time" + CHAT_FIELD + when (timeIs) { "Last hour" -> "last_hour"; "Today" -> "today"; "This week" -> "this_week"; "Older" -> "older"; else -> "any" } + CHAT_COMMENT }
//    val summary = { started: List<String>, replied: List<String>, timeIs: String -> listOf(if (started.isEmpty()) "" else if (started.size == 1) "Started by ${started[0]}" else "Started by ${started.size} people", if (replied.isEmpty()) "" else if (replied.size == 1) "Replied by ${replied[0]}" else "Replied by ${replied.size} people", if (timeIs == "Any time") "" else timeIs).filter { it.isNotEmpty() }.joinToString(" · ") }
//    val active = (if (pickedStarted.isEmpty()) 0 else 1) + (if (pickedReplied.isEmpty()) 0 else 1) + (if (time == "Any time") 0 else 1)
//    val answered = loaded && (active == 0 || filteredFor == filterText(pickedStarted, pickedReplied, time))
//    LaunchedEffect(loaded, pickedStarted.toList(), pickedReplied.toList(), time) {
//        if (loaded && active > 0) {
//            val text = filterText(pickedStarted, pickedReplied, time)
//            val answer = state.chat.listPostFilter(namespace = NAMESPACE_CARE, bytes = text.encodeToByteArray()).decodeToString()
//            filtered.clear()
//            filtered.addAll(answer.split(",").filter { it.isNotEmpty() }.map { it.toLong() })
//            filteredFor = text
//        }
//    }
//    LaunchedEffect(loaded, savedTime.size) {
//        if (loaded) {
//            savedCounts.clear()
//            for (which in savedTime.indices) savedCounts.add(state.chat.listPostFilter(namespace = NAMESPACE_CARE, bytes = filterText(savedStarted[which], savedReplied[which], savedTime[which]).encodeToByteArray()).decodeToString().split(",").count { it.isNotEmpty() })
//        }
//    }
//    val shown = (0 until count).filter { (query.isEmpty() || postReplies[it].any { reply -> "${reply.first} ${reply.second}".contains(query, ignoreCase = true) }) && (active == 0 || (filteredFor == filterText(pickedStarted, pickedReplied, time) && postIds[it] in filtered)) && (filter != "Unread" || unreadCount(it) > 0) }.sortedBy { -newest(it) }
//    val picked = if (page == "started") pickedStarted else pickedReplied
//    val markRead = { index: Int, read: Boolean ->
//        postReads[index]["You"] = if (read) maxOf(now, newest(index)) else 0
//        scope.launch {
//            val timestamp = if (read) Clock.System.now().toEpochMilliseconds().toULong() else 0uL
//            if (readIds[index] == 0L) readIds[index] = state.chat.createListRead(namespace = NAMESPACE_CARE, userId = state.userListId.id().toLong(), postId = postIds[index], timestamp = timestamp).id(0).toLong()
//            else state.chat.patchListReadTimestamp(namespace = NAMESPACE_CARE, id = readIds[index], timestamp = timestamp)
//        }
//    }
//    val shape = { position: Int, size: Int -> RoundedCornerShape(topStart = if (position == 0) 24.dp else 4.dp, topEnd = if (position == 0) 24.dp else 4.dp, bottomStart = if (position == size - 1) 24.dp else 4.dp, bottomEnd = if (position == size - 1) 24.dp else 4.dp) }
//    val avatar: @Composable (String, Int) -> Unit = { name, seed ->
//        Box(modifier = Modifier.size(48.dp).clip(CHAT_SHAPES[seed % CHAT_SHAPES.size].toShape()).background(tones[seed % tones.size].first), contentAlignment = Alignment.Center) {
//            Text(name.split(" ").take(2).joinToString("") { it.take(1) }.uppercase(), style = MaterialTheme.typography.titleMedium, color = tones[seed % tones.size].second)
//        }
//    }
//    Scaffold(
//        topBar = {
//            TopAppBar(
//                title = { Text(when (page) { "posts" -> "Chat"; "filters" -> "Filters"; "saved" -> "Saved filters"; "started" -> "Started by"; "replied" -> "Replied by"; else -> "Time" }) },
//                subtitle = { if (page == "posts") Text(if (answered) "${shown.count { unreadCount(it) > 0 }} unread · ${shown.size} ${if (shown.size == 1) "post" else "posts"}" else "Loading posts") },
//                navigationIcon = { IconButton(onClick = { personTextFieldState.clearText(); page = when (page) { "posts" -> { state.nav.goBack(); "posts" }; "filters" -> "posts"; "saved" -> "filters"; else -> back } }) { Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back") } },
//                actions = {
//                    when (page) {
//                        "posts" -> {
//                            IconButton(onClick = { back = "filters"; page = "filters" }) { BadgedBox(badge = { if (active > 0) Badge { Text("$active") } }) { Icon(Icons.Filled.FilterList, contentDescription = "Filters") } }
//                        }
//                        "filters" -> {
//                            IconButton(onClick = { page = "saved" }) { Icon(Icons.Filled.Bookmarks, contentDescription = "Saved filters") }
//                            if (active > 0) {
//                            IconButton(onClick = { naming = true }) { Icon(Icons.Filled.BookmarkAdd, contentDescription = "Save filter") }
//                            if (naming) AlertDialog(
//                                onDismissRequest = { naming = false; nameTextFieldState.clearText() },
//                                title = { Text("Save filter") },
//                                text = { TextField(state = nameTextFieldState, label = { Text("Name") }, lineLimits = TextFieldLineLimits.SingleLine) },
//                                confirmButton = {
//                                    TextButton(onClick = {
//                                        val same = savedTime.indices.indexOfFirst { savedStarted[it].toSet() == pickedStarted.toSet() && savedReplied[it].toSet() == pickedReplied.toSet() && savedTime[it] == time }
//                                        if (same == -1) { savedStarted.add(pickedStarted.toList()); savedReplied.add(pickedReplied.toList()); savedTime.add(time); savedName.add(nameTextFieldState.text.toString().trim()) } else savedName[same] = nameTextFieldState.text.toString().trim()
//                                        naming = false
//                                        nameTextFieldState.clearText()
//                                    }, enabled = nameTextFieldState.text.isNotBlank()) { Text("Save") }
//                                },
//                                dismissButton = { TextButton(onClick = { naming = false; nameTextFieldState.clearText() }) { Text("Cancel") } },
//                            )
//                            }
//                        }
//                        "started", "replied" -> {
//                            if (picked.isNotEmpty()) TextButton(onClick = { picked.clear() }) { Text("Clear") }
//                            TextButton(onClick = { personTextFieldState.clearText(); page = back }) { Text("Done") }
//                        }
//                        else -> {}
//                    }
//                },
//                colors = TopAppBarDefaults.topAppBarColors(containerColor = MaterialTheme.colorScheme.primaryContainer, titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer, subtitleContentColor = MaterialTheme.colorScheme.onPrimaryContainer),
//            )
//        },
//    ) { padding ->
//        BoxWithConstraints(modifier = Modifier.padding(padding).fillMaxSize()) {
//            val wide = maxWidth > 840.dp
//            Row(modifier = Modifier.fillMaxSize()) {
//                when (page) {
//                    "filters" -> LazyColumn(modifier = Modifier.fillMaxWidth().wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp),contentPadding = PaddingValues(vertical = 8.dp)) {
//                        for ((name, value, target) in listOf(Triple("Started by", if (pickedStarted.isEmpty()) "Anyone" else pickedStarted[0], "started"), Triple("Replied by", if (pickedReplied.isEmpty()) "Anyone" else pickedReplied[0], "replied"), Triple("Time", time, "time"))) item(key = target) {
//                            val more = if (target == "started") pickedStarted.size - 1 else if (target == "replied") pickedReplied.size - 1 else 0
//                            ListItem(
//                                headlineContent = { Text(name) },
//                                supportingContent = { Row { Text(value, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f, fill = false)); if (more > 0) Text(" +$more") } },
//                                trailingContent = { Icon(Icons.AutoMirrored.Filled.KeyboardArrowRight, contentDescription = null) },
//                                modifier = Modifier.clickable { page = target },
//                            )
//                            HorizontalDivider()
//                        }
//                        item(key = "apply") {
//                            Row(modifier = Modifier.padding(16.dp), horizontalArrangement = Arrangement.spacedBy(8.dp), verticalAlignment = Alignment.CenterVertically) {
//                                TextButton(onClick = { pickedStarted.clear(); pickedReplied.clear(); time = "Any time" }, enabled = active > 0) { Text("Clear all") }
//                                Button(onClick = { page = "posts" }, modifier = Modifier.weight(1f)) { Text("Show ${shown.size} ${if (shown.size == 1) "post" else "posts"}") }
//                            }
//                        }
//                    }
//                    "saved" -> LazyColumn(modifier = Modifier.fillMaxWidth().wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp),contentPadding = PaddingValues(vertical = 8.dp)) {
//                        if (savedTime.isEmpty()) item(key = "none") { Text("No saved filters. Set filters, then press Save filter.", style = MaterialTheme.typography.bodyLarge, modifier = Modifier.padding(16.dp)) }
//                        for (which in savedTime.indices) item(key = "saved$which") {
//                            ListItem(
//                                headlineContent = { Text(savedName[which], maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                                supportingContent = { Text(if (which < savedCounts.size) "${summary(savedStarted[which], savedReplied[which], savedTime[which])} · ${savedCounts[which]} ${if (savedCounts[which] == 1) "post" else "posts"}" else summary(savedStarted[which], savedReplied[which], savedTime[which]), maxLines = 2, overflow = TextOverflow.Ellipsis) },
//                                modifier = Modifier.clickable { pickedStarted.clear(); pickedStarted.addAll(savedStarted[which]); pickedReplied.clear(); pickedReplied.addAll(savedReplied[which]); time = savedTime[which]; page = "posts" },
//                            )
//                            HorizontalDivider()
//                        }
//                    }
//                    "time" -> LazyColumn(modifier = Modifier.fillMaxWidth().wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp), contentPadding = PaddingValues(vertical = 8.dp)) {
//                        for (choice in listOf("Any time", "Last hour", "Today", "This week", "Older")) item(key = choice) {
//                            ListItem(
//                                headlineContent = { Text(choice) },
//                                leadingContent = { RadioButton(selected = time == choice, onClick = null) },
//                                modifier = Modifier.clickable { time = choice; page = back },
//                            )
//                        }
//                    }
//                    "started", "replied" -> Column(modifier = Modifier.fillMaxWidth().wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)) {
//                        TextField(
//                            state = personTextFieldState,
//                            placeholder = { Text("Search people") },
//                            leadingIcon = { Icon(Icons.Filled.Search, contentDescription = null) },
//                            trailingIcon = { if (personQuery.isNotEmpty()) IconButton(onClick = { personTextFieldState.clearText() }) { Icon(Icons.Filled.Clear, contentDescription = "Clear search") } },
//                            lineLimits = TextFieldLineLimits.SingleLine,
//                            modifier = Modifier.fillMaxWidth().padding(16.dp),
//                        )
//                        if (picked.isNotEmpty()) LazyRow(contentPadding = PaddingValues(horizontal = 16.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
//                            for (person in picked.toList()) item(key = "person$person") {
//                                InputChip(
//                                    selected = true,
//                                    onClick = { picked.remove(person) },
//                                    label = { Text(person, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.widthIn(max = 200.dp)) },
//                                    trailingIcon = { Icon(Icons.Filled.Clear, contentDescription = "Remove $person") },
//                                )
//                            }
//                        }
//                        LazyColumn(modifier = Modifier.fillMaxWidth().weight(1f), contentPadding = PaddingValues(bottom = 16.dp)) {
//                            if (personQuery.isNotEmpty() && !searching && found.none { it !in picked }) item(key = "none") { ListItem(headlineContent = { Text("No people match \"$personQuery\"") }) }
//                            for (person in found.filter { it !in picked }) item(key = "found$person") {
//                                ListItem(
//                                    headlineContent = { Text(person, maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                                    supportingContent = { Text(if (page == "started") "${(0 until count).count { postOwner[it] == person }} posts started" else "${(0 until count).count { repliedIn(person, it) }} posts replied in") },
//                                    leadingContent = { avatar(person, people.indexOf(person)) },
//                                    modifier = Modifier.clickable { picked.add(person); personTextFieldState.clearText() },
//                                )
//                            }
//                        }
//                    }
//                    else -> {}
//                }
//                if (page == "posts" && (wide || open == -1)) {
//                    Column(modifier = if (wide) Modifier.width(420.dp).fillMaxHeight() else Modifier.fillMaxSize().widthIn(max = 840.dp)) {
//                    SearchBar(
//                        state = searchBarState,
//                        modifier = Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, top = 16.dp),
//                        inputField = {
//                            SearchBarDefaults.InputField(
//                                modifier = Modifier.fillMaxWidth(),
//                                textFieldState = textFieldState,
//                                searchBarState = searchBarState,
//                                onSearch = {},
//                                placeholder = { Text("Search posts") },
//                                leadingIcon = { Icon(Icons.Filled.Search, contentDescription = null) },
//                                trailingIcon = { if (query.isNotEmpty()) IconButton(onClick = { textFieldState.clearText() }) { Icon(Icons.Filled.Clear, contentDescription = "Clear search") } },
//                                shape = MaterialTheme.shapes.extraLarge,
//                            )
//                        },
//                    )
//                    Row(modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(start = 16.dp, end = 16.dp, top = 10.dp, bottom = 8.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
//                        for (name in listOf("All", "Unread")) FilterChip(selected = filter == name, onClick = { filter = name }, label = { Text(name) })
//                        FilterChip(selected = pickedStarted.isNotEmpty(), onClick = { back = "posts"; page = "started" }, label = { Row { Text(if (pickedStarted.isEmpty()) "Started by" else "Started by ${pickedStarted[0]}", maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.widthIn(max = 200.dp)); if (pickedStarted.size > 1) Text(" +${pickedStarted.size - 1}", maxLines = 1) } }, trailingIcon = { Icon(Icons.Filled.ArrowDropDown, contentDescription = null) })
//                        FilterChip(selected = pickedReplied.isNotEmpty(), onClick = { back = "posts"; page = "replied" }, label = { Row { Text(if (pickedReplied.isEmpty()) "Replied by" else "Replied by ${pickedReplied[0]}", maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.widthIn(max = 200.dp)); if (pickedReplied.size > 1) Text(" +${pickedReplied.size - 1}", maxLines = 1) } }, trailingIcon = { Icon(Icons.Filled.ArrowDropDown, contentDescription = null) })
//                        FilterChip(selected = time != "Any time", onClick = { back = "posts"; page = "time" }, label = { Text(if (time == "Any time") "Time" else time) }, trailingIcon = { Icon(Icons.Filled.ArrowDropDown, contentDescription = null) })
//                    }
//                    LazyColumn(
//                        modifier = Modifier.weight(1f).fillMaxWidth(),
//                        contentPadding = PaddingValues(start = 16.dp, end = 16.dp, bottom = 96.dp),
//                        verticalArrangement = Arrangement.spacedBy(2.dp),
//                    ) {
//                        if (answered && shown.isEmpty()) item(key = "empty") { Text("No posts", style = MaterialTheme.typography.titleMedium, modifier = Modifier.padding(start = 8.dp, top = 32.dp)) }
//                        val sections = listOf("Pinned" to shown.filter { postPinned[it] }, "Today" to shown.filter { !postPinned[it] && now - newest(it) < 1440 }, "Earlier" to shown.filter { !postPinned[it] && now - newest(it) >= 1440 })
//                        if (answered) for ((section, rows) in sections) {
//                            if (rows.isEmpty()) continue
//                            item(key = section) { Text("$section · ${rows.size}", style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.primary, modifier = Modifier.padding(start = 8.dp, top = 20.dp, bottom = 8.dp)) }
//                            for (position in rows.indices) {
//                                val index = rows[position]
//                                item(key = "post${postIds[index]}") {
//                                    val swipe = rememberSwipeToDismissBoxState()
//                                    SwipeToDismissBox(
//                                        state = swipe,
//                                        modifier = Modifier.clip(shape(position, rows.size)),
//                                        onDismiss = { direction ->
//                                            if (direction == SwipeToDismissBoxValue.StartToEnd) markRead(index, unreadCount(index) > 0)
//                                            else {
//                                                postPinned[index] = !postPinned[index]
//                                                val pinned: UByte = if (postPinned[index]) 1u else 0u
//                                                scope.launch {
//                                                    if (pinIds[index] == 0L) pinIds[index] = state.chat.createPin(namespace = NAMESPACE_CARE, userId = state.userListId.id().toLong(), postId = postIds[index], pinned = pinned).id(0).toLong()
//                                                    else state.chat.patchPinPinned(namespace = NAMESPACE_CARE, id = pinIds[index], pinned = pinned)
//                                                }
//                                            }
//                                            scope.launch { swipe.reset() }
//                                        },
//                                        backgroundContent = {
//                                            val startToEnd = swipe.dismissDirection == SwipeToDismissBoxValue.StartToEnd
//                                            Row(modifier = Modifier.fillMaxSize().background(if (startToEnd) MaterialTheme.colorScheme.secondaryContainer else MaterialTheme.colorScheme.tertiaryContainer).padding(horizontal = 24.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = if (startToEnd) Arrangement.Start else Arrangement.End) {
//                                                if (startToEnd) { Icon(Icons.Filled.MarkChatRead, contentDescription = null); Spacer(modifier = Modifier.width(12.dp)); Text(if (unreadCount(index) > 0) "Mark read" else "Mark unread", style = MaterialTheme.typography.labelLarge) }
//                                                else { Text(if (postPinned[index]) "Unpin" else "Pin", style = MaterialTheme.typography.labelLarge); Spacer(modifier = Modifier.width(12.dp)); Icon(Icons.Filled.PushPin, contentDescription = null) }
//                                            }
//                                        },
//                                    ) {
//                                        ListItem(
//                                            overlineContent = { Text("Started by ${postOwner[index]}", maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                                            headlineContent = { Text(if (postReplies[index].isEmpty()) "" else postReplies[index].minBy { it.third }.second, maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                                            supportingContent = { if (postReplies[index].isNotEmpty()) Text("${postReplies[index].maxBy { it.third }.first.substringBefore(" ")}: ${postReplies[index].maxBy { it.third }.second}", maxLines = 1, overflow = TextOverflow.Ellipsis, color = if (unreadCount(index) > 0) MaterialTheme.colorScheme.onSurface else MaterialTheme.colorScheme.onSurfaceVariant) },
//                                            leadingContent = { avatar(postOwner[index], index) },
//                                            trailingContent = {
//                                                Column(horizontalAlignment = Alignment.End, verticalArrangement = Arrangement.spacedBy(6.dp)) {
//                                                    Text(label(now - newest(index)), style = MaterialTheme.typography.labelMedium, color = if (unreadCount(index) > 0) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant)
//                                                    if (unreadCount(index) > 0) Badge { Text("${unreadCount(index)}") }
//                                                }
//                                            },
//                                            colors = ListItemDefaults.colors(containerColor = if (wide && open == index) MaterialTheme.colorScheme.secondaryContainer else MaterialTheme.colorScheme.surfaceContainerLow),
//                                            modifier = Modifier.fillMaxWidth().clickable { shownPost = index; open = index; markRead(index, true) },
//                                        )
//                                    }
//                                }
//                            }
//                        }
//                    }
//                    }
//                }
//                if (page == "posts" && (wide || open != -1)) {
//                    Box(modifier = Modifier.weight(1f).fillMaxHeight()) {
//                        if (open == -1) {
//                            Text("Pick a post", modifier = Modifier.align(Alignment.Center), style = MaterialTheme.typography.titleMedium)
//                        } else {
//                            val current = shownPost
//                            Column(modifier = Modifier.fillMaxSize().padding(16.dp)) {
//                                Row(verticalAlignment = Alignment.CenterVertically) {
//                                    if (!wide) IconButton(onClick = { open = -1 }) { Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back to posts") }
//                                    Text(if (postReplies[current].isEmpty()) "" else postReplies[current].minBy { it.third }.second, style = MaterialTheme.typography.titleLarge, maxLines = 1, overflow = TextOverflow.Ellipsis)
//                                }
//                                val replyList = rememberLazyListState()
//                                LaunchedEffect(current, postReplies[current].size) { if (postReplies[current].isNotEmpty()) replyList.scrollToItem(postReplies[current].size - 1) }
//                                LazyColumn(state = replyList, modifier = Modifier.weight(1f).fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(14.dp)) {
//                                    items(postReplies[current].size) { position ->
//                                        val reply = postReplies[current].sortedBy { it.third }[position]
//                                        val mine = reply.first == "You"
//                                        Row(modifier = Modifier.fillMaxWidth().padding(top = 8.dp), horizontalArrangement = if (mine) Arrangement.End else Arrangement.Start) {
//                                            if (!mine) avatar(reply.first, if (people.contains(reply.first)) people.indexOf(reply.first) else position)
//                                            Column(modifier = Modifier.padding(start = 8.dp), horizontalAlignment = if (mine) Alignment.End else Alignment.Start) {
//                                                if (!mine) Text(reply.first, style = MaterialTheme.typography.labelMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
//                                                Text(reply.second, modifier = Modifier.background(if (mine) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.surfaceContainerHigh, RoundedCornerShape(20.dp)).padding(horizontal = 14.dp, vertical = 8.dp), color = if (mine) MaterialTheme.colorScheme.onPrimary else MaterialTheme.colorScheme.onSurface)
//                                                Text(label(now - reply.third), style = MaterialTheme.typography.labelSmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
//                                            }
//                                        }
//                                    }
//                                }
//                                Row(verticalAlignment = Alignment.CenterVertically) {
//                                    OutlinedTextField(value = draft, onValueChange = { draft = it }, placeholder = { Text("Message") }, shape = MaterialTheme.shapes.extraLarge, modifier = Modifier.weight(1f))
//                                    IconButton(onClick = {
//                                        if (draft.isNotBlank()) {
//                                            val message = draft
//                                            draft = ""
//                                            scope.launch {
//                                                state.chat.reply(namespace = NAMESPACE_CARE, postId = postIds[current], linkType = GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_TEXT_CHAT_REPLY, bytes = ((listOf(message) + List(10) { "0" } + listOf("", "0")).joinToString(CHAT_FIELD) + CHAT_COMMENT).encodeToByteArray())
//                                                postReplies[current].add(Triple("You", message, (Clock.System.now().toEpochMilliseconds() / 60_000).toInt()))
//                                                markRead(current, true)
//                                            }
//                                        }
//                                    }) { Icon(Icons.AutoMirrored.Filled.Send, contentDescription = "Send") }
//                                }
//                            }
//                        }
//                    }
//                }
//            }
//        }
//    }
//}
//