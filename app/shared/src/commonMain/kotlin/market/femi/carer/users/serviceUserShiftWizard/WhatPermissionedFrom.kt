package market.femi.carer.users.serviceUserShiftWizard

import androidx.compose.foundation.layout.Arrangement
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
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TimePicker
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.rememberTimePickerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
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
import market.femi.WhatPermissionedToRoute
import market.femi.models.CARE_LIST_SHIFT_TIME_UNSET
import market.femi.models.CareListShiftRef
import market.femi.models.dayLabel
import market.femi.models.mealLabel

@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun WhatPermissionedFrom(state: State, id: Long, slot: Int) {
    var shift by remember { mutableStateOf(CareListShiftRef(ByteArray(0))) }
    var index by remember { mutableIntStateOf(0) }
    var answer by remember { mutableStateOf(CARE_LIST_SHIFT_TIME_UNSET) }
    var working by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    LaunchedEffect(id, slot) {
        if (state.user.user.size == 0) return@LaunchedEffect
        try {
            val rows = state.care.listServiceUserShift(id)
            var at = 0
            for (row in 0 until rows.size) {
                if (rows.availabilityHas(row, slot)) {
                    at = row
                    break
                }
            }
            shift = rows
            index = at
            answer = rows.permissionedFrom(at)
        } catch (e: Exception) {
            error = e.toString()
        }
    }
    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text("${dayLabel(slot.toUByte())} ${mealLabel(slot.toUByte())} - WhatPermissionedFrom.kt", maxLines = 1, overflow = TextOverflow.Ellipsis) },
                subtitle = { Text("Shift rules wizard") },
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
            verticalArrangement = Arrangement.spacedBy(24.dp),
        ) {
            if (state.user.user.size == 0) {
                Text(
                    text = "You are not logged in",
                    style = MaterialTheme.typography.headlineMedium,
                )
            } else {
                Text(
                    text = "What is the earliest this visit can be moved to?",
                    style = MaterialTheme.typography.headlineMedium,
                )
                Text(
                    text = "Moving the shift earlier than its earliest start requires notifying the service user. This is the earliest it can be moved to at all.",
                    style = MaterialTheme.typography.bodyLarge,
                )
            }
            if (shift.size > 0) {
                val picker = rememberTimePickerState(
                    initialHour = (answer?.toInt() ?: 0) / 3600,
                    initialMinute = ((answer?.toInt() ?: 0) % 3600) / 60,
                    is24Hour = true,
                )
                TimePicker(state = picker)
                Button(
                    onClick = {
                        state.scope.launch {
                            working = true
                            error = null
                            try {
                                answer = (picker.hour * 60 + picker.minute).toUShort()
                                state.care.updateShiftRule(
                                    id = shift.id(index).toLong(),
                                    availability = shift.availability(index),
                                    shiftType = shift.shiftType(index),
                                    earliestStart = shift.earliestStart(index),
                                    latestStart = shift.latestStart(index),
                                    idealStart = shift.idealStart(index),
                                    permissionedFrom = answer,
                                    permissionedTo = shift.permissionedTo(index),
                                    durationMins = shift.durationMins(index),
                                    maxLateMins = shift.maxLateMins(index),
                                    weight = shift.weight(index),
                                    maxEarlyLeaveMin = shift.maxEarlyLeaveMin(index),
                                    staffsEarlyLeaveCount = shift.staffsEarlyLeaveCount(index),
                                    gender = shift.gender(index),
                                    staffsRequired = shift.staffsRequired(index),
                                )
                                state.nav.navigateTo(WhatPermissionedToRoute(id, slot))
                            } catch (e: Exception) {
                                error = e.toString()
                            } finally {
                                working = false
                            }
                        }
                    },
                    enabled = shift.size > 0 && !working,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text("Next")
                }
                OutlinedButton(
                    onClick = {
                        state.scope.launch {
                            working = true
                            error = null
                            try {
                                answer = CARE_LIST_SHIFT_TIME_UNSET
                                state.care.updateShiftRule(
                                    id = shift.id(index).toLong(),
                                    availability = shift.availability(index),
                                    shiftType = shift.shiftType(index),
                                    earliestStart = shift.earliestStart(index),
                                    latestStart = shift.latestStart(index),
                                    idealStart = shift.idealStart(index),
                                    permissionedFrom = answer,
                                    permissionedTo = shift.permissionedTo(index),
                                    durationMins = shift.durationMins(index),
                                    maxLateMins = shift.maxLateMins(index),
                                    weight = shift.weight(index),
                                    maxEarlyLeaveMin = shift.maxEarlyLeaveMin(index),
                                    staffsEarlyLeaveCount = shift.staffsEarlyLeaveCount(index),
                                    gender = shift.gender(index),
                                    staffsRequired = shift.staffsRequired(index),
                                )
                                state.nav.navigateTo(WhatPermissionedToRoute(id, slot))
                            } catch (e: Exception) {
                                error = e.toString()
                            } finally {
                                working = false
                            }
                        }
                    },
                    enabled = !working,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text("No earliest")
                }
            }
            error?.let {
                Text(
                    text = it,
                    color = MaterialTheme.colorScheme.error,
                )
            }
        }
    }
}
