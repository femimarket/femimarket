//package market.femi.timesheet
//
//import androidx.compose.foundation.layout.Arrangement
//import androidx.compose.foundation.layout.Column
//import androidx.compose.foundation.layout.Row
//import androidx.compose.foundation.layout.fillMaxSize
//import androidx.compose.foundation.layout.fillMaxWidth
//import androidx.compose.foundation.layout.padding
//import androidx.compose.foundation.layout.widthIn
//import androidx.compose.foundation.layout.wrapContentWidth
//import androidx.compose.foundation.selection.toggleable
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.ArrowBack
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.Scaffold
//import androidx.compose.material3.Slider
//import androidx.compose.material3.Switch
//import androidx.compose.material3.Text
//import androidx.compose.material3.TopAppBar
//import androidx.compose.runtime.Composable
//import androidx.compose.runtime.getValue
//import androidx.compose.runtime.mutableStateOf
//import androidx.compose.runtime.remember
//import androidx.compose.runtime.setValue
//import androidx.compose.ui.Alignment
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.semantics.Role
//import androidx.compose.ui.semantics.contentDescription
//import androidx.compose.ui.semantics.semantics
//import androidx.compose.ui.unit.dp
//import market.femi.State
//import kotlin.math.roundToLong
//
//@OptIn(ExperimentalMaterial3Api::class)
//@Composable
//fun TimesheetLongShift(state: State) {
//    var draft by remember { mutableStateOf(timesheetDraft(state)) }
//    Scaffold(
//        topBar = {
//            TopAppBar(
//                title = { Text("Long shift") },
//                navigationIcon = { IconButton(onClick = { state.nav.goBack() }) { Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back") } },
//            )
//        },
//    ) { padding ->
//        Column(
//            modifier = Modifier.fillMaxSize().padding(padding).wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = 720.dp).padding(16.dp),
//            verticalArrangement = Arrangement.spacedBy(24.dp),
//        ) {
//            Row(
//                modifier = Modifier.fillMaxWidth().toggleable(
//                    value = draft.longShiftHours != null,
//                    role = Role.Switch,
//                    onValueChange = {
//                        draft = draft.copy(longShiftHours = if (it) 2.0 else null)
//                        saveTimesheetDraft(state, draft)
//                    },
//                ),
//                verticalAlignment = Alignment.CenterVertically,
//            ) {
//                Text("Long shift worked", style = MaterialTheme.typography.bodyLarge, modifier = Modifier.weight(1f))
//                Switch(checked = draft.longShiftHours != null, onCheckedChange = null)
//            }
//            draft.longShiftHours?.let { longShiftHours ->
//                val minutes = (longShiftHours * 60).roundToLong()
//                Text(hoursMinutes(longShiftHours), style = MaterialTheme.typography.displaySmall)
//                Column {
//                    Text("Hours", style = MaterialTheme.typography.labelLarge)
//                    Slider(
//                        value = (minutes / 60).toFloat(),
//                        onValueChange = {
//                            draft = draft.copy(longShiftHours = (it.toLong() * 60 + if (it.toLong() >= 24) 0L else minutes % 60) / 60.0)
//                            saveTimesheetDraft(state, draft)
//                        },
//                        valueRange = 2f..24f,
//                        steps = 21,
//                        modifier = Modifier.semantics { contentDescription = "Hours" },
//                    )
//                }
//                Column {
//                    Text("Minutes", style = MaterialTheme.typography.labelLarge)
//                    Slider(
//                        value = (minutes % 60).toFloat(),
//                        onValueChange = {
//                            draft = draft.copy(longShiftHours = (minutes / 60 * 60 + it.roundToLong()) / 60.0)
//                            saveTimesheetDraft(state, draft)
//                        },
//                        enabled = minutes / 60 < 24,
//                        valueRange = 0f..59f,
//                        modifier = Modifier.semantics { contentDescription = "Minutes" },
//                    )
//                }
//            }
//        }
//    }
//}
//