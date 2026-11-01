//package market.femi.chat
//
//import androidx.compose.foundation.background
//import androidx.compose.foundation.clickable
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
//import androidx.compose.foundation.lazy.LazyColumn
//import androidx.compose.foundation.lazy.rememberLazyListState
//import androidx.compose.foundation.shape.RoundedCornerShape
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.ArrowBack
//import androidx.compose.material.icons.automirrored.filled.KeyboardArrowRight
//import androidx.compose.material.icons.automirrored.filled.Send
//import androidx.compose.material.icons.filled.Bookmarks
//import androidx.compose.material.icons.filled.FilterList
//import androidx.compose.material.icons.filled.Search
//import androidx.compose.material3.Badge
//import androidx.compose.material3.BadgedBox
//import androidx.compose.material3.Button
//import androidx.compose.material3.Checkbox
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.HorizontalDivider
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.ListItem
//import androidx.compose.material3.ListItemDefaults
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.OutlinedButton
//import androidx.compose.material3.OutlinedTextField
//import androidx.compose.material3.RadioButton
//import androidx.compose.material3.Scaffold
//import androidx.compose.material3.SearchBar
//import androidx.compose.material3.SearchBarDefaults
//import androidx.compose.material3.rememberSearchBarState
//import androidx.compose.foundation.text.input.clearText
//import androidx.compose.foundation.text.input.rememberTextFieldState
//import androidx.compose.material.icons.filled.Clear
//import androidx.compose.material3.Text
//import androidx.compose.material3.TextButton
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
//import androidx.compose.ui.text.style.TextOverflow
//import androidx.compose.ui.unit.dp
//import market.femi.State
//
//@OptIn(ExperimentalMaterial3Api::class, androidx.compose.material3.ExperimentalMaterial3ExpressiveApi::class)
//@Composable
//fun ChatDemoFilterPage(state: State) {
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
//    var show by remember { mutableStateOf("All") }
//    val pickedStarted = remember { mutableStateListOf<String>() }
//    val pickedReplied = remember { mutableStateListOf<String>() }
//    var time by remember { mutableStateOf("Any time") }
//    val personTextFieldState = rememberTextFieldState()
//    val personSearchBarState = rememberSearchBarState()
//    val personQuery = personTextFieldState.text.toString()
//    val savedShow = remember { mutableStateListOf<String>() }
//    val savedStarted = remember { mutableStateListOf<List<String>>() }
//    val savedReplied = remember { mutableStateListOf<List<String>>() }
//    val savedTime = remember { mutableStateListOf<String>() }
//    var page by remember { mutableStateOf("posts") }
//    var open by remember { mutableIntStateOf(-1) }
//    var draft by remember { mutableStateOf("") }
//    val label = { minutes: Int -> if (minutes < 60) "${minutes}m" else if (minutes < 1440) "${minutes / 60}h" else "${minutes / 1440}d" }
//    val newest = { index: Int -> postReads[index].values.fold(0) { a, b -> maxOf(a, b) } }
//    val myRead = { index: Int -> if (postReads[index].containsKey("You")) postReads[index].getValue("You") else 0 }
//    val unreadCount = { index: Int -> postReplies[index].count { it.first != "You" && it.third > myRead(index) } }
//    val repliedIn = { person: String, index: Int -> person != postOwner[index] && postReplies[index].any { it.first == person } }
//    val matches = { index: Int, showIs: String, started: List<String>, replied: List<String>, timeIs: String -> (started.isEmpty() || postOwner[index] in started) && (replied.isEmpty() || replied.any { person -> repliedIn(person, index) }) && when (timeIs) { "Today" -> now - newest(index) < 1440; "This week" -> now - newest(index) < 10080; "Older" -> now - newest(index) >= 10080; else -> true } && (showIs != "Unread" || unreadCount(index) > 0) }
//    val summary = { showIs: String, started: List<String>, replied: List<String>, timeIs: String -> listOf(if (showIs == "All") "" else showIs, if (started.isEmpty()) "" else if (started.size == 1) "Started by ${started[0]}" else "Started by ${started.size} people", if (replied.isEmpty()) "" else if (replied.size == 1) "Replied by ${replied[0]}" else "Replied by ${replied.size} people", if (timeIs == "Any time") "" else timeIs).filter { it.isNotEmpty() }.joinToString(" · ") }
//    val active = (if (show == "All") 0 else 1) + (if (pickedStarted.isEmpty()) 0 else 1) + (if (pickedReplied.isEmpty()) 0 else 1) + (if (time == "Any time") 0 else 1)
//    val shown = (0 until count).filter { (query.isBlank() || postReplies[it].any { reply -> "${reply.first} ${reply.second}".contains(query.trim(), ignoreCase = true) }) && matches(it, show, pickedStarted, pickedReplied, time) }.sortedBy { -newest(it) }
//    val tones = listOf(MaterialTheme.colorScheme.primaryContainer to MaterialTheme.colorScheme.onPrimaryContainer, MaterialTheme.colorScheme.secondaryContainer to MaterialTheme.colorScheme.onSecondaryContainer, MaterialTheme.colorScheme.tertiaryContainer to MaterialTheme.colorScheme.onTertiaryContainer)
//    val avatar: @Composable (String, Int) -> Unit = { name, seed ->
//        Box(modifier = Modifier.size(44.dp).clip(CHAT_SHAPES[seed % CHAT_SHAPES.size].toShape()).background(tones[seed % tones.size].first), contentAlignment = Alignment.Center) {
//            Text(name.split(" ").take(2).joinToString("") { it.take(1) }.uppercase(), style = MaterialTheme.typography.titleSmall, color = tones[seed % tones.size].second)
//        }
//    }
//    val picked = if (page == "started") pickedStarted else pickedReplied
//    Scaffold(
//        topBar = {
//            TopAppBar(
//                title = { Text(when (page) { "posts" -> "Chat"; "filters" -> "Filters"; "saved" -> "Saved filters"; "show" -> "Show"; "started" -> "Started by"; "replied" -> "Replied by"; else -> "Time" }) },
//                navigationIcon = { IconButton(onClick = { page = when (page) { "posts" -> { state.nav.goBack(); "posts" }; "filters", "saved" -> "posts"; else -> "filters" }; personTextFieldState.clearText() }) { Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back") } },
//                actions = {
//                    when (page) {
//                        "posts" -> {
//                            IconButton(onClick = { page = "saved" }) { Icon(Icons.Filled.Bookmarks, contentDescription = "Saved filters") }
//                            IconButton(onClick = { page = "filters" }) { BadgedBox(badge = { if (active > 0) Badge { Text("$active") } }) { Icon(Icons.Filled.FilterList, contentDescription = "Filters") } }
//                        }
//                        "filters" -> if (active > 0) TextButton(onClick = { show = "All"; pickedStarted.clear(); pickedReplied.clear(); time = "Any time" }) { Text("Clear all") }
//                        "started", "replied" -> if (picked.isNotEmpty()) TextButton(onClick = { picked.clear() }) { Text("Clear") }
//                        else -> {}
//                    }
//                },
//                colors = TopAppBarDefaults.topAppBarColors(containerColor = MaterialTheme.colorScheme.primaryContainer),
//            )
//        },
//    ) { padding ->
//        BoxWithConstraints(modifier = Modifier.padding(padding).fillMaxSize()) {
//            val wide = maxWidth > 840.dp
//            Row(modifier = Modifier.fillMaxSize()) {
//                when (page) {
//                    "filters" -> LazyColumn(modifier = if (wide) Modifier.width(420.dp).fillMaxHeight() else Modifier.fillMaxSize(), contentPadding = PaddingValues(vertical = 8.dp)) {
//                        for ((name, value, target) in listOf(Triple("Show", show, "show"), Triple("Started by", if (pickedStarted.isEmpty()) "Anyone" else pickedStarted[0], "started"), Triple("Replied by", if (pickedReplied.isEmpty()) "Anyone" else pickedReplied[0], "replied"), Triple("Time", time, "time"))) item(key = target) {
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
//                            Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
//                                Button(onClick = { page = "posts" }, modifier = Modifier.fillMaxWidth()) { Text("Show ${shown.size} ${if (shown.size == 1) "post" else "posts"}") }
//                                OutlinedButton(onClick = { if (savedShow.indices.none { savedShow[it] == show && savedStarted[it].toSet() == pickedStarted.toSet() && savedReplied[it].toSet() == pickedReplied.toSet() && savedTime[it] == time }) { savedShow.add(show); savedStarted.add(pickedStarted.toList()); savedReplied.add(pickedReplied.toList()); savedTime.add(time) }; page = "posts" }, enabled = active > 0, modifier = Modifier.fillMaxWidth()) { Text("Save filter") }
//                            }
//                        }
//                    }
//                    "saved" -> LazyColumn(modifier = if (wide) Modifier.width(420.dp).fillMaxHeight() else Modifier.fillMaxSize(), contentPadding = PaddingValues(vertical = 8.dp)) {
//                        if (savedShow.isEmpty()) item(key = "none") { Text("No saved filters. Set filters, then press Save filter.", style = MaterialTheme.typography.bodyLarge, modifier = Modifier.padding(16.dp)) }
//                        for (which in savedShow.indices) item(key = "saved$which") {
//                            ListItem(
//                                headlineContent = { Text(summary(savedShow[which], savedStarted[which], savedReplied[which], savedTime[which]), maxLines = 2, overflow = TextOverflow.Ellipsis) },
//                                supportingContent = { Text("${(0 until count).count { matches(it, savedShow[which], savedStarted[which], savedReplied[which], savedTime[which]) }} posts") },
//                                modifier = Modifier.clickable { show = savedShow[which]; pickedStarted.clear(); pickedStarted.addAll(savedStarted[which]); pickedReplied.clear(); pickedReplied.addAll(savedReplied[which]); time = savedTime[which]; page = "posts" },
//                            )
//                            HorizontalDivider()
//                        }
//                    }
//                    "show", "time" -> LazyColumn(modifier = if (wide) Modifier.width(420.dp).fillMaxHeight() else Modifier.fillMaxSize(), contentPadding = PaddingValues(vertical = 8.dp)) {
//                        for (choice in if (page == "show") listOf("All", "Unread") else listOf("Any time", "Today", "This week", "Older")) item(key = choice) {
//                            ListItem(
//                                headlineContent = { Text(choice) },
//                                leadingContent = { RadioButton(selected = (if (page == "show") show else time) == choice, onClick = null) },
//                                modifier = Modifier.clickable { if (page == "show") show = choice else time = choice; page = "filters" },
//                            )
//                        }
//                    }
//                    "started", "replied" -> Column(modifier = if (wide) Modifier.width(420.dp).fillMaxHeight() else Modifier.fillMaxSize()) {
//                    SearchBar(
//                        state = personSearchBarState,
//                        modifier = Modifier.fillMaxWidth().padding(16.dp),
//                        inputField = {
//                            SearchBarDefaults.InputField(
//                                modifier = Modifier.fillMaxWidth(),
//                                textFieldState = personTextFieldState,
//                                searchBarState = personSearchBarState,
//                                onSearch = {},
//                                placeholder = { Text("Find a person") },
//                                leadingIcon = { Icon(Icons.Filled.Search, contentDescription = null) },
//                                trailingIcon = { if (personQuery.isNotEmpty()) IconButton(onClick = { personTextFieldState.clearText() }) { Icon(Icons.Filled.Clear, contentDescription = "Clear search") } },
//                                shape = MaterialTheme.shapes.extraLarge,
//                            )
//                        },
//                    )
//                    LazyColumn(modifier = Modifier.weight(1f).fillMaxWidth(), contentPadding = PaddingValues(bottom = 16.dp)) {
//                        if (personQuery.isBlank() && picked.isNotEmpty()) item(key = "pickedTitle") { Text("Picked · ${picked.size}", style = MaterialTheme.typography.titleSmall, modifier = Modifier.padding(start = 16.dp, top = 8.dp)) }
//                        val others = people.drop(1).filter { it !in picked && (personQuery.isBlank() || it.contains(personQuery.trim(), ignoreCase = true)) }
//                        for (person in (if (personQuery.isBlank()) picked.toList() else picked.filter { it.contains(personQuery.trim(), ignoreCase = true) }) + listOf("") + others) {
//                            if (person.isEmpty()) item(key = "everyoneTitle") { Text(if (personQuery.isBlank()) "Everyone · ${others.size}" else "${others.size} match", style = MaterialTheme.typography.titleSmall, modifier = Modifier.padding(start = 16.dp, top = 16.dp)) }
//                            else item(key = "person$person") {
//                                ListItem(
//                                    headlineContent = { Text(person, maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                                    supportingContent = { Text(if (page == "started") "${(0 until count).count { postOwner[it] == person }} posts started" else "${(0 until count).count { repliedIn(person, it) }} posts replied in") },
//                                    leadingContent = { Checkbox(checked = person in picked, onCheckedChange = null) },
//                                    modifier = Modifier.clickable { if (person in picked) picked.remove(person) else picked.add(person) },
//                                )
//                            }
//                        }
//                    }
//                    }
//                    else -> if (wide || open == -1) Column(modifier = if (wide) Modifier.width(420.dp).fillMaxHeight() else Modifier.fillMaxSize()) {
//                    OutlinedTextField(value = query, onValueChange = { query = it }, placeholder = { Text("Search posts") }, leadingIcon = { Icon(Icons.Filled.Search, contentDescription = null) }, singleLine = true, shape = MaterialTheme.shapes.extraLarge, modifier = Modifier.fillMaxWidth().padding(start = 16.dp, end = 16.dp, top = 12.dp))
//                    LazyColumn(modifier = Modifier.weight(1f).fillMaxWidth(), contentPadding = PaddingValues(start = 16.dp, end = 16.dp, bottom = 32.dp), verticalArrangement = Arrangement.spacedBy(2.dp)) {
//                        item(key = "count") {
//                            Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.fillMaxWidth().padding(start = 8.dp, top = 4.dp)) {
//                                Text(if (active == 0) "${shown.size} ${if (shown.size == 1) "post" else "posts"}" else "${shown.size} ${if (shown.size == 1) "post" else "posts"} · ${summary(show, pickedStarted, pickedReplied, time)}", style = MaterialTheme.typography.labelLarge, color = MaterialTheme.colorScheme.primary, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.weight(1f))
//                                if (active > 0) TextButton(onClick = { show = "All"; pickedStarted.clear(); pickedReplied.clear(); time = "Any time" }) { Text("Clear") }
//                            }
//                        }
//                        for (index in shown) item(key = "post$index") {
//                            ListItem(
//                                headlineContent = { Text(postReplies[index][0].second, maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                                supportingContent = { Text("${postReplies[index].maxBy { it.third }.first.substringBefore(" ")}: ${postReplies[index].maxBy { it.third }.second}", maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                                overlineContent = { Text(postOwner[index], maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                                leadingContent = { avatar(postOwner[index], index) },
//                                trailingContent = { Column(horizontalAlignment = Alignment.End) { Text(label(now - newest(index)), style = MaterialTheme.typography.labelMedium); if (unreadCount(index) > 0) Badge { Text("${unreadCount(index)}") } } },
//                                colors = ListItemDefaults.colors(containerColor = if (wide && open == index) MaterialTheme.colorScheme.secondaryContainer else MaterialTheme.colorScheme.surfaceContainerLow),
//                                modifier = Modifier.clip(RoundedCornerShape(12.dp)).clickable { open = index; postReads[index]["You"] = newest(index) },
//                            )
//                        }
//                    }
//                    }
//                }
//                if (page == "posts" && open != -1) {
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
//                    Box(modifier = Modifier.weight(1f).fillMaxHeight(), contentAlignment = Alignment.Center) { Text(if (page == "posts") "Pick a post" else "") }
//                }
//            }
//        }
//    }
//}
//