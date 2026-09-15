package market.femi.carer.users

import androidx.compose.foundation.background
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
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
import androidx.compose.ui.draw.clip
import androidx.compose.ui.input.pointer.PointerEventType
import androidx.compose.ui.input.pointer.isSecondaryPressed
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.window.core.layout.WindowSizeClass
import kotlinx.coroutines.launch
import market.femi.CareUserServiceUserShiftRoute
import market.femi.State
import market.femi.care.models.Availability
import market.femi.care.models.Shift
import market.femi.care.models.ShiftPutRule
import market.femi.care.models.Status
import market.femi.user.models.User

@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class, ExperimentalLayoutApi::class)
@Composable
fun CareUserServiceUserAvailability(state: State, id: String) {
    var serviceUser by remember { mutableStateOf<User?>(null) }
    var shifts by remember { mutableStateOf(emptyList<Shift>()) }
    var draftShifts by remember { mutableStateOf(emptyList<Shift>()) }
    var reason by remember { mutableStateOf("") }
    var reasonDialog by remember { mutableStateOf(false) }
    var slotMenu by remember { mutableStateOf<Availability?>(null) }
    LaunchedEffect(id) {
        serviceUser = state.care.getUser(id)
        shifts = state.care.listServiceUserShifts(id)
        draftShifts = shifts
    }
    Scaffold(
        topBar = {
            TopAppBar(
                title = { serviceUser?.let { Text("${listOfNotNull(it.firstName, it.lastName).joinToString(" ")}'s Availability - CareUserServiceUserAvailability.kt", maxLines = 1, overflow = TextOverflow.Ellipsis) } },
                navigationIcon = {
                    IconButton(onClick = { state.nav.goBack() }) {
                        Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back")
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
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Text(
                text = "Service User's Shift Pattern",
                style = MaterialTheme.typography.headlineMedium,
            )
            Text(
                text = "Each block is a shift. Long tap to edit shift rules. Toggle to allocate slot. An allocated slot is a shift the rota must cover every week. Nothing is saved until you tick, and every change needs a reason.",
                style = MaterialTheme.typography.bodyLarge,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
            Surface(
                modifier = Modifier.fillMaxWidth(),
                shape = RoundedCornerShape(12.dp),
                color = MaterialTheme.colorScheme.surfaceContainerLow,
            ) {
                Column(
                    modifier = Modifier.padding(14.dp),
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    BoxWithConstraints {
                    val compact = maxWidth < 600.dp
                    FlowRow(
                        modifier = if (compact) Modifier.horizontalScroll(rememberScrollState()) else Modifier.fillMaxWidth(),
                        verticalArrangement = Arrangement.spacedBy(6.dp),
                        itemVerticalAlignment = Alignment.Bottom,
                        maxItemsInEachRow = 8,
                    ) {
                        draftShifts.forEachIndexed { index, shift ->
                            if (index % 7 == 0) {
                                Text(
                                    text = timeOfDay(shift.availability.value),
                                    style = MaterialTheme.typography.bodyMedium,
                                    modifier = Modifier.width(74.dp).height(36.dp).wrapContentHeight(Alignment.CenterVertically),
                                )
                            }
                            Column(
                                modifier = if (compact) Modifier.width(72.dp) else Modifier.weight(1f),
                                horizontalAlignment = Alignment.CenterHorizontally,
                                verticalArrangement = Arrangement.spacedBy(6.dp),
                            ) {
                                if (index < 7) {
                                    Text(dayOfWeek(shift.availability.value), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                                }
                                Box(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .padding(2.dp)
                                        .height(32.dp)
                                        .clip(RoundedCornerShape(6.dp))
                                        .background(
                                            when (shift.status) {
                                                Status.Blueprint -> MaterialTheme.colorScheme.primary
                                                else -> MaterialTheme.colorScheme.surfaceContainerHighest
                                            }
                                        )
                                        .combinedClickable(
                                            onClick = {
                                                draftShifts = draftShifts.map { draft ->
                                                    when (draft.availability) {
                                                        shift.availability -> draft.copy(
                                                            status = when (draft.status) {
                                                                Status.Blueprint -> Status.Draft
                                                                else -> Status.Blueprint
                                                            },
                                                        )
                                                        else -> draft
                                                    }
                                                }
                                            },
                                            onLongClick = { slotMenu = shift.availability },
                                        )
                                        .pointerInput(shift.availability) {
                                            awaitPointerEventScope {
                                                while (true) {
                                                    val event = awaitPointerEvent()
                                                    if (event.type == PointerEventType.Press && event.buttons.isSecondaryPressed) {
                                                        slotMenu = shift.availability
                                                    }
                                                }
                                            }
                                        },
                                ) {
                                    DropdownMenu(
                                        expanded = slotMenu == shift.availability,
                                        onDismissRequest = { slotMenu = null },
                                    ) {
                                        DropdownMenuItem(
                                            text = { Text("Rules") },
                                            onClick = {
                                                slotMenu = null
                                                state.nav.backStack.add(CareUserServiceUserShiftRoute(shift.id))
                                            },
                                        )
                                        DropdownMenuItem(
                                            text = { Text("Apply every other ${timeOfDay(shift.availability.value).lowercase()}") },
                                            onClick = {
                                                slotMenu = null
                                                val sameTimeShifts = draftShifts.filter { timeOfDay(it.availability.value) == timeOfDay(shift.availability.value) } - shift
                                                draftShifts = draftShifts.map { draft ->
                                                    when (draft) {
                                                        in sameTimeShifts -> draft.copy(
                                                            durationMins = shift.durationMins,
                                                            earliestStart = shift.earliestStart,
                                                            endTime = shift.endTime,
                                                            gender = shift.gender,
                                                            idealStart = shift.idealStart,
                                                            latestStart = shift.latestStart,
                                                            maxEarlyLeaveMin = shift.maxEarlyLeaveMin,
                                                            maxLateMins = shift.maxLateMins,
                                                            permissionedFrom = shift.permissionedFrom,
                                                            permissionedTo = shift.permissionedTo,
                                                            shiftType = shift.shiftType,
                                                            staffsEarlyLeaveCount = shift.staffsEarlyLeaveCount,
                                                            staffsRequired = shift.staffsRequired,
                                                            startTime = shift.startTime,
                                                            weight = shift.weight,
                                                        )
                                                        else -> draft
                                                    }
                                                }
                                            },
                                        )
                                    }
                                }
                            }
                        }
                    }
                    }
                }
            }
            Button(
                onClick = { reasonDialog = true },
                enabled = draftShifts != shifts,
            ) {
                Text("Save")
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
                            val changed = shifts.zip(draftShifts).filter { (a,b) ->
                                a !== b
                            }.map { it.second }
                            changed.forEach {
                                state.care.updateShiftRule(
                                    it.id,
                                    ShiftPutRule(
                                        maxEarlyLeaveMin = it.maxEarlyLeaveMin,
                                        reason = reason,
                                        staffsEarlyLeaveCount = it.staffsEarlyLeaveCount,
                                        staffsRequired = it.staffsRequired,
                                        status = it.status,
                                        weight = it.weight,
                                        durationMins = it.durationMins,
                                        earliestStart = it.earliestStart,
                                        gender = it.gender,
                                        idealStart = it.idealStart,
                                        latestStart = it.latestStart,
                                        maxLateMins = it.maxLateMins,
                                        permissionedFrom = it.permissionedFrom,
                                        permissionedTo = it.permissionedTo,
                                        shiftType = it.shiftType,
                                    ),
                                )
                            }
                            shifts = state.care.listServiceUserShifts(id)
                            draftShifts = shifts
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

private fun dayOfWeek(availability: String) = when {
    availability.startsWith("Monday") -> "Mon"
    availability.startsWith("Tuesday") -> "Tue"
    availability.startsWith("Wednesday") -> "Wed"
    availability.startsWith("Thursday") -> "Thu"
    availability.startsWith("Friday") -> "Fri"
    availability.startsWith("Saturday") -> "Sat"
    availability.startsWith("Sunday") -> "Sun"
    else -> error(availability)
}

private fun timeOfDay(availability: String) = when {
    availability.endsWith("Morning") -> "Morning"
    availability.endsWith("Lunch") -> "Lunch"
    availability.endsWith("Tea") -> "Tea"
    availability.endsWith("Evening") -> "Evening"
    availability.endsWith("Night") -> "Night"
    else -> error(availability)
}
