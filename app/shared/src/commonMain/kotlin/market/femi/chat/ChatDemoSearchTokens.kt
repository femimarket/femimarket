//package market.femi.chat
//
//import androidx.compose.foundation.background
//import androidx.compose.foundation.clickable
//import androidx.compose.foundation.horizontalScroll
//import androidx.compose.foundation.layout.Arrangement
//import androidx.compose.foundation.layout.Box
//import androidx.compose.foundation.layout.BoxWithConstraints
//import androidx.compose.foundation.layout.Column
//import androidx.compose.foundation.layout.PaddingValues
//import androidx.compose.foundation.layout.Row
//import androidx.compose.foundation.layout.fillMaxHeight
//import androidx.compose.foundation.layout.fillMaxSize
//import androidx.compose.foundation.layout.fillMaxWidth
//import androidx.compose.foundation.layout.padding
//import androidx.compose.foundation.layout.size
//import androidx.compose.foundation.layout.width
//import androidx.compose.foundation.layout.widthIn
//import androidx.compose.foundation.lazy.LazyColumn
//import androidx.compose.foundation.lazy.rememberLazyListState
//import androidx.compose.foundation.rememberScrollState
//import androidx.compose.foundation.shape.RoundedCornerShape
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.ArrowBack
//import androidx.compose.material.icons.automirrored.filled.Send
//import androidx.compose.material.icons.filled.Close
//import androidx.compose.material.icons.filled.History
//import androidx.compose.material.icons.filled.Person
//import androidx.compose.material.icons.filled.Search
//import androidx.compose.material3.Badge
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.InputChip
//import androidx.compose.material3.ListItem
//import androidx.compose.material3.ListItemDefaults
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.OutlinedTextField
//import androidx.compose.material3.Scaffold
//import androidx.compose.material3.Text
//import androidx.compose.material3.TopAppBar
//import androidx.compose.material3.TopAppBarDefaults
//import androidx.compose.material3.toShape
//import androidx.compose.runtime.Composable
//import androidx.compose.runtime.LaunchedEffect
//import androidx.compose.runtime.getValue
//import androidx.compose.runtime.mutableIntStateOf
//import androidx.compose.runtime.mutableStateListOf
//import androidx.compose.runtime.mutableStateMapOf
//import androidx.compose.runtime.mutableStateOf
//import androidx.compose.runtime.remember
//import androidx.compose.runtime.setValue
//import androidx.compose.runtime.snapshots.SnapshotStateList
//import androidx.compose.ui.Alignment
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.draw.clip
//import androidx.compose.ui.focus.onFocusChanged
//import androidx.compose.ui.platform.LocalFocusManager
//import androidx.compose.ui.text.style.TextOverflow
//import androidx.compose.ui.unit.dp
//import market.femi.State
//
//@OptIn(ExperimentalMaterial3Api::class, androidx.compose.material3.ExperimentalMaterial3ExpressiveApi::class)
//@Composable
//fun ChatDemoSearchTokens(state: State) {
//    val firstNames = remember { listOf("Amara", "Ben", "Chloe", "Dev", "Ella", "Femi", "Grace", "Hassan", "Ivy", "Jon", "Kemi", "Leo", "Maya", "Noah", "Olu", "Priya", "Quinn", "Rosa", "Sam", "Tara", "Uche", "Vic", "Wale", "Yemi", "Zara", "Adam", "Bola", "Cara", "Dami", "Eve", "Finn", "Gina", "Hugo", "Ifeoma", "Jade", "Kofi", "Lola", "Mo", "Nia", "Omar", "Pat", "Ray", "Sade", "Tom", "Uma", "Vera", "Will", "Xena", "Yusuf", "Zeke") }
//    val lastNames = remember { listOf("Obi", "Carter", "Park", "Shah", "Brown", "Ade") }
//    val openings = remember { listOf("Can we move Monday's shift?", "Holiday request for next week", "My payslip looks wrong", "Who has the van keys?", "Running late today", "Can someone cover Friday?", "Training on Thursday", "Questions from the new starter") }
//    val answers = remember { listOf("I'll check", "Yes, that's fine", "Sent it over", "Let me ask", "Done") }
//    val count = 1000
//    val now = 60 * 24 * 14
//    val people = remember { listOf("You") + List(300) { if (it == 2) "Bartholomew-Alexander Montgomery-Fitzwilliam Oluwaseun Adebayo-Okonkwo" else "${firstNames[it % firstNames.size]} ${lastNames[it / firstNames.size]}" } }
//    val postOwner = remember { List(count) { people[1 + (it * 37) % 300] } }
//    val postReplies: List<SnapshotStateList<Triple<String, String, Int>>> = remember {
//        List(count) {
//            val last = now - it * 37 % now
//            val other = if (people[1 + (it * 53 + 11) % 300] == postOwner[it]) people[1 + (it * 53 + 12) % 300] else people[1 + (it * 53 + 11) % 300]
//            val replies = mutableStateListOf(Triple(postOwner[it], openings[it % openings.size], last - 60), Triple(other, answers[it % answers.size], last - 30))
//            if (it % 6 == 0) replies.add(Triple("You", "Noted", last - 15))
//            if (it % 25 == 0) replies.add(Triple(postOwner[it], "Any update?", last))
//            replies
//        }
//    }
//    val postReads = remember {
//        List(count) {
//            val reads = mutableStateMapOf<String, Int>()
//            for (reply in postReplies[it]) reads[reply.first] = reply.third
//            if (it % 3 == 0 && it % 25 != 0) reads["You"] = postReplies[it].maxOf { reply -> reply.third }
//            reads
//        }
//    }
//    var query by remember { mutableStateOf("") }
//    var focused by remember { mutableStateOf(false) }
//    val tokens = remember { mutableStateListOf<Pair<String, String>>() }
//    val recent = remember { mutableStateListOf<Pair<String, String>>() }
//    var open by remember { mutableIntStateOf(-1) }
//    var draft by remember { mutableStateOf("") }
//    val focusManager = LocalFocusManager.current
//    val label = { minutes: Int -> if (minutes < 60) "${minutes}m" else if (minutes < 1440) "${minutes / 60}h" else "${minutes / 1440}d" }
//    val newest = { index: Int -> postReads[index].values.fold(0) { a, b -> maxOf(a, b) } }
//    val myRead = { index: Int -> if (postReads[index].containsKey("You")) postReads[index].getValue("You") else 0 }
//    val unreadCount = { index: Int -> postReplies[index].count { it.first != "You" && it.third > myRead(index) } }
//    val repliedIn = { person: String, index: Int -> person != postOwner[index] && postReplies[index].any { it.first == person } }
//    val started = tokens.filter { it.first == "Started by" }.map { it.second }
//    val replied = tokens.filter { it.first == "Replied by" }.map { it.second }
//    val shown = (0 until count).filter { index -> (query.isBlank() || focused || postReplies[index].any { reply -> "${reply.first} ${reply.second}".contains(query.trim(), ignoreCase = true) }) && (started.isEmpty() || postOwner[index] in started) && (replied.isEmpty() || replied.any { repliedIn(it, index) }) && tokens.all { token -> when (token.first) { "Unread" -> unreadCount(index) > 0; "Today" -> now - newest(index) < 1440; "This week" -> now - newest(index) < 10080; else -> true } } }.sortedBy { -newest(it) }
//    val add = { token: Pair<String, String> ->
//        if (token !in tokens) tokens.add(token)
//        recent.remove(token)
//        recent.add(0, token)
//        query = ""
//        focused = false
//        focusManager.clearFocus()
//    }
//    val tones = listOf(MaterialTheme.colorScheme.primaryContainer to MaterialTheme.colorScheme.onPrimaryContainer, MaterialTheme.colorScheme.secondaryContainer to MaterialTheme.colorScheme.onSecondaryContainer, MaterialTheme.colorScheme.tertiaryContainer to MaterialTheme.colorScheme.onTertiaryContainer)
//    val avatar: @Composable (String, Int) -> Unit = { name, seed ->
//        Box(modifier = Modifier.size(44.dp).clip(CHAT_SHAPES[seed % CHAT_SHAPES.size].toShape()).background(tones[seed % tones.size].first), contentAlignment = Alignment.Center) {
//            Text(name.split(" ").take(2).joinToString("") { it.take(1) }.uppercase(), style = MaterialTheme.typography.titleSmall, color = tones[seed % tones.size].second)
//        }
//    }
//    Scaffold(
//        topBar = {
//            TopAppBar(
//                title = { Text("Chat") },
//                navigationIcon = { IconButton(onClick = { state.nav.goBack() }) { Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back") } },
//                colors = TopAppBarDefaults.topAppBarColors(containerColor = MaterialTheme.colorScheme.primaryContainer),
//            )
//        },
//    ) { padding ->
//        BoxWithConstraints(modifier = Modifier.padding(padding).fillMaxSize()) {
//            val wide = maxWidth > 840.dp
//            Row(modifier = Modifier.fillMaxSize()) {
//                if (wide || open == -1) {
//                    Column(modifier = if (wide) Modifier.width(420.dp).fillMaxHeight() else Modifier.fillMaxSize()) {
//                    OutlinedTextField(value = query, onValueChange = { query = it }, placeholder = { Text("Search posts") }, leadingIcon = { Icon(Icons.Filled.Search, contentDescription = null) }, singleLine = true, shape = MaterialTheme.shapes.extraLarge, trailingIcon = { if (focused) IconButton(onClick = { focused = false; query = ""; focusManager.clearFocus() }) { Icon(Icons.Filled.Close, contentDescription = "Close suggestions") } }, modifier = Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, top = 12.dp).onFocusChanged { if (it.isFocused) focused = true })
//                    if (tokens.isNotEmpty()) Row(modifier = Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()).padding(start = 16.dp, end = 16.dp, top = 6.dp), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
//                        for (token in tokens.toList()) InputChip(selected = true, onClick = { tokens.remove(token) }, label = { Text(if (token.second.isEmpty()) token.first else "${token.first}: ${token.second}", maxLines = 1, overflow = TextOverflow.Ellipsis) }, trailingIcon = { Icon(Icons.Filled.Close, contentDescription = "Remove ${token.first} ${token.second}") }, modifier = Modifier.widthIn(max = 220.dp))
//                    }
//                    LazyColumn(modifier = Modifier.weight(1f).fillMaxWidth(), contentPadding = PaddingValues(start = 16.dp, end = 16.dp, bottom = 32.dp), verticalArrangement = Arrangement.spacedBy(2.dp)) {
//                        if (focused) {
//                            val typed = query.trim()
//                            val suggestions = if (typed.isEmpty()) recent.take(3) + listOf("Unread" to "", "Today" to "", "This week" to "") + people.drop(1).take(4).map { "Started by" to it }
//                            else people.filter { it.contains(typed, ignoreCase = true) }.take(4).flatMap { listOf("Started by" to it, "Replied by" to it) }
//                            for (suggestion in suggestions.distinct()) item(key = "suggest${suggestion.first}${suggestion.second}") {
//                                ListItem(
//                                    headlineContent = { Text(if (suggestion.second.isEmpty()) suggestion.first else "${suggestion.first}: ${suggestion.second}", maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                                    leadingContent = { Icon(if (suggestion in recent) Icons.Filled.History else if (suggestion.second.isEmpty()) Icons.Filled.Search else Icons.Filled.Person, contentDescription = null) },
//                                    modifier = Modifier.clickable { add(suggestion) },
//                                )
//                            }
//                        } else {
//                            item(key = "count") { Text("${shown.size} ${if (shown.size == 1) "post" else "posts"}", style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.primary, modifier = Modifier.padding(start = 8.dp, top = 6.dp, bottom = 4.dp)) }
//                            for (index in shown) item(key = "post$index") {
//                                ListItem(
//                                    headlineContent = { Text(postReplies[index][0].second, maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                                    supportingContent = { Text("${postReplies[index].maxBy { it.third }.first.substringBefore(" ")}: ${postReplies[index].maxBy { it.third }.second}", maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                                    overlineContent = { Text(postOwner[index], maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                                    leadingContent = { avatar(postOwner[index], index) },
//                                    trailingContent = { Column(horizontalAlignment = Alignment.End) { Text(label(now - newest(index)), style = MaterialTheme.typography.labelMedium); if (unreadCount(index) > 0) Badge { Text("${unreadCount(index)}") } } },
//                                    colors = ListItemDefaults.colors(containerColor = if (wide && open == index) MaterialTheme.colorScheme.secondaryContainer else MaterialTheme.colorScheme.surfaceContainerLow),
//                                    modifier = Modifier.clip(RoundedCornerShape(12.dp)).clickable { open = index; postReads[index]["You"] = newest(index) },
//                                )
//                            }
//                        }
//                    }
//                    }
//                }
//                if (open != -1) {
//                    Column(modifier = Modifier.weight(1f).fillMaxHeight().padding(16.dp)) {
//                        Row(verticalAlignment = Alignment.CenterVertically) {
//                            if (!wide) IconButton(onClick = { open = -1 }) { Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back to posts") }
//                            Text(postReplies[open][0].second, style = MaterialTheme.typography.titleLarge, maxLines = 1, overflow = TextOverflow.Ellipsis)
//                        }
//                        val replyList = rememberLazyListState()
//                        LaunchedEffect(open, postReplies[open].size) { replyList.scrollToItem(postReplies[open].size - 1) }
//                        LazyColumn(state = replyList, modifier = Modifier.weight(1f).fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(10.dp)) {
//                            items(postReplies[open].size) { position ->
//                                val reply = postReplies[open].sortedBy { it.third }[position]
//                                val mine = reply.first == "You"
//                                Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = if (mine) Arrangement.End else Arrangement.Start) {
//                                    Column(horizontalAlignment = if (mine) Alignment.End else Alignment.Start) {
//                                        if (!mine) Text(reply.first, style = MaterialTheme.typography.labelMedium, maxLines = 1, overflow = TextOverflow.Ellipsis)
//                                        Text(reply.second, modifier = Modifier.background(if (mine) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.surfaceContainerHigh, RoundedCornerShape(18.dp)).padding(horizontal = 12.dp, vertical = 8.dp), color = if (mine) MaterialTheme.colorScheme.onPrimary else MaterialTheme.colorScheme.onSurface)
//                                    }
//                                }
//                            }
//                        }
//                        Row(verticalAlignment = Alignment.CenterVertically) {
//                            OutlinedTextField(value = draft, onValueChange = { draft = it }, placeholder = { Text("Message") }, modifier = Modifier.weight(1f))
//                            IconButton(onClick = { if (draft.isNotBlank()) { postReplies[open].add(Triple("You", draft, now)); postReads[open]["You"] = now; draft = "" } }) { Icon(Icons.AutoMirrored.Filled.Send, contentDescription = "Send") }
//                        }
//                    }
//                } else if (wide) {
//                    Box(modifier = Modifier.weight(1f).fillMaxHeight(), contentAlignment = Alignment.Center) { Text("Pick a post") }
//                }
//            }
//        }
//    }
//}
//