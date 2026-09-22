package market.femi.carer.users

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.Category
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Edit
import androidx.compose.material.icons.filled.Groups
import androidx.compose.material.icons.filled.Scale
import androidx.compose.material.icons.filled.Schedule
import androidx.compose.material.icons.filled.Timelapse
import androidx.compose.material.icons.filled.Wc
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.ExposedDropdownMenuBox
import androidx.compose.material3.ExposedDropdownMenuDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.MenuAnchorType
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TimeInput
import androidx.compose.material3.TimePicker
import androidx.compose.material3.TimePickerDialogDefaults
import androidx.compose.material3.TimePickerDisplayMode
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.rememberTimePickerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import androidx.window.core.layout.WindowSizeClass
import kotlinx.coroutines.launch
import kotlinx.datetime.LocalTime
import market.femi.State
import market.femi.care.models.Gender
import market.femi.care.models.Shift
import market.femi.care.models.ShiftUpdateRule
import market.femi.care.models.ShiftType

@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun CareUserServiceUserShift(state: State, id: Long) {
    var shift by remember { mutableStateOf<Shift?>(null) }
    var draftShift by remember { mutableStateOf<Shift?>(null) }
    var reason by remember { mutableStateOf("") }
    var reasonDialog by remember { mutableStateOf(false) }
    var shiftTypeExpanded by remember { mutableStateOf(false) }
    var genderExpanded by remember { mutableStateOf(false) }
    var earliestStartDialog by remember { mutableStateOf(false) }
    var latestStartDialog by remember { mutableStateOf(false) }
    var idealStartDialog by remember { mutableStateOf(false) }
    var permissionedFromDialog by remember { mutableStateOf(false) }
    var permissionedToDialog by remember { mutableStateOf(false) }
    LaunchedEffect(id) {
        shift = state.care.getShift(id)
        draftShift = shift
    }
    Scaffold(
        topBar = {
            TopAppBar(
                title = { draftShift?.let { Text("${it.availability.value} Rules - CareUserServiceUserShift.kt", maxLines = 1, overflow = TextOverflow.Ellipsis) } },
                subtitle = { Text("Each week's rota is built from these rules.") },
                navigationIcon = {
                    IconButton(onClick = { state.nav.goBack() }) {
                        Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back")
                    }
                },
                actions = {
                    IconButton(
                        onClick = { reasonDialog = true },
                        enabled = draftShift != shift,
                    ) {
                        Icon(Icons.Filled.Check, contentDescription = "Save")
                    }
                },
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = MaterialTheme.colorScheme.primaryContainer,
                    titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
                ),
            )
        },
    ) { padding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(padding)
                .verticalScroll(rememberScrollState())
                .wrapContentWidth(Alignment.CenterHorizontally)
                .widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)
                .fillMaxWidth()
                .padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(24.dp),
        ) {
            Column(
                modifier = Modifier.fillMaxWidth(),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Text(
                    text = "What must be true for this shift to run",
                    style = MaterialTheme.typography.headlineSmall,
                )
                Text(
                    text = "These are the rules the rota has to honour every week when it fills this slot. Every change needs a reason before it saves.",
                    style = MaterialTheme.typography.bodyLarge,
                )
            }
            draftShift?.let { draft ->
                Column(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Text(
                        text = "Shift type",
                        style = MaterialTheme.typography.titleMedium,
                    )
                    Text(
                        text = "The named kind of visit this is.",
                        style = MaterialTheme.typography.bodyLarge,
                    )
                    ExposedDropdownMenuBox(
                        expanded = shiftTypeExpanded,
                        onExpandedChange = { shiftTypeExpanded = it },
                    ) {
                        OutlinedTextField(
                            value = draft.shiftType?.value ?: "",
                            onValueChange = {},
                            readOnly = true,
                            label = { Text("Shift type") },
                            supportingText = { Text("Choose one.") },
                            placeholder = { Text("Not set") },
                            leadingIcon = { Icon(Icons.Filled.Category, contentDescription = null) },
                            trailingIcon = { ExposedDropdownMenuDefaults.TrailingIcon(expanded = shiftTypeExpanded) },
                            singleLine = true,
                            modifier = Modifier.menuAnchor(MenuAnchorType.PrimaryNotEditable),
                        )
                        ExposedDropdownMenu(
                            expanded = shiftTypeExpanded,
                            onDismissRequest = { shiftTypeExpanded = false },
                        ) {
                            DropdownMenuItem(
                                text = { Text("Not set") },
                                onClick = {
                                    draftShift = draft.copy(shiftType = null)
                                    shiftTypeExpanded = false
                                },
                            )
                            ShiftType.entries.forEach { shiftType ->
                                DropdownMenuItem(
                                    text = { Text(shiftType.value) },
                                    onClick = {
                                        draftShift = draft.copy(shiftType = shiftType)
                                        shiftTypeExpanded = false
                                    },
                                )
                            }
                        }
                    }
                }

                Column(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Text(
                        text = "Earliest start",
                        style = MaterialTheme.typography.titleMedium,
                    )
                    Text(
                        text = "The earliest time shift can start without notifying service user",
                        style = MaterialTheme.typography.bodyLarge,
                    )
                    OutlinedTextField(
                        value = draft.earliestStart ?: "",
                        onValueChange = {},
                        readOnly = true,
                        label = { Text("Time") },
                        supportingText = { Text("24-hour time.") },
                        placeholder = { Text("Not set") },
                        leadingIcon = { Icon(Icons.Filled.Schedule, contentDescription = null) },
                        trailingIcon = {
                            IconButton(onClick = { earliestStartDialog = true }) {
                                Icon(Icons.Filled.Edit, contentDescription = "Pick time")
                            }
                        },
                        singleLine = true,                    )
                    if (earliestStartDialog) {
                        val time = draft.earliestStart?.let { LocalTime.parse(it) }
                        val timePickerState = rememberTimePickerState(
                            initialHour = time?.hour ?: 9,
                            initialMinute = time?.minute ?: 0,
                            is24Hour = true,
                        )
                        var displayMode by remember { mutableStateOf(TimePickerDisplayMode.Picker) }
                        Dialog(
                            onDismissRequest = { earliestStartDialog = false },
                            properties = DialogProperties(usePlatformDefaultWidth = false),
                        ) {
                            Surface(
                                shape = MaterialTheme.shapes.extraLarge,
                                tonalElevation = 6.dp,
                                modifier = Modifier
                                    .width(IntrinsicSize.Min)
                                    .height(IntrinsicSize.Min)
                                    .background(shape = MaterialTheme.shapes.extraLarge, color = MaterialTheme.colorScheme.surface),
                            ) {
                                Column(
                                    modifier = Modifier.padding(24.dp),
                                    horizontalAlignment = Alignment.CenterHorizontally,
                                ) {
                                    Text(
                                        modifier = Modifier.fillMaxWidth().padding(bottom = 20.dp),
                                        text = "Earliest start",
                                        style = MaterialTheme.typography.labelMedium,
                                    )
                                    when (displayMode) {
                                        TimePickerDisplayMode.Picker -> TimePicker(state = timePickerState)
                                        else -> TimeInput(state = timePickerState)
                                    }
                                    Row(
                                        modifier = Modifier.height(40.dp).fillMaxWidth(),
                                    ) {
                                        TimePickerDialogDefaults.DisplayModeToggle(
                                            displayMode = displayMode,
                                            onDisplayModeChange = {
                                                displayMode = if (displayMode == TimePickerDisplayMode.Picker) TimePickerDisplayMode.Input else TimePickerDisplayMode.Picker
                                            },
                                        )
                                        Spacer(modifier = Modifier.weight(1f))
                                        TextButton(onClick = { earliestStartDialog = false }) { Text("Cancel") }
                                        TextButton(onClick = {
                                            draftShift = draft.copy(
                                                earliestStart = timePickerState.hour.toString().padStart(2, '0') + ":" +
                                                    timePickerState.minute.toString().padStart(2, '0') + ":00",
                                            )
                                            earliestStartDialog = false
                                        }) { Text("OK") }
                                    }
                                }
                            }
                        }
                    }
                }

                Column(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Text(
                        text = "Latest start",
                        style = MaterialTheme.typography.titleMedium,
                    )
                    Text(
                        text = "The latest time shift can start without notifying service user",
                        style = MaterialTheme.typography.bodyLarge,
                    )
                    OutlinedTextField(
                        value = draft.latestStart ?: "",
                        onValueChange = {},
                        readOnly = true,
                        label = { Text("Time") },
                        supportingText = { Text("24-hour time.") },
                        placeholder = { Text("Not set") },
                        leadingIcon = { Icon(Icons.Filled.Schedule, contentDescription = null) },
                        trailingIcon = {
                            IconButton(onClick = { latestStartDialog = true }) {
                                Icon(Icons.Filled.Edit, contentDescription = "Pick time")
                            }
                        },
                        singleLine = true,                    )
                    if (latestStartDialog) {
                        val time = draft.latestStart?.let { LocalTime.parse(it) }
                        val timePickerState = rememberTimePickerState(
                            initialHour = time?.hour ?: 9,
                            initialMinute = time?.minute ?: 0,
                            is24Hour = true,
                        )
                        var displayMode by remember { mutableStateOf(TimePickerDisplayMode.Picker) }
                        Dialog(
                            onDismissRequest = { latestStartDialog = false },
                            properties = DialogProperties(usePlatformDefaultWidth = false),
                        ) {
                            Surface(
                                shape = MaterialTheme.shapes.extraLarge,
                                tonalElevation = 6.dp,
                                modifier = Modifier
                                    .width(IntrinsicSize.Min)
                                    .height(IntrinsicSize.Min)
                                    .background(shape = MaterialTheme.shapes.extraLarge, color = MaterialTheme.colorScheme.surface),
                            ) {
                                Column(
                                    modifier = Modifier.padding(24.dp),
                                    horizontalAlignment = Alignment.CenterHorizontally,
                                ) {
                                    Text(
                                        modifier = Modifier.fillMaxWidth().padding(bottom = 20.dp),
                                        text = "Latest start",
                                        style = MaterialTheme.typography.labelMedium,
                                    )
                                    when (displayMode) {
                                        TimePickerDisplayMode.Picker -> TimePicker(state = timePickerState)
                                        else -> TimeInput(state = timePickerState)
                                    }
                                    Row(
                                        modifier = Modifier.height(40.dp).fillMaxWidth(),
                                    ) {
                                        TimePickerDialogDefaults.DisplayModeToggle(
                                            displayMode = displayMode,
                                            onDisplayModeChange = {
                                                displayMode = if (displayMode == TimePickerDisplayMode.Picker) TimePickerDisplayMode.Input else TimePickerDisplayMode.Picker
                                            },
                                        )
                                        Spacer(modifier = Modifier.weight(1f))
                                        TextButton(onClick = { latestStartDialog = false }) { Text("Cancel") }
                                        TextButton(onClick = {
                                            draftShift = draft.copy(
                                                latestStart = timePickerState.hour.toString().padStart(2, '0') + ":" +
                                                    timePickerState.minute.toString().padStart(2, '0') + ":00",
                                            )
                                            latestStartDialog = false
                                        }) { Text("OK") }
                                    }
                                }
                            }
                        }
                    }
                }

                Column(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Text(
                        text = "Ideal start",
                        style = MaterialTheme.typography.titleMedium,
                    )
                    Text(
                        text = "The ideal start time you aim for",
                        style = MaterialTheme.typography.bodyLarge,
                    )
                    OutlinedTextField(
                        value = draft.idealStart ?: "",
                        onValueChange = {},
                        readOnly = true,
                        label = { Text("Time") },
                        supportingText = { Text("24-hour time.") },
                        placeholder = { Text("Not set") },
                        leadingIcon = { Icon(Icons.Filled.Schedule, contentDescription = null) },
                        trailingIcon = {
                            IconButton(onClick = { idealStartDialog = true }) {
                                Icon(Icons.Filled.Edit, contentDescription = "Pick time")
                            }
                        },
                        singleLine = true,                    )
                    if (idealStartDialog) {
                        val time = draft.idealStart?.let { LocalTime.parse(it) }
                        val timePickerState = rememberTimePickerState(
                            initialHour = time?.hour ?: 9,
                            initialMinute = time?.minute ?: 0,
                            is24Hour = true,
                        )
                        var displayMode by remember { mutableStateOf(TimePickerDisplayMode.Picker) }
                        Dialog(
                            onDismissRequest = { idealStartDialog = false },
                            properties = DialogProperties(usePlatformDefaultWidth = false),
                        ) {
                            Surface(
                                shape = MaterialTheme.shapes.extraLarge,
                                tonalElevation = 6.dp,
                                modifier = Modifier
                                    .width(IntrinsicSize.Min)
                                    .height(IntrinsicSize.Min)
                                    .background(shape = MaterialTheme.shapes.extraLarge, color = MaterialTheme.colorScheme.surface),
                            ) {
                                Column(
                                    modifier = Modifier.padding(24.dp),
                                    horizontalAlignment = Alignment.CenterHorizontally,
                                ) {
                                    Text(
                                        modifier = Modifier.fillMaxWidth().padding(bottom = 20.dp),
                                        text = "Ideal start",
                                        style = MaterialTheme.typography.labelMedium,
                                    )
                                    when (displayMode) {
                                        TimePickerDisplayMode.Picker -> TimePicker(state = timePickerState)
                                        else -> TimeInput(state = timePickerState)
                                    }
                                    Row(
                                        modifier = Modifier.height(40.dp).fillMaxWidth(),
                                    ) {
                                        TimePickerDialogDefaults.DisplayModeToggle(
                                            displayMode = displayMode,
                                            onDisplayModeChange = {
                                                displayMode = if (displayMode == TimePickerDisplayMode.Picker) TimePickerDisplayMode.Input else TimePickerDisplayMode.Picker
                                            },
                                        )
                                        Spacer(modifier = Modifier.weight(1f))
                                        TextButton(onClick = { idealStartDialog = false }) { Text("Cancel") }
                                        TextButton(onClick = {
                                            draftShift = draft.copy(
                                                idealStart = timePickerState.hour.toString().padStart(2, '0') + ":" +
                                                    timePickerState.minute.toString().padStart(2, '0') + ":00",
                                            )
                                            idealStartDialog = false
                                        }) { Text("OK") }
                                    }
                                }
                            }
                        }
                    }
                }

                Column(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Text(
                        text = "Permissioned from",
                        style = MaterialTheme.typography.titleMedium,
                    )
                    Text(
                        text = "The earliest time a shift can start that would require service user permission.",
                        style = MaterialTheme.typography.bodyLarge,
                    )
                    OutlinedTextField(
                        value = draft.permissionedFrom ?: "",
                        onValueChange = {},
                        readOnly = true,
                        label = { Text("Time") },
                        supportingText = { Text("24-hour time.") },
                        placeholder = { Text("Not set") },
                        leadingIcon = { Icon(Icons.Filled.Schedule, contentDescription = null) },
                        trailingIcon = {
                            IconButton(onClick = { permissionedFromDialog = true }) {
                                Icon(Icons.Filled.Edit, contentDescription = "Pick time")
                            }
                        },
                        singleLine = true,                    )
                    if (permissionedFromDialog) {
                        val time = draft.permissionedFrom?.let { LocalTime.parse(it) }
                        val timePickerState = rememberTimePickerState(
                            initialHour = time?.hour ?: 9,
                            initialMinute = time?.minute ?: 0,
                            is24Hour = true,
                        )
                        var displayMode by remember { mutableStateOf(TimePickerDisplayMode.Picker) }
                        Dialog(
                            onDismissRequest = { permissionedFromDialog = false },
                            properties = DialogProperties(usePlatformDefaultWidth = false),
                        ) {
                            Surface(
                                shape = MaterialTheme.shapes.extraLarge,
                                tonalElevation = 6.dp,
                                modifier = Modifier
                                    .width(IntrinsicSize.Min)
                                    .height(IntrinsicSize.Min)
                                    .background(shape = MaterialTheme.shapes.extraLarge, color = MaterialTheme.colorScheme.surface),
                            ) {
                                Column(
                                    modifier = Modifier.padding(24.dp),
                                    horizontalAlignment = Alignment.CenterHorizontally,
                                ) {
                                    Text(
                                        modifier = Modifier.fillMaxWidth().padding(bottom = 20.dp),
                                        text = "Permissioned from",
                                        style = MaterialTheme.typography.labelMedium,
                                    )
                                    when (displayMode) {
                                        TimePickerDisplayMode.Picker -> TimePicker(state = timePickerState)
                                        else -> TimeInput(state = timePickerState)
                                    }
                                    Row(
                                        modifier = Modifier.height(40.dp).fillMaxWidth(),
                                    ) {
                                        TimePickerDialogDefaults.DisplayModeToggle(
                                            displayMode = displayMode,
                                            onDisplayModeChange = {
                                                displayMode = if (displayMode == TimePickerDisplayMode.Picker) TimePickerDisplayMode.Input else TimePickerDisplayMode.Picker
                                            },
                                        )
                                        Spacer(modifier = Modifier.weight(1f))
                                        TextButton(onClick = { permissionedFromDialog = false }) { Text("Cancel") }
                                        TextButton(onClick = {
                                            draftShift = draft.copy(
                                                permissionedFrom = timePickerState.hour.toString().padStart(2, '0') + ":" +
                                                    timePickerState.minute.toString().padStart(2, '0') + ":00",
                                            )
                                            permissionedFromDialog = false
                                        }) { Text("OK") }
                                    }
                                }
                            }
                        }
                    }
                }

                Column(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Text(
                        text = "Permissioned to",
                        style = MaterialTheme.typography.titleMedium,
                    )
                    Text(
                        text = "The latest time a shift can start that would require service user permission",
                        style = MaterialTheme.typography.bodyLarge,
                    )
                    OutlinedTextField(
                        value = draft.permissionedTo ?: "",
                        onValueChange = {},
                        readOnly = true,
                        label = { Text("Time") },
                        supportingText = { Text("24-hour time.") },
                        placeholder = { Text("Not set") },
                        leadingIcon = { Icon(Icons.Filled.Schedule, contentDescription = null) },
                        trailingIcon = {
                            IconButton(onClick = { permissionedToDialog = true }) {
                                Icon(Icons.Filled.Edit, contentDescription = "Pick time")
                            }
                        },
                        singleLine = true,                    )
                    if (permissionedToDialog) {
                        val time = draft.permissionedTo?.let { LocalTime.parse(it) }
                        val timePickerState = rememberTimePickerState(
                            initialHour = time?.hour ?: 9,
                            initialMinute = time?.minute ?: 0,
                            is24Hour = true,
                        )
                        var displayMode by remember { mutableStateOf(TimePickerDisplayMode.Picker) }
                        Dialog(
                            onDismissRequest = { permissionedToDialog = false },
                            properties = DialogProperties(usePlatformDefaultWidth = false),
                        ) {
                            Surface(
                                shape = MaterialTheme.shapes.extraLarge,
                                tonalElevation = 6.dp,
                                modifier = Modifier
                                    .width(IntrinsicSize.Min)
                                    .height(IntrinsicSize.Min)
                                    .background(shape = MaterialTheme.shapes.extraLarge, color = MaterialTheme.colorScheme.surface),
                            ) {
                                Column(
                                    modifier = Modifier.padding(24.dp),
                                    horizontalAlignment = Alignment.CenterHorizontally,
                                ) {
                                    Text(
                                        modifier = Modifier.fillMaxWidth().padding(bottom = 20.dp),
                                        text = "Permissioned to",
                                        style = MaterialTheme.typography.labelMedium,
                                    )
                                    when (displayMode) {
                                        TimePickerDisplayMode.Picker -> TimePicker(state = timePickerState)
                                        else -> TimeInput(state = timePickerState)
                                    }
                                    Row(
                                        modifier = Modifier.height(40.dp).fillMaxWidth(),
                                    ) {
                                        TimePickerDialogDefaults.DisplayModeToggle(
                                            displayMode = displayMode,
                                            onDisplayModeChange = {
                                                displayMode = if (displayMode == TimePickerDisplayMode.Picker) TimePickerDisplayMode.Input else TimePickerDisplayMode.Picker
                                            },
                                        )
                                        Spacer(modifier = Modifier.weight(1f))
                                        TextButton(onClick = { permissionedToDialog = false }) { Text("Cancel") }
                                        TextButton(onClick = {
                                            draftShift = draft.copy(
                                                permissionedTo = timePickerState.hour.toString().padStart(2, '0') + ":" +
                                                    timePickerState.minute.toString().padStart(2, '0') + ":00",
                                            )
                                            permissionedToDialog = false
                                        }) { Text("OK") }
                                    }
                                }
                            }
                        }
                    }
                }

                Column(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Text(
                        text = "Duration mins",
                        style = MaterialTheme.typography.titleMedium,
                    )
                    Text(
                        text = "How long does shift last in minutes",
                        style = MaterialTheme.typography.bodyLarge,
                    )
                    OutlinedTextField(
                        value = draft.durationMins?.toString() ?: "",
                        onValueChange = { draftShift = draft.copy(durationMins = it.toIntOrNull()) },
                        label = { Text("Minutes") },
                        supportingText = { Text("Whole minutes.") },
                        placeholder = { Text("Not set") },
                        leadingIcon = { Icon(Icons.Filled.Timelapse, contentDescription = null) },
                        suffix = { Text("mins") },
                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                        singleLine = true,                    )
                }

                Column(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Text(
                        text = "Max late mins",
                        style = MaterialTheme.typography.titleMedium,
                    )
                    Text(
                        text = "Maximum minutes staff can arrive late to shift",
                        style = MaterialTheme.typography.bodyLarge,
                    )
                    OutlinedTextField(
                        value = draft.maxLateMins?.toString() ?: "",
                        onValueChange = { draftShift = draft.copy(maxLateMins = it.toIntOrNull()) },
                        label = { Text("Minutes") },
                        supportingText = { Text("Whole minutes.") },
                        placeholder = { Text("Not set") },
                        leadingIcon = { Icon(Icons.Filled.Schedule, contentDescription = null) },
                        suffix = { Text("mins") },
                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                        singleLine = true,                    )
                }

                Column(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Text(
                        text = "Weight",
                        style = MaterialTheme.typography.titleMedium,
                    )
                    Text(
                        text = "On a scale of 1-10 how critical is shift coverage. 10 means missing it causes irreversible damage, 1 means bad but recoverable.",
                        style = MaterialTheme.typography.bodyLarge,
                    )
                    OutlinedTextField(
                        value = draft.weight.toString(),
                        onValueChange = { value -> value.toIntOrNull()?.let { draftShift = draft.copy(weight = it) } },
                        label = { Text("Weight") },
                        supportingText = { Text("A whole number.") },
                        leadingIcon = { Icon(Icons.Filled.Scale, contentDescription = null) },
                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                        singleLine = true,                    )
                }

                Column(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Text(
                        text = "Max early leave min",
                        style = MaterialTheme.typography.titleMedium,
                    )
                    Text(
                        text = "Maximum minutes staff can leave shift early",
                        style = MaterialTheme.typography.bodyLarge,
                    )
                    OutlinedTextField(
                        value = draft.maxEarlyLeaveMin.toString(),
                        onValueChange = { value -> value.toIntOrNull()?.let { draftShift = draft.copy(maxEarlyLeaveMin = it) } },
                        label = { Text("Minutes") },
                        supportingText = { Text("Whole minutes.") },
                        leadingIcon = { Icon(Icons.Filled.Schedule, contentDescription = null) },
                        suffix = { Text("mins") },
                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                        singleLine = true,                    )
                }

                Column(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Text(
                        text = "Staffs early leave count",
                        style = MaterialTheme.typography.titleMedium,
                    )
                    Text(
                        text = "How many staff can leave shift early",
                        style = MaterialTheme.typography.bodyLarge,
                    )
                    OutlinedTextField(
                        value = draft.staffsEarlyLeaveCount.toString(),
                        onValueChange = { value -> value.toIntOrNull()?.let { draftShift = draft.copy(staffsEarlyLeaveCount = it) } },
                        label = { Text("Staff") },
                        supportingText = { Text("A number of staff.") },
                        leadingIcon = { Icon(Icons.Filled.Groups, contentDescription = null) },
                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                        singleLine = true,                    )
                }

                Column(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Text(
                        text = "Staffs required",
                        style = MaterialTheme.typography.titleMedium,
                    )
                    Text(
                        text = "How many staff required for shift",
                        style = MaterialTheme.typography.bodyLarge,
                    )
                    OutlinedTextField(
                        value = draft.staffsRequired.toString(),
                        onValueChange = { value -> value.toIntOrNull()?.let { draftShift = draft.copy(staffsRequired = it) } },
                        label = { Text("Staff") },
                        supportingText = { Text("A number of staff.") },
                        leadingIcon = { Icon(Icons.Filled.Groups, contentDescription = null) },
                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                        singleLine = true,                    )
                }

                Column(
                    modifier = Modifier.fillMaxWidth(),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    Text(
                        text = "Gender",
                        style = MaterialTheme.typography.titleMedium,
                    )
                    Text(
                        text = "Shift require strictly male, female or no requirements",
                        style = MaterialTheme.typography.bodyLarge,
                    )
                    ExposedDropdownMenuBox(
                        expanded = genderExpanded,
                        onExpandedChange = { genderExpanded = it },
                    ) {
                        OutlinedTextField(
                            value = draft.gender?.value ?: "",
                            onValueChange = {},
                            readOnly = true,
                            label = { Text("Gender") },
                            supportingText = { Text("Choose one.") },
                            placeholder = { Text("Not set") },
                            leadingIcon = { Icon(Icons.Filled.Wc, contentDescription = null) },
                            trailingIcon = { ExposedDropdownMenuDefaults.TrailingIcon(expanded = genderExpanded) },
                            singleLine = true,
                            modifier = Modifier.menuAnchor(MenuAnchorType.PrimaryNotEditable),
                        )
                        ExposedDropdownMenu(
                            expanded = genderExpanded,
                            onDismissRequest = { genderExpanded = false },
                        ) {
                            DropdownMenuItem(
                                text = { Text("Not set") },
                                onClick = {
                                    draftShift = draft.copy(gender = null)
                                    genderExpanded = false
                                },
                            )
                            Gender.entries.forEach { gender ->
                                DropdownMenuItem(
                                    text = { Text(gender.value) },
                                    onClick = {
                                        draftShift = draft.copy(gender = gender)
                                        genderExpanded = false
                                    },
                                )
                            }
                        }
                    }
                }
            }
        }
    }
    if (reasonDialog) {
        AlertDialog(
            onDismissRequest = { reasonDialog = false },
            title = { Text("Why is this changing?") },
            text = {
                OutlinedTextField(
                    value = reason,
                    onValueChange = { reason = it },
                    label = { Text("Reason") },
                )
            },
            confirmButton = {
                TextButton(
                    enabled = reason.isNotBlank(),
                    onClick = {
                        reasonDialog = false
                        state.scope.launch {
                            draftShift?.let { draft ->
                                state.care.updateShiftRule(
                                    draft.id,
                                    ShiftUpdateRule(
                                        maxEarlyLeaveMin = draft.maxEarlyLeaveMin,
                                        reason = reason,
                                        staffsEarlyLeaveCount = draft.staffsEarlyLeaveCount,
                                        staffsRequired = draft.staffsRequired,
                                        status = draft.status,
                                        weight = draft.weight,
                                        durationMins = draft.durationMins,
                                        earliestStart = draft.earliestStart,
                                        gender = draft.gender,
                                        idealStart = draft.idealStart,
                                        latestStart = draft.latestStart,
                                        maxLateMins = draft.maxLateMins,
                                        permissionedFrom = draft.permissionedFrom,
                                        permissionedTo = draft.permissionedTo,
                                        shiftType = draft.shiftType,
                                    ),
                                )
                            }
                            shift = state.care.getShift(id)
                            draftShift = shift
                            reason = ""
                        }
                    },
                ) {
                    Text("Save")
                }
            },
            dismissButton = {
                TextButton(onClick = { reasonDialog = false }) {
                    Text("Cancel")
                }
            },
        )
    }
}
