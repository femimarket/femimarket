//package market.femi.timesheet
//
//import androidx.compose.foundation.layout.Arrangement
//import androidx.compose.foundation.layout.Column
//import androidx.compose.foundation.layout.fillMaxSize
//import androidx.compose.foundation.layout.fillMaxWidth
//import androidx.compose.foundation.layout.padding
//import androidx.compose.foundation.layout.widthIn
//import androidx.compose.foundation.layout.wrapContentWidth
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.ArrowBack
//import androidx.compose.material.icons.filled.CalendarMonth
//import androidx.compose.material.icons.filled.DateRange
//import androidx.compose.material.icons.filled.Person
//import androidx.compose.material3.AssistChip
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.OutlinedTextField
//import androidx.compose.material3.Scaffold
//import androidx.compose.material3.Text
//import androidx.compose.material3.TextButton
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
//@OptIn(ExperimentalMaterial3Api::class)
//@Composable
//fun TimesheetStaff(state: State) {
//    var staffName by remember { mutableStateOf(state.kv.getString(TIMESHEET_STAFF_NAME_KEY, "")) }
//    var payPeriod by remember { mutableStateOf(state.kv.getString(TIMESHEET_PAY_PERIOD_KEY, "")) }
//    var tried by remember { mutableStateOf(false) }
//    Scaffold(
//        topBar = {
//            TopAppBar(
//                title = { Text("Staff details") },
//                navigationIcon = { IconButton(onClick = { state.nav.goBack() }) { Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back") } },
//                actions = {
//                    TextButton(onClick = {
//                        tried = true
//                        if (staffName.isNotBlank() && payPeriod.isNotBlank()) {
//                            state.kv.putString(TIMESHEET_STAFF_NAME_KEY, staffName)
//                            state.kv.putString(TIMESHEET_PAY_PERIOD_KEY, payPeriod)
//                            state.nav.goBack()
//                        }
//                    }) { Text("Save") }
//                },
//            )
//        },
//    ) { padding ->
//        Column(
//            modifier = Modifier.fillMaxSize().padding(padding).wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = 720.dp).padding(16.dp),
//            verticalArrangement = Arrangement.spacedBy(8.dp),
//        ) {
//            OutlinedTextField(
//                value = staffName,
//                onValueChange = { staffName = it },
//                label = { Text("Staff name") },
//                placeholder = { Text("Enter your full name") },
//                leadingIcon = { Icon(Icons.Filled.Person, contentDescription = null) },
//                isError = tried && staffName.isBlank(),
//                supportingText = if (tried && staffName.isBlank()) { { Text("Staff name is required") } } else null,
//                singleLine = true,
//                modifier = Modifier.fillMaxWidth(),
//            )
//            OutlinedTextField(
//                value = payPeriod,
//                onValueChange = { payPeriod = it },
//                label = { Text("Pay period") },
//                placeholder = { Text("e.g. 1st-30th April 2025") },
//                leadingIcon = { Icon(Icons.Filled.DateRange, contentDescription = null) },
//                isError = tried && payPeriod.isBlank(),
//                supportingText = if (tried && payPeriod.isBlank()) { { Text("Pay period is required") } } else null,
//                singleLine = true,
//                modifier = Modifier.fillMaxWidth(),
//            )
//            AssistChip(
//                onClick = { payPeriod = currentMonth() },
//                label = { Text("Use current month") },
//                leadingIcon = { Icon(Icons.Filled.CalendarMonth, contentDescription = null) },
//            )
//        }
//    }
//}
//