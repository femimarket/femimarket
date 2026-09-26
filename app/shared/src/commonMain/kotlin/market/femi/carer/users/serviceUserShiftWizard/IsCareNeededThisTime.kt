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
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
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
import market.femi.CareUserServiceUserAvailabilityRoute
import market.femi.IsCareNeededThisTimeRoute
import market.femi.IsSameAsDayBeforeRoute
import market.femi.State
import market.femi.WhatShiftTypeRoute
import market.femi.models.CARE_LIST_SHIFT_STATUS_FALSE
import market.femi.models.CARE_LIST_SHIFT_STATUS_TRUE
import market.femi.models.CareListShiftRef
import market.femi.models.dayLabel
import market.femi.models.mealLabel
import market.femi.services.CareService

@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun IsCareNeededThisTime(state: State, id: Long, slot: Int) {
    var shift by remember { mutableStateOf(CareListShiftRef(ByteArray(0))) }
    var index by remember { mutableIntStateOf(0) }
    var working by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    LaunchedEffect(id, slot) {
        if (state.user.user.size == 0) return@LaunchedEffect
        try {
            val rows = state.care.listShift(userId = id, ops = CareService.ListShift.OPS_USER_ID_EQ)
            var at = 0
            for (row in 0 until rows.size) {
                if (rows.availability(row).toInt() == slot) {
                    at = row
                    break
                }
            }
            shift = rows
            index = at
        } catch (e: Exception) {
            error = e.toString()
        }
    }
    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text("${dayLabel(slot.toUByte())} ${mealLabel(slot.toUByte())} - IsCareNeededThisTime.kt", maxLines = 1, overflow = TextOverflow.Ellipsis) },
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
                    text = "Does this person need a ${mealLabel(slot.toUByte())} visit on ${dayLabel(slot.toUByte())}s?",
                    style = MaterialTheme.typography.headlineMedium,
                )
                Text(
                    text = "Answering yes ticks this slot, and the next fourteen questions set the rules the rota has to honour when it fills it.",
                    style = MaterialTheme.typography.bodyLarge,
                )
                if (shift.size > 0) {
                    Text(
                        text = "Saved answer: ${if (shift.status(index) == CARE_LIST_SHIFT_STATUS_TRUE) "Yes" else "No"}",
                        style = MaterialTheme.typography.bodyLarge,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
            }
            if (shift.size > 0) {
                SingleChoiceSegmentedButtonRow(Modifier.fillMaxWidth()) {
                    SegmentedButton(
                        selected = shift.status(index) == CARE_LIST_SHIFT_STATUS_TRUE,
                        shape = SegmentedButtonDefaults.itemShape(index = 0, count = 2),
                        label = { Text("Yes") },
                        enabled = !working,
                        onClick = {
                        state.scope.launch {
                            working = true
                            error = null
                            try {
                                state.care.updateShiftRule(
                                    id = shift.id(index).toLong(),
                                    status = CARE_LIST_SHIFT_STATUS_TRUE,
                                    shiftType = shift.shiftType(index),
                                    earliestStart = shift.earliestStart(index),
                                    latestStart = shift.latestStart(index),
                                    idealStart = shift.idealStart(index),
                                    permissionedFrom = shift.permissionedFrom(index),
                                    permissionedTo = shift.permissionedTo(index),
                                    durationMins = shift.durationMins(index),
                                    maxLateMins = shift.maxLateMins(index),
                                    weight = shift.weight(index),
                                    maxEarlyLeaveMin = shift.maxEarlyLeaveMin(index),
                                    staffsEarlyLeaveCount = shift.staffsEarlyLeaveCount(index),
                                    gender = shift.gender(index),
                                    staffsRequired = shift.staffsRequired(index),
                                )
                                state.nav.navigateTo(WhatShiftTypeRoute(id, slot))
                            } catch (e: Exception) {
                                error = e.toString()
                            } finally {
                                working = false
                            }
                        }
                        },
                    )
                    SegmentedButton(
                        selected = shift.status(index) == CARE_LIST_SHIFT_STATUS_FALSE,
                        shape = SegmentedButtonDefaults.itemShape(index = 1, count = 2),
                        label = { Text("No") },
                        enabled = !working,
                        onClick = {
                        state.scope.launch {
                            working = true
                            error = null
                            try {
                                state.care.updateShiftRule(
                                    id = shift.id(index).toLong(),
                                    status = CARE_LIST_SHIFT_STATUS_FALSE,
                                    shiftType = shift.shiftType(index),
                                    earliestStart = shift.earliestStart(index),
                                    latestStart = shift.latestStart(index),
                                    idealStart = shift.idealStart(index),
                                    permissionedFrom = shift.permissionedFrom(index),
                                    permissionedTo = shift.permissionedTo(index),
                                    durationMins = shift.durationMins(index),
                                    maxLateMins = shift.maxLateMins(index),
                                    weight = shift.weight(index),
                                    maxEarlyLeaveMin = shift.maxEarlyLeaveMin(index),
                                    staffsEarlyLeaveCount = shift.staffsEarlyLeaveCount(index),
                                    gender = shift.gender(index),
                                    staffsRequired = shift.staffsRequired(index),
                                )
                                state.nav.navigateTo(
                                    if (slot % 5 < 4) IsCareNeededThisTimeRoute(id, slot + 1)
                                    else if (slot / 5 < 6) IsSameAsDayBeforeRoute(id, slot + 1)
                                    else CareUserServiceUserAvailabilityRoute(id)
                                )
                            } catch (e: Exception) {
                                error = e.toString()
                            } finally {
                                working = false
                            }
                        }
                        },
                    )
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
