//package market.femi.carer.users
//
//import market.femi.NAMESPACE_CARE
//import androidx.compose.foundation.background
//import androidx.compose.foundation.layout.Arrangement
//import androidx.compose.foundation.layout.Column
//import androidx.compose.foundation.layout.IntrinsicSize
//import androidx.compose.foundation.layout.Row
//import androidx.compose.foundation.layout.Spacer
//import androidx.compose.foundation.layout.fillMaxSize
//import androidx.compose.foundation.layout.fillMaxWidth
//import androidx.compose.foundation.layout.height
//import androidx.compose.foundation.layout.padding
//import androidx.compose.foundation.layout.width
//import androidx.compose.foundation.layout.widthIn
//import androidx.compose.foundation.layout.wrapContentWidth
//import androidx.compose.foundation.rememberScrollState
//import androidx.compose.foundation.text.KeyboardOptions
//import androidx.compose.foundation.verticalScroll
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.ArrowBack
//import androidx.compose.material.icons.filled.Category
//import androidx.compose.material.icons.filled.Check
//import androidx.compose.material.icons.filled.Edit
//import androidx.compose.material.icons.filled.Groups
//import androidx.compose.material.icons.filled.Scale
//import androidx.compose.material.icons.filled.Schedule
//import androidx.compose.material.icons.filled.Timelapse
//import androidx.compose.material.icons.filled.Wc
//import androidx.compose.material3.AlertDialog
//import androidx.compose.material3.DropdownMenuItem
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
//import androidx.compose.material3.ExposedDropdownMenuBox
//import androidx.compose.material3.ExposedDropdownMenuDefaults
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.MenuAnchorType
//import androidx.compose.material3.OutlinedTextField
//import androidx.compose.material3.Scaffold
//import androidx.compose.material3.Surface
//import androidx.compose.material3.Text
//import androidx.compose.material3.TextButton
//import androidx.compose.material3.TimeInput
//import androidx.compose.material3.TimePicker
//import androidx.compose.material3.TimePickerDialogDefaults
//import androidx.compose.material3.TimePickerDisplayMode
//import androidx.compose.material3.TopAppBar
//import androidx.compose.material3.TopAppBarDefaults
//import androidx.compose.material3.rememberTimePickerState
//import androidx.compose.runtime.Composable
//import androidx.compose.runtime.LaunchedEffect
//import androidx.compose.runtime.getValue
//import androidx.compose.runtime.mutableIntStateOf
//import androidx.compose.runtime.mutableStateOf
//import androidx.compose.runtime.remember
//import androidx.compose.runtime.setValue
//import androidx.compose.ui.Alignment
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.text.input.KeyboardType
//import androidx.compose.ui.text.style.TextOverflow
//import androidx.compose.ui.unit.dp
//import androidx.compose.ui.window.Dialog
//import androidx.compose.ui.window.DialogProperties
//import androidx.window.core.layout.WindowSizeClass
//import kotlinx.coroutines.launch
//import kotlinx.datetime.LocalTime
//import market.femi.State
//import market.femi.models.CARE_LIST_DOC_DOC_TYPE_SLOT
//import market.femi.models.CARE_LIST_SLOT_GENDER_FEMALE
//import market.femi.models.CARE_LIST_SLOT_GENDER_MALE
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_BEDTIME30
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_BEDTIME45
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_BEDTIME60
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_BREAKFAST30
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_BREAKFAST45
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_BREAKFAST60
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_LIVE_IN
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_LONG_HOURS
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_LUNCH30
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_LUNCH45
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_LUNCH60
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_TEA30
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_TEA45
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_TEA60
//import market.femi.models.CARE_LIST_SLOT_SLOT_TYPE_WAKING_NIGHT
//import market.femi.models.CareListSlotRef
//import market.femi.models.availabilityLabel
//import market.femi.models.genderLabel
//import market.femi.models.slotTypeLabel
//import market.femi.services.CareService
//
//
//@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
//@Composable
//fun CareUserServiceUserShift(state: State, id: Long) {
//    var shift by remember { mutableStateOf(CareListSlotRef(ByteArray(0))) }
//    var draftShift by remember { mutableStateOf(CareListSlotRef(ByteArray(0))) }
//    var reason by remember { mutableStateOf("") }
//    var reasonDialog by remember { mutableStateOf(false) }
//    var slotTypeExpanded by remember { mutableStateOf(false) }
//    var genderExpanded by remember { mutableStateOf(false) }
//    var earliestStartDialog by remember { mutableStateOf(false) }
//    var latestStartDialog by remember { mutableStateOf(false) }
//    var idealStartDialog by remember { mutableStateOf(false) }
//    var permissionedFromDialog by remember { mutableStateOf(false) }
//    var permissionedToDialog by remember { mutableStateOf(false) }
//    var rev by remember { mutableIntStateOf(0) }
//    LaunchedEffect(id) {
//        val shiftRef = state.care.listSlot(namespace = NAMESPACE_CARE, id = id, ops = CareService.ListSlot.OPS_ID_EQ)
//        shift = shiftRef
//        draftShift = CareListSlotRef(shiftRef.bytes.copyOf())
//    }
//    Scaffold(
//        topBar = {
//            TopAppBar(
//                title = { if (draftShift.size > 0) Text("${draftShift.availabilityLabel()} Rules - CareUserServiceUserShift.kt", maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                subtitle = { Text("Each week's rota is built from these rules.") },
//                navigationIcon = {
//                    IconButton(onClick = { state.nav.goBack() }) {
//                        Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back")
//                    }
//                },
//                actions = {
//                    IconButton(
//                        onClick = { reasonDialog = true },
//                        enabled = rev > 0 && !draftShift.bytes.contentEquals(shift.bytes),
//                    ) {
//                        Icon(Icons.Filled.Check, contentDescription = "Save")
//                    }
//                },
//                colors = TopAppBarDefaults.topAppBarColors(
//                    containerColor = MaterialTheme.colorScheme.primaryContainer,
//                    titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
//                ),
//            )
//        },
//    ) { padding ->
//        Column(
//            modifier = Modifier
//                .fillMaxSize()
//                .padding(padding)
//                .verticalScroll(rememberScrollState())
//                .wrapContentWidth(Alignment.CenterHorizontally)
//                .widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)
//                .fillMaxWidth()
//                .padding(16.dp),
//            verticalArrangement = Arrangement.spacedBy(24.dp),
//        ) {
//            Column(
//                modifier = Modifier.fillMaxWidth(),
//                verticalArrangement = Arrangement.spacedBy(12.dp),
//            ) {
//                Text(
//                    text = "What must be true for this shift to run",
//                    style = MaterialTheme.typography.headlineSmall,
//                )
//                Text(
//                    text = "These are the rules the rota has to honour every week when it fills this slot. Every change needs a reason before it saves.",
//                    style = MaterialTheme.typography.bodyLarge,
//                )
//            }
//            if (draftShift.size > 0) {
//                val draft = draftShift
//                rev.let {
//                Column(
//                    modifier = Modifier.fillMaxWidth(),
//                    verticalArrangement = Arrangement.spacedBy(12.dp),
//                ) {
//                    Text(
//                        text = "Shift type",
//                        style = MaterialTheme.typography.titleMedium,
//                    )
//                    Text(
//                        text = "The named kind of visit this is.",
//                        style = MaterialTheme.typography.bodyLarge,
//                    )
//                    ExposedDropdownMenuBox(
//                        expanded = slotTypeExpanded,
//                        onExpandedChange = { slotTypeExpanded = it },
//                    ) {
//                        OutlinedTextField(
//                            value = draft.slotType()?.let { slotTypeLabel(it) } ?: "",
//                            onValueChange = {},
//                            readOnly = true,
//                            label = { Text("Shift type") },
//                            supportingText = { Text("Choose one.") },
//                            placeholder = { Text("Not set") },
//                            leadingIcon = { Icon(Icons.Filled.Category, contentDescription = null) },
//                            trailingIcon = { ExposedDropdownMenuDefaults.TrailingIcon(expanded = slotTypeExpanded) },
//                            singleLine = true,
//                            modifier = Modifier.menuAnchor(MenuAnchorType.PrimaryNotEditable),
//                        )
//                        ExposedDropdownMenu(
//                            expanded = slotTypeExpanded,
//                            onDismissRequest = { slotTypeExpanded = false },
//                        ) {
//                            DropdownMenuItem(
//                                text = { Text("Not set") },
//                                onClick = {
//                                    draft.write(slotType = 1u)
//                                    rev++
//                                    slotTypeExpanded = false
//                                },
//                            )
//                            slotTypes.forEach { slotType ->
//                                DropdownMenuItem(
//                                    text = { Text(slotTypeLabel(slotType)) },
//                                    onClick = {
//                                        draft.write(slotType = slotType)
//                                        rev++
//                                        slotTypeExpanded = false
//                                    },
//                                )
//                            }
//                        }
//                    }
//                }
//
//                Column(
//                    modifier = Modifier.fillMaxWidth(),
//                    verticalArrangement = Arrangement.spacedBy(12.dp),
//                ) {
//                    Text(
//                        text = "Earliest start",
//                        style = MaterialTheme.typography.titleMedium,
//                    )
//                    Text(
//                        text = "The earliest time shift can start without notifying service user",
//                        style = MaterialTheme.typography.bodyLarge,
//                    )
//                    OutlinedTextField(
//                        value = draft.earliestStart()?.let { LocalTime.fromSecondOfDay(it.toInt() * 60).toString() } ?: "",
//                        onValueChange = {},
//                        readOnly = true,
//                        label = { Text("Time") },
//                        supportingText = { Text("24-hour time.") },
//                        placeholder = { Text("Not set") },
//                        leadingIcon = { Icon(Icons.Filled.Schedule, contentDescription = null) },
//                        trailingIcon = {
//                            IconButton(onClick = { earliestStartDialog = true }) {
//                                Icon(Icons.Filled.Edit, contentDescription = "Pick time")
//                            }
//                        },
//                        singleLine = true,                    )
//                    if (earliestStartDialog) {
//                        val time = draft.earliestStart()?.let { LocalTime.fromSecondOfDay(it.toInt() * 60) }
//                        val timePickerState = rememberTimePickerState(
//                            initialHour = time?.hour ?: 9,
//                            initialMinute = time?.minute ?: 0,
//                            is24Hour = true,
//                        )
//                        var displayMode by remember { mutableStateOf(TimePickerDisplayMode.Picker) }
//                        Dialog(
//                            onDismissRequest = { earliestStartDialog = false },
//                            properties = DialogProperties(usePlatformDefaultWidth = false),
//                        ) {
//                            Surface(
//                                shape = MaterialTheme.shapes.extraLarge,
//                                tonalElevation = 6.dp,
//                                modifier = Modifier
//                                    .width(IntrinsicSize.Min)
//                                    .height(IntrinsicSize.Min)
//                                    .background(shape = MaterialTheme.shapes.extraLarge, color = MaterialTheme.colorScheme.surface),
//                            ) {
//                                Column(
//                                    modifier = Modifier.padding(24.dp),
//                                    horizontalAlignment = Alignment.CenterHorizontally,
//                                ) {
//                                    Text(
//                                        modifier = Modifier.fillMaxWidth().padding(bottom = 20.dp),
//                                        text = "Earliest start",
//                                        style = MaterialTheme.typography.labelMedium,
//                                    )
//                                    when (displayMode) {
//                                        TimePickerDisplayMode.Picker -> TimePicker(state = timePickerState)
//                                        else -> TimeInput(state = timePickerState)
//                                    }
//                                    Row(
//                                        modifier = Modifier.height(40.dp).fillMaxWidth(),
//                                    ) {
//                                        TimePickerDialogDefaults.DisplayModeToggle(
//                                            displayMode = displayMode,
//                                            onDisplayModeChange = {
//                                                displayMode = if (displayMode == TimePickerDisplayMode.Picker) TimePickerDisplayMode.Input else TimePickerDisplayMode.Picker
//                                            },
//                                        )
//                                        Spacer(modifier = Modifier.weight(1f))
//                                        TextButton(onClick = { earliestStartDialog = false }) { Text("Cancel") }
//                                        TextButton(onClick = {
//                                            draft.write(
//                                                earliestStart = (timePickerState.hour * 60 + timePickerState.minute).toUShort(),
//                                            )
//                                            rev++
//                                            earliestStartDialog = false
//                                        }) { Text("OK") }
//                                    }
//                                }
//                            }
//                        }
//                    }
//                }
//
//                Column(
//                    modifier = Modifier.fillMaxWidth(),
//                    verticalArrangement = Arrangement.spacedBy(12.dp),
//                ) {
//                    Text(
//                        text = "Latest start",
//                        style = MaterialTheme.typography.titleMedium,
//                    )
//                    Text(
//                        text = "The latest time shift can start without notifying service user",
//                        style = MaterialTheme.typography.bodyLarge,
//                    )
//                    OutlinedTextField(
//                        value = draft.latestStart()?.let { LocalTime.fromSecondOfDay(it.toInt() * 60).toString() } ?: "",
//                        onValueChange = {},
//                        readOnly = true,
//                        label = { Text("Time") },
//                        supportingText = { Text("24-hour time.") },
//                        placeholder = { Text("Not set") },
//                        leadingIcon = { Icon(Icons.Filled.Schedule, contentDescription = null) },
//                        trailingIcon = {
//                            IconButton(onClick = { latestStartDialog = true }) {
//                                Icon(Icons.Filled.Edit, contentDescription = "Pick time")
//                            }
//                        },
//                        singleLine = true,                    )
//                    if (latestStartDialog) {
//                        val time = draft.latestStart()?.let { LocalTime.fromSecondOfDay(it.toInt() * 60) }
//                        val timePickerState = rememberTimePickerState(
//                            initialHour = time?.hour ?: 9,
//                            initialMinute = time?.minute ?: 0,
//                            is24Hour = true,
//                        )
//                        var displayMode by remember { mutableStateOf(TimePickerDisplayMode.Picker) }
//                        Dialog(
//                            onDismissRequest = { latestStartDialog = false },
//                            properties = DialogProperties(usePlatformDefaultWidth = false),
//                        ) {
//                            Surface(
//                                shape = MaterialTheme.shapes.extraLarge,
//                                tonalElevation = 6.dp,
//                                modifier = Modifier
//                                    .width(IntrinsicSize.Min)
//                                    .height(IntrinsicSize.Min)
//                                    .background(shape = MaterialTheme.shapes.extraLarge, color = MaterialTheme.colorScheme.surface),
//                            ) {
//                                Column(
//                                    modifier = Modifier.padding(24.dp),
//                                    horizontalAlignment = Alignment.CenterHorizontally,
//                                ) {
//                                    Text(
//                                        modifier = Modifier.fillMaxWidth().padding(bottom = 20.dp),
//                                        text = "Latest start",
//                                        style = MaterialTheme.typography.labelMedium,
//                                    )
//                                    when (displayMode) {
//                                        TimePickerDisplayMode.Picker -> TimePicker(state = timePickerState)
//                                        else -> TimeInput(state = timePickerState)
//                                    }
//                                    Row(
//                                        modifier = Modifier.height(40.dp).fillMaxWidth(),
//                                    ) {
//                                        TimePickerDialogDefaults.DisplayModeToggle(
//                                            displayMode = displayMode,
//                                            onDisplayModeChange = {
//                                                displayMode = if (displayMode == TimePickerDisplayMode.Picker) TimePickerDisplayMode.Input else TimePickerDisplayMode.Picker
//                                            },
//                                        )
//                                        Spacer(modifier = Modifier.weight(1f))
//                                        TextButton(onClick = { latestStartDialog = false }) { Text("Cancel") }
//                                        TextButton(onClick = {
//                                            draft.write(
//                                                latestStart = (timePickerState.hour * 60 + timePickerState.minute).toUShort(),
//                                            )
//                                            rev++
//                                            latestStartDialog = false
//                                        }) { Text("OK") }
//                                    }
//                                }
//                            }
//                        }
//                    }
//                }
//
//                Column(
//                    modifier = Modifier.fillMaxWidth(),
//                    verticalArrangement = Arrangement.spacedBy(12.dp),
//                ) {
//                    Text(
//                        text = "Ideal start",
//                        style = MaterialTheme.typography.titleMedium,
//                    )
//                    Text(
//                        text = "The ideal start time you aim for",
//                        style = MaterialTheme.typography.bodyLarge,
//                    )
//                    OutlinedTextField(
//                        value = draft.idealStart()?.let { LocalTime.fromSecondOfDay(it.toInt() * 60).toString() } ?: "",
//                        onValueChange = {},
//                        readOnly = true,
//                        label = { Text("Time") },
//                        supportingText = { Text("24-hour time.") },
//                        placeholder = { Text("Not set") },
//                        leadingIcon = { Icon(Icons.Filled.Schedule, contentDescription = null) },
//                        trailingIcon = {
//                            IconButton(onClick = { idealStartDialog = true }) {
//                                Icon(Icons.Filled.Edit, contentDescription = "Pick time")
//                            }
//                        },
//                        singleLine = true,                    )
//                    if (idealStartDialog) {
//                        val time = draft.idealStart()?.let { LocalTime.fromSecondOfDay(it.toInt() * 60) }
//                        val timePickerState = rememberTimePickerState(
//                            initialHour = time?.hour ?: 9,
//                            initialMinute = time?.minute ?: 0,
//                            is24Hour = true,
//                        )
//                        var displayMode by remember { mutableStateOf(TimePickerDisplayMode.Picker) }
//                        Dialog(
//                            onDismissRequest = { idealStartDialog = false },
//                            properties = DialogProperties(usePlatformDefaultWidth = false),
//                        ) {
//                            Surface(
//                                shape = MaterialTheme.shapes.extraLarge,
//                                tonalElevation = 6.dp,
//                                modifier = Modifier
//                                    .width(IntrinsicSize.Min)
//                                    .height(IntrinsicSize.Min)
//                                    .background(shape = MaterialTheme.shapes.extraLarge, color = MaterialTheme.colorScheme.surface),
//                            ) {
//                                Column(
//                                    modifier = Modifier.padding(24.dp),
//                                    horizontalAlignment = Alignment.CenterHorizontally,
//                                ) {
//                                    Text(
//                                        modifier = Modifier.fillMaxWidth().padding(bottom = 20.dp),
//                                        text = "Ideal start",
//                                        style = MaterialTheme.typography.labelMedium,
//                                    )
//                                    when (displayMode) {
//                                        TimePickerDisplayMode.Picker -> TimePicker(state = timePickerState)
//                                        else -> TimeInput(state = timePickerState)
//                                    }
//                                    Row(
//                                        modifier = Modifier.height(40.dp).fillMaxWidth(),
//                                    ) {
//                                        TimePickerDialogDefaults.DisplayModeToggle(
//                                            displayMode = displayMode,
//                                            onDisplayModeChange = {
//                                                displayMode = if (displayMode == TimePickerDisplayMode.Picker) TimePickerDisplayMode.Input else TimePickerDisplayMode.Picker
//                                            },
//                                        )
//                                        Spacer(modifier = Modifier.weight(1f))
//                                        TextButton(onClick = { idealStartDialog = false }) { Text("Cancel") }
//                                        TextButton(onClick = {
//                                            draft.write(
//                                                idealStart = (timePickerState.hour * 60 + timePickerState.minute).toUShort(),
//                                            )
//                                            rev++
//                                            idealStartDialog = false
//                                        }) { Text("OK") }
//                                    }
//                                }
//                            }
//                        }
//                    }
//                }
//
//                Column(
//                    modifier = Modifier.fillMaxWidth(),
//                    verticalArrangement = Arrangement.spacedBy(12.dp),
//                ) {
//                    Text(
//                        text = "Permissioned from",
//                        style = MaterialTheme.typography.titleMedium,
//                    )
//                    Text(
//                        text = "The earliest time a shift can start that would require service user permission.",
//                        style = MaterialTheme.typography.bodyLarge,
//                    )
//                    OutlinedTextField(
//                        value = draft.permissionedFrom()?.let { LocalTime.fromSecondOfDay(it.toInt() * 60).toString() } ?: "",
//                        onValueChange = {},
//                        readOnly = true,
//                        label = { Text("Time") },
//                        supportingText = { Text("24-hour time.") },
//                        placeholder = { Text("Not set") },
//                        leadingIcon = { Icon(Icons.Filled.Schedule, contentDescription = null) },
//                        trailingIcon = {
//                            IconButton(onClick = { permissionedFromDialog = true }) {
//                                Icon(Icons.Filled.Edit, contentDescription = "Pick time")
//                            }
//                        },
//                        singleLine = true,                    )
//                    if (permissionedFromDialog) {
//                        val time = draft.permissionedFrom()?.let { LocalTime.fromSecondOfDay(it.toInt() * 60) }
//                        val timePickerState = rememberTimePickerState(
//                            initialHour = time?.hour ?: 9,
//                            initialMinute = time?.minute ?: 0,
//                            is24Hour = true,
//                        )
//                        var displayMode by remember { mutableStateOf(TimePickerDisplayMode.Picker) }
//                        Dialog(
//                            onDismissRequest = { permissionedFromDialog = false },
//                            properties = DialogProperties(usePlatformDefaultWidth = false),
//                        ) {
//                            Surface(
//                                shape = MaterialTheme.shapes.extraLarge,
//                                tonalElevation = 6.dp,
//                                modifier = Modifier
//                                    .width(IntrinsicSize.Min)
//                                    .height(IntrinsicSize.Min)
//                                    .background(shape = MaterialTheme.shapes.extraLarge, color = MaterialTheme.colorScheme.surface),
//                            ) {
//                                Column(
//                                    modifier = Modifier.padding(24.dp),
//                                    horizontalAlignment = Alignment.CenterHorizontally,
//                                ) {
//                                    Text(
//                                        modifier = Modifier.fillMaxWidth().padding(bottom = 20.dp),
//                                        text = "Permissioned from",
//                                        style = MaterialTheme.typography.labelMedium,
//                                    )
//                                    when (displayMode) {
//                                        TimePickerDisplayMode.Picker -> TimePicker(state = timePickerState)
//                                        else -> TimeInput(state = timePickerState)
//                                    }
//                                    Row(
//                                        modifier = Modifier.height(40.dp).fillMaxWidth(),
//                                    ) {
//                                        TimePickerDialogDefaults.DisplayModeToggle(
//                                            displayMode = displayMode,
//                                            onDisplayModeChange = {
//                                                displayMode = if (displayMode == TimePickerDisplayMode.Picker) TimePickerDisplayMode.Input else TimePickerDisplayMode.Picker
//                                            },
//                                        )
//                                        Spacer(modifier = Modifier.weight(1f))
//                                        TextButton(onClick = { permissionedFromDialog = false }) { Text("Cancel") }
//                                        TextButton(onClick = {
//                                            draft.write(
//                                                permissionedFrom = (timePickerState.hour * 60 + timePickerState.minute).toUShort(),
//                                            )
//                                            rev++
//                                            permissionedFromDialog = false
//                                        }) { Text("OK") }
//                                    }
//                                }
//                            }
//                        }
//                    }
//                }
//
//                Column(
//                    modifier = Modifier.fillMaxWidth(),
//                    verticalArrangement = Arrangement.spacedBy(12.dp),
//                ) {
//                    Text(
//                        text = "Permissioned to",
//                        style = MaterialTheme.typography.titleMedium,
//                    )
//                    Text(
//                        text = "The latest time a shift can start that would require service user permission",
//                        style = MaterialTheme.typography.bodyLarge,
//                    )
//                    OutlinedTextField(
//                        value = draft.permissionedTo()?.let { LocalTime.fromSecondOfDay(it.toInt() * 60).toString() } ?: "",
//                        onValueChange = {},
//                        readOnly = true,
//                        label = { Text("Time") },
//                        supportingText = { Text("24-hour time.") },
//                        placeholder = { Text("Not set") },
//                        leadingIcon = { Icon(Icons.Filled.Schedule, contentDescription = null) },
//                        trailingIcon = {
//                            IconButton(onClick = { permissionedToDialog = true }) {
//                                Icon(Icons.Filled.Edit, contentDescription = "Pick time")
//                            }
//                        },
//                        singleLine = true,                    )
//                    if (permissionedToDialog) {
//                        val time = draft.permissionedTo()?.let { LocalTime.fromSecondOfDay(it.toInt() * 60) }
//                        val timePickerState = rememberTimePickerState(
//                            initialHour = time?.hour ?: 9,
//                            initialMinute = time?.minute ?: 0,
//                            is24Hour = true,
//                        )
//                        var displayMode by remember { mutableStateOf(TimePickerDisplayMode.Picker) }
//                        Dialog(
//                            onDismissRequest = { permissionedToDialog = false },
//                            properties = DialogProperties(usePlatformDefaultWidth = false),
//                        ) {
//                            Surface(
//                                shape = MaterialTheme.shapes.extraLarge,
//                                tonalElevation = 6.dp,
//                                modifier = Modifier
//                                    .width(IntrinsicSize.Min)
//                                    .height(IntrinsicSize.Min)
//                                    .background(shape = MaterialTheme.shapes.extraLarge, color = MaterialTheme.colorScheme.surface),
//                            ) {
//                                Column(
//                                    modifier = Modifier.padding(24.dp),
//                                    horizontalAlignment = Alignment.CenterHorizontally,
//                                ) {
//                                    Text(
//                                        modifier = Modifier.fillMaxWidth().padding(bottom = 20.dp),
//                                        text = "Permissioned to",
//                                        style = MaterialTheme.typography.labelMedium,
//                                    )
//                                    when (displayMode) {
//                                        TimePickerDisplayMode.Picker -> TimePicker(state = timePickerState)
//                                        else -> TimeInput(state = timePickerState)
//                                    }
//                                    Row(
//                                        modifier = Modifier.height(40.dp).fillMaxWidth(),
//                                    ) {
//                                        TimePickerDialogDefaults.DisplayModeToggle(
//                                            displayMode = displayMode,
//                                            onDisplayModeChange = {
//                                                displayMode = if (displayMode == TimePickerDisplayMode.Picker) TimePickerDisplayMode.Input else TimePickerDisplayMode.Picker
//                                            },
//                                        )
//                                        Spacer(modifier = Modifier.weight(1f))
//                                        TextButton(onClick = { permissionedToDialog = false }) { Text("Cancel") }
//                                        TextButton(onClick = {
//                                            draft.write(
//                                                permissionedTo = (timePickerState.hour * 60 + timePickerState.minute).toUShort(),
//                                            )
//                                            rev++
//                                            permissionedToDialog = false
//                                        }) { Text("OK") }
//                                    }
//                                }
//                            }
//                        }
//                    }
//                }
//
//                Column(
//                    modifier = Modifier.fillMaxWidth(),
//                    verticalArrangement = Arrangement.spacedBy(12.dp),
//                ) {
//                    Text(
//                        text = "Duration mins",
//                        style = MaterialTheme.typography.titleMedium,
//                    )
//                    Text(
//                        text = "How long does shift last in minutes",
//                        style = MaterialTheme.typography.bodyLarge,
//                    )
//                    OutlinedTextField(
//                        value = draft.durationMins()?.toString() ?: "",
//                        onValueChange = { value -> value.toUShortOrNull()?.let { draft.write(durationMins = it); rev++ } },
//                        label = { Text("Minutes") },
//                        supportingText = { Text("Whole minutes.") },
//                        placeholder = { Text("Not set") },
//                        leadingIcon = { Icon(Icons.Filled.Timelapse, contentDescription = null) },
//                        suffix = { Text("mins") },
//                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
//                        singleLine = true,                    )
//                }
//
//                Column(
//                    modifier = Modifier.fillMaxWidth(),
//                    verticalArrangement = Arrangement.spacedBy(12.dp),
//                ) {
//                    Text(
//                        text = "Max late mins",
//                        style = MaterialTheme.typography.titleMedium,
//                    )
//                    Text(
//                        text = "Maximum minutes staff can arrive late to shift",
//                        style = MaterialTheme.typography.bodyLarge,
//                    )
//                    OutlinedTextField(
//                        value = draft.maxLateMins()?.toString() ?: "",
//                        onValueChange = { value -> value.toUByteOrNull()?.let { draft.write(maxLateMins = it); rev++ } },
//                        label = { Text("Minutes") },
//                        supportingText = { Text("Whole minutes.") },
//                        placeholder = { Text("Not set") },
//                        leadingIcon = { Icon(Icons.Filled.Schedule, contentDescription = null) },
//                        suffix = { Text("mins") },
//                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
//                        singleLine = true,                    )
//                }
//
//                Column(
//                    modifier = Modifier.fillMaxWidth(),
//                    verticalArrangement = Arrangement.spacedBy(12.dp),
//                ) {
//                    Text(
//                        text = "Weight",
//                        style = MaterialTheme.typography.titleMedium,
//                    )
//                    Text(
//                        text = "On a scale of 1-10 how critical is shift coverage. 10 means missing it causes irreversible damage, 1 means bad but recoverable.",
//                        style = MaterialTheme.typography.bodyLarge,
//                    )
//                    OutlinedTextField(
//                        value = draft.weight().toString(),
//                        onValueChange = { value -> value.toUByteOrNull()?.let { draft.write(weight = it); rev++ } },
//                        label = { Text("Weight") },
//                        supportingText = { Text("A whole number.") },
//                        leadingIcon = { Icon(Icons.Filled.Scale, contentDescription = null) },
//                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
//                        singleLine = true,                    )
//                }
//
//                Column(
//                    modifier = Modifier.fillMaxWidth(),
//                    verticalArrangement = Arrangement.spacedBy(12.dp),
//                ) {
//                    Text(
//                        text = "Max early leave min",
//                        style = MaterialTheme.typography.titleMedium,
//                    )
//                    Text(
//                        text = "Maximum minutes staff can leave shift early",
//                        style = MaterialTheme.typography.bodyLarge,
//                    )
//                    OutlinedTextField(
//                        value = draft.maxEarlyLeaveMin().toString(),
//                        onValueChange = { value -> value.toUByteOrNull()?.let { draft.write(maxEarlyLeaveMin = it); rev++ } },
//                        label = { Text("Minutes") },
//                        supportingText = { Text("Whole minutes.") },
//                        leadingIcon = { Icon(Icons.Filled.Schedule, contentDescription = null) },
//                        suffix = { Text("mins") },
//                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
//                        singleLine = true,                    )
//                }
//
//                Column(
//                    modifier = Modifier.fillMaxWidth(),
//                    verticalArrangement = Arrangement.spacedBy(12.dp),
//                ) {
//                    Text(
//                        text = "Staffs early leave count",
//                        style = MaterialTheme.typography.titleMedium,
//                    )
//                    Text(
//                        text = "How many staff can leave shift early",
//                        style = MaterialTheme.typography.bodyLarge,
//                    )
//                    OutlinedTextField(
//                        value = draft.staffsEarlyLeaveCount().toString(),
//                        onValueChange = { value -> value.toUByteOrNull()?.let { draft.write(staffsEarlyLeaveCount = it); rev++ } },
//                        label = { Text("Staff") },
//                        supportingText = { Text("A number of staff.") },
//                        leadingIcon = { Icon(Icons.Filled.Groups, contentDescription = null) },
//                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
//                        singleLine = true,                    )
//                }
//
//                Column(
//                    modifier = Modifier.fillMaxWidth(),
//                    verticalArrangement = Arrangement.spacedBy(12.dp),
//                ) {
//                    Text(
//                        text = "Staffs required",
//                        style = MaterialTheme.typography.titleMedium,
//                    )
//                    Text(
//                        text = "How many staff required for shift",
//                        style = MaterialTheme.typography.bodyLarge,
//                    )
//                    OutlinedTextField(
//                        value = draft.staffsRequired().toString(),
//                        onValueChange = { value -> value.toUByteOrNull()?.let { draft.write(staffsRequired = it); rev++ } },
//                        label = { Text("Staff") },
//                        supportingText = { Text("A number of staff.") },
//                        leadingIcon = { Icon(Icons.Filled.Groups, contentDescription = null) },
//                        keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
//                        singleLine = true,                    )
//                }
//
//                Column(
//                    modifier = Modifier.fillMaxWidth(),
//                    verticalArrangement = Arrangement.spacedBy(12.dp),
//                ) {
//                    Text(
//                        text = "Gender",
//                        style = MaterialTheme.typography.titleMedium,
//                    )
//                    Text(
//                        text = "Shift require strictly male, female or no requirements",
//                        style = MaterialTheme.typography.bodyLarge,
//                    )
//                    ExposedDropdownMenuBox(
//                        expanded = genderExpanded,
//                        onExpandedChange = { genderExpanded = it },
//                    ) {
//                        OutlinedTextField(
//                            value = draft.gender()?.let { genderLabel(it) } ?: "",
//                            onValueChange = {},
//                            readOnly = true,
//                            label = { Text("Gender") },
//                            supportingText = { Text("Choose one.") },
//                            placeholder = { Text("Not set") },
//                            leadingIcon = { Icon(Icons.Filled.Wc, contentDescription = null) },
//                            trailingIcon = { ExposedDropdownMenuDefaults.TrailingIcon(expanded = genderExpanded) },
//                            singleLine = true,
//                            modifier = Modifier.menuAnchor(MenuAnchorType.PrimaryNotEditable),
//                        )
//                        ExposedDropdownMenu(
//                            expanded = genderExpanded,
//                            onDismissRequest = { genderExpanded = false },
//                        ) {
//                            DropdownMenuItem(
//                                text = { Text("Not set") },
//                                onClick = {
//                                    draft.write(gender = CARE_LIST_SLOT_GENDER_FEMALE)
//                                    rev++
//                                    genderExpanded = false
//                                },
//                            )
//                            genders.forEach { gender ->
//                                DropdownMenuItem(
//                                    text = { Text(genderLabel(gender)) },
//                                    onClick = {
//                                        draft.write(gender = gender)
//                                        rev++
//                                        genderExpanded = false
//                                    },
//                                )
//                            }
//                        }
//                    }
//                }
//                }
//            }
//        }
//    }
//    if (reasonDialog) {
//        AlertDialog(
//            onDismissRequest = { reasonDialog = false },
//            title = { Text("Why is this changing?") },
//            text = {
//                OutlinedTextField(
//                    value = reason,
//                    onValueChange = { reason = it },
//                    label = { Text("Reason") },
//                )
//            },
//            confirmButton = {
//                TextButton(
//                    enabled = reason.isNotBlank(),
//                    onClick = {
//                        reasonDialog = false
//                        state.scope.launch {
//                            if (draftShift.size > 0) {
//                                val draft = draftShift
//                                state.care.patchListSlotSlotType(namespace = NAMESPACE_CARE, id = draft.id().toLong(), slotType = draft.slotType())
//                                state.care.patchListSlotEarliestStart(namespace = NAMESPACE_CARE, id = draft.id().toLong(), earliestStart = draft.earliestStart())
//                                state.care.patchListSlotLatestStart(namespace = NAMESPACE_CARE, id = draft.id().toLong(), latestStart = draft.latestStart())
//                                state.care.patchListSlotIdealStart(namespace = NAMESPACE_CARE, id = draft.id().toLong(), idealStart = draft.idealStart())
//                                state.care.patchListSlotPermissionedFrom(namespace = NAMESPACE_CARE, id = draft.id().toLong(), permissionedFrom = draft.permissionedFrom())
//                                state.care.patchListSlotPermissionedTo(namespace = NAMESPACE_CARE, id = draft.id().toLong(), permissionedTo = draft.permissionedTo())
//                                state.care.patchListSlotDurationMins(namespace = NAMESPACE_CARE, id = draft.id().toLong(), durationMins = draft.durationMins())
//                                state.care.patchListSlotMaxLateMins(namespace = NAMESPACE_CARE, id = draft.id().toLong(), maxLateMins = draft.maxLateMins())
//                                state.care.patchListSlotWeight(namespace = NAMESPACE_CARE, id = draft.id().toLong(), weight = draft.weight())
//                                state.care.patchListSlotMaxEarlyLeaveMin(namespace = NAMESPACE_CARE, id = draft.id().toLong(), maxEarlyLeaveMin = draft.maxEarlyLeaveMin())
//                                state.care.patchListSlotStaffsEarlyLeaveCount(namespace = NAMESPACE_CARE, id = draft.id().toLong(), staffsEarlyLeaveCount = draft.staffsEarlyLeaveCount())
//                                state.care.patchListSlotGender(namespace = NAMESPACE_CARE, id = draft.id().toLong(), gender = draft.gender())
//                                state.care.patchListSlotStaffsRequired(namespace = NAMESPACE_CARE, id = draft.id().toLong(), staffsRequired = draft.staffsRequired())
//                                state.care.createListDoc(namespace = NAMESPACE_CARE, userId = state.userListId.id().toLong(), bId = draft.id().toLong(), docType = CARE_LIST_DOC_DOC_TYPE_SLOT)
//                            }
//                            val shiftRef = state.care.listSlot(namespace = NAMESPACE_CARE, id = id, ops = CareService.ListSlot.OPS_ID_EQ)
//                            shift = shiftRef
//                            draftShift = CareListSlotRef(shiftRef.bytes.copyOf())
//                            rev = 0
//                            reason = ""
//                        }
//                    },
//                ) {
//                    Text("Save")
//                }
//            },
//            dismissButton = {
//                TextButton(onClick = { reasonDialog = false }) {
//                    Text("Cancel")
//                }
//            },
//        )
//    }
//}
//
//private val slotTypes = listOf(
//    CARE_LIST_SLOT_SLOT_TYPE_BREAKFAST30, CARE_LIST_SLOT_SLOT_TYPE_BREAKFAST45, CARE_LIST_SLOT_SLOT_TYPE_BREAKFAST60,
//    CARE_LIST_SLOT_SLOT_TYPE_LUNCH30, CARE_LIST_SLOT_SLOT_TYPE_LUNCH45, CARE_LIST_SLOT_SLOT_TYPE_LUNCH60,
//    CARE_LIST_SLOT_SLOT_TYPE_TEA30, CARE_LIST_SLOT_SLOT_TYPE_TEA45, CARE_LIST_SLOT_SLOT_TYPE_TEA60,
//    CARE_LIST_SLOT_SLOT_TYPE_BEDTIME30, CARE_LIST_SLOT_SLOT_TYPE_BEDTIME45, CARE_LIST_SLOT_SLOT_TYPE_BEDTIME60,
//    CARE_LIST_SLOT_SLOT_TYPE_LONG_HOURS, CARE_LIST_SLOT_SLOT_TYPE_WAKING_NIGHT, CARE_LIST_SLOT_SLOT_TYPE_LIVE_IN,
//)
//
//private val genders = listOf(CARE_LIST_SLOT_GENDER_FEMALE, CARE_LIST_SLOT_GENDER_MALE)
//