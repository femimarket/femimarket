//package market.femi.timesheet
//
//import androidx.compose.foundation.layout.Arrangement
//import androidx.compose.foundation.layout.PaddingValues
//import androidx.compose.foundation.layout.fillMaxSize
//import androidx.compose.foundation.layout.padding
//import androidx.compose.foundation.layout.widthIn
//import androidx.compose.foundation.layout.wrapContentWidth
//import androidx.compose.foundation.lazy.LazyColumn
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.ArrowBack
//import androidx.compose.material.icons.automirrored.filled.KeyboardArrowRight
//import androidx.compose.material3.Checkbox
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.ListItemDefaults
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.Scaffold
//import androidx.compose.material3.SegmentedListItem
//import androidx.compose.material3.Text
//import androidx.compose.material3.TopAppBar
//import androidx.compose.runtime.Composable
//import androidx.compose.runtime.getValue
//import androidx.compose.runtime.mutableStateOf
//import androidx.compose.runtime.remember
//import androidx.compose.runtime.setValue
//import androidx.compose.ui.Alignment
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.unit.dp
//import market.femi.State
//
//@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
//@Composable
//fun TimesheetVisitType(state: State) {
//    var draft by remember(state.nav.backStack.size) { mutableStateOf(timesheetDraft(state)) }
//    Scaffold(
//        topBar = {
//            TopAppBar(
//                title = { Text("Visit type") },
//                navigationIcon = { IconButton(onClick = { state.nav.goBack() }) { Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back") } },
//            )
//        },
//    ) { padding ->
//        LazyColumn(
//            modifier = Modifier.fillMaxSize().padding(padding).wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = 720.dp),
//            contentPadding = PaddingValues(16.dp),
//            verticalArrangement = Arrangement.spacedBy(ListItemDefaults.SegmentedGap),
//        ) {
//            item {
//                SegmentedListItem(
//                    checked = draft.liveInCare,
//                    onCheckedChange = {
//                        draft = draft.copy(liveInCare = it)
//                        saveTimesheetDraft(state, draft)
//                    },
//                    shapes = ListItemDefaults.segmentedShapes(index = 0, count = 7),
//                    colors = ListItemDefaults.segmentedColors(containerColor = MaterialTheme.colorScheme.surfaceContainer),
//                    supportingContent = { Text("8.58 hrs") },
//                    trailingContent = { Checkbox(checked = draft.liveInCare, onCheckedChange = null) },
//                ) { Text("Live-in care") }
//            }
//            item {
//                SegmentedListItem(
//                    onClick = { state.nav.openUi("timesheet/entry/long-shift") },
//                    shapes = ListItemDefaults.segmentedShapes(index = 1, count = 7),
//                    colors = ListItemDefaults.segmentedColors(containerColor = MaterialTheme.colorScheme.surfaceContainer),
//                    supportingContent = { Text(draft.longShiftHours.let { if (it == null) "Not worked" else hoursMinutes(it) }) },
//                    trailingContent = { Icon(Icons.AutoMirrored.Filled.KeyboardArrowRight, contentDescription = null) },
//                ) { Text("Long shift") }
//            }
//            item {
//                SegmentedListItem(
//                    checked = draft.wakingNight,
//                    onCheckedChange = {
//                        draft = draft.copy(wakingNight = it)
//                        saveTimesheetDraft(state, draft)
//                    },
//                    shapes = ListItemDefaults.segmentedShapes(index = 2, count = 7),
//                    colors = ListItemDefaults.segmentedColors(containerColor = MaterialTheme.colorScheme.surfaceContainer),
//                    supportingContent = { Text("9 hrs") },
//                    trailingContent = { Checkbox(checked = draft.wakingNight, onCheckedChange = null) },
//                ) { Text("Waking night") }
//            }
//            item {
//                SegmentedListItem(
//                    checked = draft.sleepIn,
//                    onCheckedChange = {
//                        draft = draft.copy(sleepIn = it)
//                        saveTimesheetDraft(state, draft)
//                    },
//                    shapes = ListItemDefaults.segmentedShapes(index = 3, count = 7),
//                    colors = ListItemDefaults.segmentedColors(containerColor = MaterialTheme.colorScheme.surfaceContainer),
//                    supportingContent = { Text("5 hrs") },
//                    trailingContent = { Checkbox(checked = draft.sleepIn, onCheckedChange = null) },
//                ) { Text("Sleep-in") }
//            }
//            item {
//                SegmentedListItem(
//                    onClick = { state.nav.openUi("timesheet/entry/standard-hours") },
//                    shapes = ListItemDefaults.segmentedShapes(index = 4, count = 7),
//                    colors = ListItemDefaults.segmentedColors(containerColor = MaterialTheme.colorScheme.surfaceContainer),
//                    supportingContent = { Text(draft.standardHours.let { if (it == null) "Not worked" else "$it hr${if (it > 1) "s" else ""}" }) },
//                    trailingContent = { Icon(Icons.AutoMirrored.Filled.KeyboardArrowRight, contentDescription = null) },
//                ) { Text("Standard hours") }
//            }
//            item {
//                SegmentedListItem(
//                    checked = draft.fortyFiveMins,
//                    onCheckedChange = {
//                        draft = draft.copy(fortyFiveMins = it)
//                        saveTimesheetDraft(state, draft)
//                    },
//                    shapes = ListItemDefaults.segmentedShapes(index = 5, count = 7),
//                    colors = ListItemDefaults.segmentedColors(containerColor = MaterialTheme.colorScheme.surfaceContainer),
//                    supportingContent = { Text("0.75 hrs") },
//                    trailingContent = { Checkbox(checked = draft.fortyFiveMins, onCheckedChange = null) },
//                ) { Text("45 mins") }
//            }
//            item {
//                SegmentedListItem(
//                    checked = draft.thirtyMins,
//                    onCheckedChange = {
//                        draft = draft.copy(thirtyMins = it)
//                        saveTimesheetDraft(state, draft)
//                    },
//                    shapes = ListItemDefaults.segmentedShapes(index = 6, count = 7),
//                    colors = ListItemDefaults.segmentedColors(containerColor = MaterialTheme.colorScheme.surfaceContainer),
//                    supportingContent = { Text("0.50 hrs") },
//                    trailingContent = { Checkbox(checked = draft.thirtyMins, onCheckedChange = null) },
//                ) { Text("30 mins") }
//            }
//        }
//    }
//}
//