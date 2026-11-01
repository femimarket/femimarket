//package market.femi.timesheet
//
//import androidx.compose.foundation.layout.Arrangement
//import androidx.compose.foundation.layout.Column
//import androidx.compose.foundation.layout.FlowRow
//import androidx.compose.foundation.layout.fillMaxSize
//import androidx.compose.foundation.layout.fillMaxWidth
//import androidx.compose.foundation.layout.padding
//import androidx.compose.foundation.layout.widthIn
//import androidx.compose.foundation.layout.wrapContentWidth
//import androidx.compose.foundation.rememberScrollState
//import androidx.compose.foundation.verticalScroll
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.ArrowBack
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.OutlinedCard
//import androidx.compose.material3.Scaffold
//import androidx.compose.material3.Text
//import androidx.compose.material3.TopAppBar
//import androidx.compose.runtime.Composable
//import androidx.compose.runtime.remember
//import androidx.compose.ui.Alignment
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.unit.dp
//import market.femi.State
//
//@OptIn(ExperimentalMaterial3Api::class)
//@Composable
//fun TimesheetSummary(state: State) {
//    val timesheetEntries = remember { timesheetEntries(state) }
//    Scaffold(
//        topBar = {
//            TopAppBar(
//                title = { Text("Summary") },
//                navigationIcon = { IconButton(onClick = { state.nav.goBack() }) { Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back") } },
//            )
//        },
//    ) { padding ->
//        Column(
//            modifier = Modifier.fillMaxSize().padding(padding).wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = 720.dp).fillMaxWidth().verticalScroll(rememberScrollState()).padding(16.dp),
//            verticalArrangement = Arrangement.spacedBy(8.dp),
//        ) {
//            Text("Total hours", style = MaterialTheme.typography.titleMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
//            Text("${twoDecimals(timesheetEntries.sumOf { totalHours(it) })} hrs", style = MaterialTheme.typography.displayMedium)
//            Text("${entriesLabel(timesheetEntries.size)} · Submit by 12 noon on the cut-off date", style = MaterialTheme.typography.bodyMedium, color = MaterialTheme.colorScheme.onSurfaceVariant)
//            Text("Visit types", style = MaterialTheme.typography.titleMedium, modifier = Modifier.padding(top = 24.dp))
//            FlowRow(maxItemsInEachRow = 2, horizontalArrangement = Arrangement.spacedBy(12.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
//                OutlinedCard(modifier = Modifier.weight(1f)) {
//                    Column(modifier = Modifier.padding(16.dp)) {
//                        Text("Live-in care", style = MaterialTheme.typography.labelLarge)
//                        Text("${twoDecimals(timesheetEntries.count { it.liveInCare } * LIVE_IN_CARE_HOURS)} hrs", style = MaterialTheme.typography.headlineSmall)
//                        Text(entriesLabel(timesheetEntries.count { it.liveInCare }), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
//                    }
//                }
//                OutlinedCard(modifier = Modifier.weight(1f)) {
//                    Column(modifier = Modifier.padding(16.dp)) {
//                        Text("Long shift", style = MaterialTheme.typography.labelLarge)
//                        Text(hoursMinutes(timesheetEntries.sumOf { entry -> entry.longShiftHours.let { if (it == null) 0.0 else it } }), style = MaterialTheme.typography.headlineSmall)
//                        Text(entriesLabel(timesheetEntries.count { it.longShiftHours != null }), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
//                    }
//                }
//                OutlinedCard(modifier = Modifier.weight(1f)) {
//                    Column(modifier = Modifier.padding(16.dp)) {
//                        Text("Waking night", style = MaterialTheme.typography.labelLarge)
//                        Text("${timesheetEntries.count { it.wakingNight } * 9} hrs", style = MaterialTheme.typography.headlineSmall)
//                        Text(entriesLabel(timesheetEntries.count { it.wakingNight }), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
//                    }
//                }
//                OutlinedCard(modifier = Modifier.weight(1f)) {
//                    Column(modifier = Modifier.padding(16.dp)) {
//                        Text("Sleep-in", style = MaterialTheme.typography.labelLarge)
//                        Text("${timesheetEntries.count { it.sleepIn } * 5} hrs", style = MaterialTheme.typography.headlineSmall)
//                        Text(entriesLabel(timesheetEntries.count { it.sleepIn }), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
//                    }
//                }
//                OutlinedCard(modifier = Modifier.weight(1f)) {
//                    Column(modifier = Modifier.padding(16.dp)) {
//                        Text("Standard hours", style = MaterialTheme.typography.labelLarge)
//                        Text("${timesheetEntries.sumOf { entry -> entry.standardHours.let { if (it == null) 0 else it } }} hrs", style = MaterialTheme.typography.headlineSmall)
//                        Text(entriesLabel(timesheetEntries.count { it.standardHours != null }), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
//                    }
//                }
//                OutlinedCard(modifier = Modifier.weight(1f)) {
//                    Column(modifier = Modifier.padding(16.dp)) {
//                        Text("45 mins", style = MaterialTheme.typography.labelLarge)
//                        Text("${timesheetEntries.count { it.fortyFiveMins } * 45} mins", style = MaterialTheme.typography.headlineSmall)
//                        Text(entriesLabel(timesheetEntries.count { it.fortyFiveMins }), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
//                    }
//                }
//                OutlinedCard(modifier = Modifier.weight(1f)) {
//                    Column(modifier = Modifier.padding(16.dp)) {
//                        Text("30 mins", style = MaterialTheme.typography.labelLarge)
//                        Text("${timesheetEntries.count { it.thirtyMins } * 30} mins", style = MaterialTheme.typography.headlineSmall)
//                        Text(entriesLabel(timesheetEntries.count { it.thirtyMins }), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
//                    }
//                }
//            }
//        }
//    }
//}
//