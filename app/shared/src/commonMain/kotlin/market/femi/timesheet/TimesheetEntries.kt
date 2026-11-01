//package market.femi.timesheet
//
//import androidx.compose.foundation.ExperimentalFoundationApi
//import androidx.compose.foundation.background
//import androidx.compose.foundation.layout.Arrangement
//import androidx.compose.foundation.layout.Box
//import androidx.compose.foundation.layout.PaddingValues
//import androidx.compose.foundation.layout.fillMaxSize
//import androidx.compose.foundation.layout.fillMaxWidth
//import androidx.compose.foundation.layout.padding
//import androidx.compose.foundation.layout.widthIn
//import androidx.compose.foundation.layout.wrapContentWidth
//import androidx.compose.foundation.lazy.LazyColumn
//import androidx.compose.foundation.text.input.clearText
//import androidx.compose.foundation.text.input.rememberTextFieldState
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.ArrowBack
//import androidx.compose.material.icons.filled.Add
//import androidx.compose.material.icons.filled.Clear
//import androidx.compose.material.icons.filled.Person
//import androidx.compose.material.icons.filled.Search
//import androidx.compose.material.icons.filled.Summarize
//import androidx.compose.material3.ExpandedFullScreenSearchBar
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.ExtendedFloatingActionButton
//import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.ListItem
//import androidx.compose.material3.ListItemDefaults
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.Scaffold
//import androidx.compose.material3.SearchBarDefaults
//import androidx.compose.material3.SegmentedListItem
//import androidx.compose.material3.Text
//import androidx.compose.material3.TopAppBar
//import androidx.compose.material3.rememberSearchBarState
//import androidx.compose.runtime.Composable
//import androidx.compose.runtime.remember
//import androidx.compose.runtime.rememberCoroutineScope
//import androidx.compose.ui.Alignment
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.graphics.Color
//import androidx.compose.ui.semantics.contentDescription
//import androidx.compose.ui.semantics.semantics
//import androidx.compose.ui.unit.dp
//import kotlinx.coroutines.launch
//import market.femi.State
//
//@OptIn(ExperimentalMaterial3Api::class, ExperimentalFoundationApi::class, ExperimentalMaterial3ExpressiveApi::class)
//@Composable
//fun TimesheetEntries(state: State) {
//    val textFieldState = rememberTextFieldState()
//    val searchBarState = rememberSearchBarState()
//    val query = textFieldState.text.toString()
//    val scope = rememberCoroutineScope()
//    val timesheetEntries = remember(state.nav.backStack.size) { timesheetEntries(state).sortedWith(compareByDescending<TimesheetEntry> { it.epochDay }.thenBy { it.timeFrom }) }
//    Scaffold(
//        topBar = {
//            TopAppBar(
//                title = { Text("Timesheet") },
//                navigationIcon = { IconButton(onClick = { state.nav.goBack() }) { Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back") } },
//                actions = {
//                    IconButton(onClick = { scope.launch { searchBarState.animateToExpanded() } }) { Icon(Icons.Filled.Search, contentDescription = "Search entries") }
//                    IconButton(onClick = { state.nav.openUi("timesheet/summary") }) { Icon(Icons.Filled.Summarize, contentDescription = "Summary") }
//                    IconButton(onClick = { state.nav.openUi("timesheet/staff") }) { Icon(Icons.Filled.Person, contentDescription = "Staff details") }
//                },
//            )
//            ExpandedFullScreenSearchBar(
//                state = searchBarState,
//                inputField = {
//                    SearchBarDefaults.InputField(
//                        textFieldState = textFieldState,
//                        searchBarState = searchBarState,
//                        onSearch = {},
//                        placeholder = { Text("Search entries") },
//                        leadingIcon = { IconButton(onClick = { scope.launch { searchBarState.animateToCollapsed() } }) { Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Close search") } },
//                        trailingIcon = {
//                            if (query.isNotEmpty()) {
//                                IconButton(onClick = { textFieldState.clearText() }) { Icon(Icons.Filled.Clear, contentDescription = "Clear search") }
//                            }
//                        },
//                    )
//                },
//            ) {
//                val matches = timesheetEntries.filter { entry ->
//                    query.isNotBlank() && (dayLabel(entry.epochDay).contains(query, ignoreCase = true) ||
//                        entry.timeFrom.contains(query) ||
//                        entry.timeTo.contains(query) ||
//                        entry.serviceUserInitials.contains(query, ignoreCase = true) ||
//                        entry.serviceUserPostCode.contains(query, ignoreCase = true))
//                }
//                if (query.isNotBlank() && matches.isEmpty()) {
//                    ListItem(headlineContent = { Text("No entries match \"$query\"") }, colors = ListItemDefaults.colors(containerColor = Color.Transparent))
//                }
//                LazyColumn(contentPadding = PaddingValues(16.dp), verticalArrangement = Arrangement.spacedBy(ListItemDefaults.SegmentedGap)) {
//                    items(matches.size) { position ->
//                        SegmentedListItem(
//                            onClick = {
//                                saveTimesheetDraft(state, matches[position])
//                                state.nav.openUi("timesheet/entry", matches[position].id)
//                            },
//                            shapes = ListItemDefaults.segmentedShapes(index = position, count = matches.size),
//                            colors = ListItemDefaults.segmentedColors(containerColor = MaterialTheme.colorScheme.surfaceContainer),
//                            overlineContent = { Text(dayLabel(matches[position].epochDay)) },
//                            supportingContent = { Text("${matches[position].serviceUserInitials}, ${matches[position].serviceUserPostCode}") },
//                            trailingContent = { Text("${twoDecimals(totalHours(matches[position]))} hrs", style = MaterialTheme.typography.bodyLarge) },
//                        ) { Text("${matches[position].timeFrom} – ${matches[position].timeTo}") }
//                    }
//                }
//            }
//        },
//        floatingActionButton = {
//            ExtendedFloatingActionButton(
//                onClick = {
//                    saveTimesheetDraft(state, newTimesheetEntry())
//                    state.nav.openUi("timesheet/entry", 0)
//                },
//                icon = { Icon(Icons.Filled.Add, contentDescription = null) },
//                text = { Text("New entry") },
//                modifier = Modifier.semantics { contentDescription = "New entry" },
//            )
//        },
//    ) { padding ->
//        if (timesheetEntries.isEmpty()) {
//            Box(modifier = Modifier.fillMaxSize().padding(padding), contentAlignment = Alignment.Center) {
//                Text("No entries yet", style = MaterialTheme.typography.bodyLarge, color = MaterialTheme.colorScheme.onSurfaceVariant)
//            }
//        }
//        LazyColumn(
//            modifier = Modifier.fillMaxSize().wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = 720.dp),
//            contentPadding = PaddingValues(start = 16.dp, top = padding.calculateTopPadding(), end = 16.dp, bottom = padding.calculateBottomPadding() + 88.dp),
//            verticalArrangement = Arrangement.spacedBy(ListItemDefaults.SegmentedGap),
//        ) {
//            for (index in timesheetEntries.indices) {
//                if (index == 0 || timesheetEntries[index].epochDay != timesheetEntries[index - 1].epochDay) {
//                    stickyHeader(key = "day-${timesheetEntries[index].epochDay}") {
//                        Text(
//                            dayLabel(timesheetEntries[index].epochDay),
//                            style = MaterialTheme.typography.titleSmall,
//                            color = MaterialTheme.colorScheme.primary,
//                            modifier = Modifier.fillMaxWidth().background(MaterialTheme.colorScheme.surface).padding(top = 16.dp, bottom = 8.dp),
//                        )
//                    }
//                }
//                item(key = timesheetEntries[index].id) {
//                    SegmentedListItem(
//                        onClick = {
//                            saveTimesheetDraft(state, timesheetEntries[index])
//                            state.nav.openUi("timesheet/entry", timesheetEntries[index].id)
//                        },
//                        shapes = ListItemDefaults.segmentedShapes(
//                            index = index - timesheetEntries.indexOfFirst { it.epochDay == timesheetEntries[index].epochDay },
//                            count = timesheetEntries.count { it.epochDay == timesheetEntries[index].epochDay },
//                        ),
//                        colors = ListItemDefaults.segmentedColors(containerColor = MaterialTheme.colorScheme.surfaceContainer),
//                        supportingContent = { Text("${timesheetEntries[index].serviceUserInitials}, ${timesheetEntries[index].serviceUserPostCode}") },
//                        trailingContent = { Text("${twoDecimals(totalHours(timesheetEntries[index]))} hrs", style = MaterialTheme.typography.bodyLarge) },
//                    ) { Text("${timesheetEntries[index].timeFrom} – ${timesheetEntries[index].timeTo}") }
//                }
//            }
//        }
//    }
//}
//