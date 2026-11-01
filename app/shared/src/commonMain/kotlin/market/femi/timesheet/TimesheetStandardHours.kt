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
//
//@OptIn(ExperimentalMaterial3Api::class)
//@Composable
//fun TimesheetStandardHours(state: State) {
//    var draft by remember { mutableStateOf(timesheetDraft(state)) }
//    Scaffold(
//        topBar = {
//            TopAppBar(
//                title = { Text("Standard hours") },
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
//                    value = draft.standardHours != null,
//                    role = Role.Switch,
//                    onValueChange = {
//                        draft = draft.copy(standardHours = if (it) 1 else null)
//                        saveTimesheetDraft(state, draft)
//                    },
//                ),
//                verticalAlignment = Alignment.CenterVertically,
//            ) {
//                Text("Standard hours worked", style = MaterialTheme.typography.bodyLarge, modifier = Modifier.weight(1f))
//                Switch(checked = draft.standardHours != null, onCheckedChange = null)
//            }
//            draft.standardHours?.let { standardHours ->
//                Text("$standardHours hr${if (standardHours > 1) "s" else ""}", style = MaterialTheme.typography.displaySmall)
//                Column {
//                    Text("Hours", style = MaterialTheme.typography.labelLarge)
//                    Slider(
//                        value = standardHours.toFloat(),
//                        onValueChange = {
//                            draft = draft.copy(standardHours = it.toInt())
//                            saveTimesheetDraft(state, draft)
//                        },
//                        valueRange = 1f..24f,
//                        steps = 22,
//                        modifier = Modifier.semantics { contentDescription = "Hours" },
//                    )
//                }
//            }
//        }
//    }
//}
//