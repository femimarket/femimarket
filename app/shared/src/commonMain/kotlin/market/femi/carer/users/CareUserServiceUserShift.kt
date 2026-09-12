package market.femi.carer.users

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.Check
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.window.core.layout.WindowSizeClass
import kotlinx.coroutines.launch
import market.femi.State
import market.femi.care.models.Gender
import market.femi.care.models.Shift
import market.femi.care.models.ShiftPutRule
import market.femi.care.models.ShiftType

@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun CareUserServiceUserShift(state: State, id: String) {
    var shift by remember { mutableStateOf<Shift?>(null) }
    var draftShift by remember { mutableStateOf<Shift?>(null) }
    var reason by remember { mutableStateOf("") }
    var reasonDialog by remember { mutableStateOf(false) }
    var shiftTypeMenu by remember { mutableStateOf(false) }
    var genderMenu by remember { mutableStateOf(false) }
    LaunchedEffect(id) {
        shift = state.care.getShift(id)
        draftShift = shift
    }
    Scaffold(
        topBar = {
            TopAppBar(
                title = { draftShift?.let { Text("${it.availability.value} Rules", maxLines = 1, overflow = TextOverflow.Ellipsis) } },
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
                .padding(24.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            Text(
                text = "What must be true for this shift to run",
                style = MaterialTheme.typography.headlineMedium,
            )
            Text(
                text = "These are the rules the rota has to honour every week when it fills this slot. Every change needs a reason before it saves.",
                style = MaterialTheme.typography.bodyLarge,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            draftShift?.let { draft ->
                Text("Shift type", style = MaterialTheme.typography.headlineSmall)
                Text("The named kind of visit this is.", style = MaterialTheme.typography.bodyLarge)
                Box {
                    OutlinedButton(onClick = { shiftTypeMenu = true }) {
                        Text(draft.shiftType?.value ?: "Not set")
                    }
                    DropdownMenu(expanded = shiftTypeMenu, onDismissRequest = { shiftTypeMenu = false }) {
                        DropdownMenuItem(
                            text = { Text("Not set") },
                            onClick = {
                                draftShift = draft.copy(shiftType = null)
                                shiftTypeMenu = false
                            },
                        )
                        ShiftType.entries.forEach { shiftType ->
                            DropdownMenuItem(
                                text = { Text(shiftType.value) },
                                onClick = {
                                    draftShift = draft.copy(shiftType = shiftType)
                                    shiftTypeMenu = false
                                },
                            )
                        }
                    }
                }

                Text("Earliest start", style = MaterialTheme.typography.headlineSmall)
                Text("The earliest the staff may start.", style = MaterialTheme.typography.bodyLarge)
                OutlinedTextField(
                    value = draft.earliestStart ?: "",
                    onValueChange = { draftShift = draft.copy(earliestStart = it.ifBlank { null }) },
                )

                Text("Latest start", style = MaterialTheme.typography.headlineSmall)
                Text("The latest the staff may start.", style = MaterialTheme.typography.bodyLarge)
                OutlinedTextField(
                    value = draft.latestStart ?: "",
                    onValueChange = { draftShift = draft.copy(latestStart = it.ifBlank { null }) },
                )

                Text("Ideal start", style = MaterialTheme.typography.headlineSmall)
                Text("The start time to aim for.", style = MaterialTheme.typography.bodyLarge)
                OutlinedTextField(
                    value = draft.idealStart ?: "",
                    onValueChange = { draftShift = draft.copy(idealStart = it.ifBlank { null }) },
                )

                Text("Permissioned from", style = MaterialTheme.typography.headlineSmall)
                Text("The start of the permissioned window.", style = MaterialTheme.typography.bodyLarge)
                OutlinedTextField(
                    value = draft.permissionedFrom ?: "",
                    onValueChange = { draftShift = draft.copy(permissionedFrom = it.ifBlank { null }) },
                )

                Text("Permissioned to", style = MaterialTheme.typography.headlineSmall)
                Text("The end of the permissioned window.", style = MaterialTheme.typography.bodyLarge)
                OutlinedTextField(
                    value = draft.permissionedTo ?: "",
                    onValueChange = { draftShift = draft.copy(permissionedTo = it.ifBlank { null }) },
                )

                Text("Start time", style = MaterialTheme.typography.headlineSmall)
                Text("The start time held on this shift.", style = MaterialTheme.typography.bodyLarge)
                OutlinedTextField(
                    value = draft.startTime ?: "",
                    onValueChange = { draftShift = draft.copy(startTime = it.ifBlank { null }) },
                )

                Text("End time", style = MaterialTheme.typography.headlineSmall)
                Text("The end time held on this shift.", style = MaterialTheme.typography.bodyLarge)
                OutlinedTextField(
                    value = draft.endTime ?: "",
                    onValueChange = { draftShift = draft.copy(endTime = it.ifBlank { null }) },
                )

                Text("Duration mins", style = MaterialTheme.typography.headlineSmall)
                Text("How many minutes the visit lasts.", style = MaterialTheme.typography.bodyLarge)
                OutlinedTextField(
                    value = draft.durationMins?.toString() ?: "",
                    onValueChange = { draftShift = draft.copy(durationMins = it.toIntOrNull()) },
                )

                Text("Max late mins", style = MaterialTheme.typography.headlineSmall)
                Text("How many minutes late the start may be.", style = MaterialTheme.typography.bodyLarge)
                OutlinedTextField(
                    value = draft.maxLateMins?.toString() ?: "",
                    onValueChange = { draftShift = draft.copy(maxLateMins = it.toIntOrNull()) },
                )

                Text("Weight", style = MaterialTheme.typography.headlineSmall)
                Text("How much this shift counts when the rota is solved.", style = MaterialTheme.typography.bodyLarge)
                OutlinedTextField(
                    value = draft.weight.toString(),
                    onValueChange = { value -> value.toIntOrNull()?.let { draftShift = draft.copy(weight = it) } },
                )

                Text("Max early leave min", style = MaterialTheme.typography.headlineSmall)
                Text("How many minutes early the staff may leave.", style = MaterialTheme.typography.bodyLarge)
                OutlinedTextField(
                    value = draft.maxEarlyLeaveMin.toString(),
                    onValueChange = { value -> value.toIntOrNull()?.let { draftShift = draft.copy(maxEarlyLeaveMin = it) } },
                )

                Text("Staffs early leave count", style = MaterialTheme.typography.headlineSmall)
                Text("How many staff may leave early.", style = MaterialTheme.typography.bodyLarge)
                OutlinedTextField(
                    value = draft.staffsEarlyLeaveCount.toString(),
                    onValueChange = { value -> value.toIntOrNull()?.let { draftShift = draft.copy(staffsEarlyLeaveCount = it) } },
                )

                Text("Staffs required", style = MaterialTheme.typography.headlineSmall)
                Text("How many staff this shift needs.", style = MaterialTheme.typography.bodyLarge)
                OutlinedTextField(
                    value = draft.staffsRequired.toString(),
                    onValueChange = { value -> value.toIntOrNull()?.let { draftShift = draft.copy(staffsRequired = it) } },
                )

                Text("Gender", style = MaterialTheme.typography.headlineSmall)
                Text("The gender of staff this shift requires.", style = MaterialTheme.typography.bodyLarge)
                Box {
                    OutlinedButton(onClick = { genderMenu = true }) {
                        Text(draft.gender?.value ?: "Not set")
                    }
                    DropdownMenu(expanded = genderMenu, onDismissRequest = { genderMenu = false }) {
                        DropdownMenuItem(
                            text = { Text("Not set") },
                            onClick = {
                                draftShift = draft.copy(gender = null)
                                genderMenu = false
                            },
                        )
                        Gender.entries.forEach { gender ->
                            DropdownMenuItem(
                                text = { Text(gender.value) },
                                onClick = {
                                    draftShift = draft.copy(gender = gender)
                                    genderMenu = false
                                },
                            )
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
                                    ShiftPutRule(
                                        maxEarlyLeaveMin = draft.maxEarlyLeaveMin,
                                        reason = reason,
                                        staffsEarlyLeaveCount = draft.staffsEarlyLeaveCount,
                                        staffsRequired = draft.staffsRequired,
                                        status = draft.status,
                                        weight = draft.weight,
                                        durationMins = draft.durationMins,
                                        earliestStart = draft.earliestStart,
                                        endTime = draft.endTime,
                                        gender = draft.gender,
                                        idealStart = draft.idealStart,
                                        latestStart = draft.latestStart,
                                        maxLateMins = draft.maxLateMins,
                                        permissionedFrom = draft.permissionedFrom,
                                        permissionedTo = draft.permissionedTo,
                                        shiftType = draft.shiftType,
                                        startTime = draft.startTime,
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
