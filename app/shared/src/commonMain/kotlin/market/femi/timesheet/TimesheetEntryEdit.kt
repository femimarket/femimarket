//package market.femi.timesheet
//
//import androidx.compose.foundation.interaction.MutableInteractionSource
//import androidx.compose.foundation.interaction.PressInteraction
//import androidx.compose.foundation.layout.Arrangement
//import androidx.compose.foundation.layout.Column
//import androidx.compose.foundation.layout.Row
//import androidx.compose.foundation.layout.fillMaxSize
//import androidx.compose.foundation.layout.fillMaxWidth
//import androidx.compose.foundation.layout.padding
//import androidx.compose.foundation.layout.widthIn
//import androidx.compose.foundation.layout.wrapContentWidth
//import androidx.compose.foundation.rememberScrollState
//import androidx.compose.foundation.text.KeyboardOptions
//import androidx.compose.foundation.verticalScroll
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.KeyboardArrowRight
//import androidx.compose.material.icons.filled.CalendarMonth
//import androidx.compose.material.icons.filled.Close
//import androidx.compose.material.icons.filled.Delete
//import androidx.compose.material.icons.filled.Schedule
//import androidx.compose.material3.AlertDialog
//import androidx.compose.material3.DatePicker
//import androidx.compose.material3.DatePickerDialog
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.OutlinedTextField
//import androidx.compose.material3.Scaffold
//import androidx.compose.material3.Text
//import androidx.compose.material3.TextButton
//import androidx.compose.material3.TimeInput
//import androidx.compose.material3.TopAppBar
//import androidx.compose.material3.rememberDatePickerState
//import androidx.compose.material3.rememberTimePickerState
//import androidx.compose.runtime.Composable
//import androidx.compose.runtime.LaunchedEffect
//import androidx.compose.runtime.getValue
//import androidx.compose.runtime.mutableStateOf
//import androidx.compose.runtime.remember
//import androidx.compose.runtime.setValue
//import androidx.compose.ui.Alignment
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.text.input.KeyboardCapitalization
//import androidx.compose.ui.unit.dp
//import market.femi.State
//
//@OptIn(ExperimentalMaterial3Api::class)
//@Composable
//fun TimesheetEntryEdit(state: State, id: Long) {
//    var draft by remember(state.nav.backStack.size) { mutableStateOf(timesheetDraft(state)) }
//    var tried by remember { mutableStateOf(false) }
//    var picker by remember { mutableStateOf("") }
//    var deleting by remember { mutableStateOf(false) }
//    val dateSource = remember { MutableInteractionSource() }
//    val startSource = remember { MutableInteractionSource() }
//    val endSource = remember { MutableInteractionSource() }
//    val visitTypeSource = remember { MutableInteractionSource() }
//    LaunchedEffect(dateSource) { dateSource.interactions.collect { if (it is PressInteraction.Release) picker = "date" } }
//    LaunchedEffect(startSource) { startSource.interactions.collect { if (it is PressInteraction.Release) picker = "start" } }
//    LaunchedEffect(endSource) { endSource.interactions.collect { if (it is PressInteraction.Release) picker = "end" } }
//    LaunchedEffect(visitTypeSource) { visitTypeSource.interactions.collect { if (it is PressInteraction.Release) state.nav.openUi("timesheet/entry/visit-type") } }
//    Scaffold(
//        topBar = {
//            TopAppBar(
//                title = { Text(if (id == 0L) "New entry" else "Edit entry") },
//                navigationIcon = { IconButton(onClick = { state.nav.goBack() }) { Icon(Icons.Filled.Close, contentDescription = "Close") } },
//                actions = {
//                    if (id != 0L) IconButton(onClick = { deleting = true }) { Icon(Icons.Filled.Delete, contentDescription = "Delete entry") }
//                    TextButton(onClick = {
//                        tried = true
//                        if (draft.timeFrom.isNotEmpty() && draft.timeTo.isNotEmpty() && draft.serviceUserInitials.isNotBlank() && draft.serviceUserPostCode.isNotBlank() && totalHours(draft) > 0.0) {
//                            saveTimesheetEntries(state, if (id == 0L) timesheetEntries(state) + draft else timesheetEntries(state).map { if (it.id == id) draft else it })
//                            state.nav.goBack()
//                        }
//                    }) { Text("Save") }
//                },
//            )
//        },
//    ) { padding ->
//        Column(
//            modifier = Modifier.fillMaxSize().padding(padding).wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = 720.dp).verticalScroll(rememberScrollState()).padding(16.dp),
//            verticalArrangement = Arrangement.spacedBy(16.dp),
//        ) {
//            OutlinedTextField(
//                value = dayLabel(draft.epochDay),
//                onValueChange = {},
//                readOnly = true,
//                label = { Text("Date") },
//                trailingIcon = { IconButton(onClick = { picker = "date" }) { Icon(Icons.Filled.CalendarMonth, contentDescription = "Pick date") } },
//                interactionSource = dateSource,
//                modifier = Modifier.fillMaxWidth(),
//            )
//            Row(horizontalArrangement = Arrangement.spacedBy(16.dp)) {
//                OutlinedTextField(
//                    value = draft.timeFrom,
//                    onValueChange = {},
//                    readOnly = true,
//                    label = { Text("Start") },
//                    trailingIcon = { IconButton(onClick = { picker = "start" }) { Icon(Icons.Filled.Schedule, contentDescription = "Pick start time") } },
//                    isError = tried && draft.timeFrom.isEmpty(),
//                    supportingText = if (tried && draft.timeFrom.isEmpty()) { { Text("Start time is required") } } else null,
//                    interactionSource = startSource,
//                    modifier = Modifier.weight(1f),
//                )
//                OutlinedTextField(
//                    value = draft.timeTo,
//                    onValueChange = {},
//                    readOnly = true,
//                    label = { Text("End") },
//                    trailingIcon = { IconButton(onClick = { picker = "end" }) { Icon(Icons.Filled.Schedule, contentDescription = "Pick end time") } },
//                    isError = tried && draft.timeTo.isEmpty(),
//                    supportingText = if (tried && draft.timeTo.isEmpty()) { { Text("End time is required") } } else null,
//                    interactionSource = endSource,
//                    modifier = Modifier.weight(1f),
//                )
//            }
//            Row(horizontalArrangement = Arrangement.spacedBy(16.dp)) {
//                OutlinedTextField(
//                    value = draft.serviceUserInitials,
//                    onValueChange = {
//                        draft = draft.copy(serviceUserInitials = it.uppercase())
//                        saveTimesheetDraft(state, draft)
//                    },
//                    label = { Text("Initials") },
//                    singleLine = true,
//                    keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Characters),
//                    isError = tried && draft.serviceUserInitials.isBlank(),
//                    supportingText = if (tried && draft.serviceUserInitials.isBlank()) { { Text("Service User Initials are required") } } else null,
//                    modifier = Modifier.weight(1f),
//                )
//                OutlinedTextField(
//                    value = draft.serviceUserPostCode,
//                    onValueChange = {
//                        draft = draft.copy(serviceUserPostCode = it.uppercase())
//                        saveTimesheetDraft(state, draft)
//                    },
//                    label = { Text("Postcode") },
//                    singleLine = true,
//                    keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Characters),
//                    isError = tried && draft.serviceUserPostCode.isBlank(),
//                    supportingText = if (tried && draft.serviceUserPostCode.isBlank()) { { Text("Service User Post Code is required") } } else null,
//                    modifier = Modifier.weight(1f),
//                )
//            }
//            OutlinedTextField(
//                value = if (totalHours(draft) == 0.0) "" else visitTypeNames(draft),
//                onValueChange = {},
//                readOnly = true,
//                label = { Text("Visit type") },
//                trailingIcon = { IconButton(onClick = { state.nav.openUi("timesheet/entry/visit-type") }) { Icon(Icons.AutoMirrored.Filled.KeyboardArrowRight, contentDescription = "Choose visit type") } },
//                isError = tried && totalHours(draft) == 0.0,
//                supportingText = { Text(if (tried && totalHours(draft) == 0.0) "At least one visit type must be selected" else "${twoDecimals(totalHours(draft))} hrs") },
//                interactionSource = visitTypeSource,
//                modifier = Modifier.fillMaxWidth(),
//            )
//        }
//    }
//
//    if (picker == "date") {
//        val datePickerState = rememberDatePickerState(initialSelectedDateMillis = draft.epochDay * 86_400_000L)
//        DatePickerDialog(
//            onDismissRequest = { picker = "" },
//            confirmButton = {
//                TextButton(onClick = {
//                    datePickerState.selectedDateMillis?.let { millis ->
//                        draft = draft.copy(epochDay = millis / 86_400_000L)
//                        saveTimesheetDraft(state, draft)
//                    }
//                    picker = ""
//                }) { Text("OK") }
//            },
//            dismissButton = { TextButton(onClick = { picker = "" }) { Text("Cancel") } },
//        ) {
//            DatePicker(state = datePickerState)
//        }
//    }
//
//    if (picker == "start" || picker == "end") {
//        val picked = if (picker == "start") draft.timeFrom else draft.timeTo
//        val timePickerState = rememberTimePickerState(
//            initialHour = if (picked.isEmpty()) 9 else picked.substringBefore(':').toInt(),
//            initialMinute = if (picked.isEmpty()) 0 else picked.substringAfter(':').toInt(),
//            is24Hour = true,
//        )
//        AlertDialog(
//            onDismissRequest = { picker = "" },
//            title = { Text(if (picker == "start") "Start time" else "End time") },
//            text = { TimeInput(state = timePickerState) },
//            confirmButton = {
//                TextButton(onClick = {
//                    val time = "${timePickerState.hour.toString().padStart(2, '0')}:${timePickerState.minute.toString().padStart(2, '0')}"
//                    draft = if (picker == "start") draft.copy(timeFrom = time) else draft.copy(timeTo = time)
//                    saveTimesheetDraft(state, draft)
//                    picker = ""
//                }) { Text("OK") }
//            },
//            dismissButton = { TextButton(onClick = { picker = "" }) { Text("Cancel") } },
//        )
//    }
//
//    if (deleting) {
//        AlertDialog(
//            onDismissRequest = { deleting = false },
//            title = { Text("Delete entry?") },
//            text = { Text("This action cannot be undone. This will permanently delete the timesheet entry.", style = MaterialTheme.typography.bodyMedium) },
//            confirmButton = {
//                TextButton(onClick = {
//                    saveTimesheetEntries(state, timesheetEntries(state).filter { it.id != id })
//                    deleting = false
//                    state.nav.goBack()
//                }) { Text("Delete") }
//            },
//            dismissButton = { TextButton(onClick = { deleting = false }) { Text("Cancel") } },
//        )
//    }
//}
//