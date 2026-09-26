package market.femi.carer.users.serviceUserShiftWizard

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material3.Button
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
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
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.window.core.layout.WindowSizeClass
import kotlinx.coroutines.launch
import market.femi.State
import market.femi.WhatStaffsEarlyLeaveCountRoute
import market.femi.models.CARE_LIST_SHIFT_RULE_UNSET
import market.femi.models.CareListShiftRef
import market.femi.models.dayLabel
import market.femi.models.mealLabel

@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun WhatMaxEarlyLeaveMin(state: State, id: Long, slot: Int) {
    var shift by remember { mutableStateOf(CareListShiftRef(ByteArray(0))) }
    var index by remember { mutableIntStateOf(0) }
    var answer by remember { mutableStateOf("") }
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
            answer = rows.maxEarlyLeaveMin(at).toString()
        } catch (e: Exception) {
            error = e.toString()
        }
    }
    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text("${dayLabel(slot.toUByte())} ${mealLabel(slot.toUByte())} - WhatMaxEarlyLeaveMin.kt", maxLines = 1, overflow = TextOverflow.Ellipsis) },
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
                    text = "How early may a carer leave?",
                    style = MaterialTheme.typography.headlineMedium,
                )
                Text(
                    text = "Maximum minutes staff can leave shift early",
                    style = MaterialTheme.typography.bodyLarge,
                )
            }
            if (shift.size > 0) {
                OutlinedTextField(
                    value = answer,
                    onValueChange = { answer = it.filter { character -> character.isDigit() } },
                    label = { Text("minutes") },
                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Number),
                    modifier = Modifier.fillMaxWidth(),
                )
                Button(
                    onClick = {
                        state.scope.launch {
                            working = true
                            error = null
                            try {
                                state.care.updateShiftRule(
                                    id = shift.id(index).toLong(),
                                    status = if ((shift.availability(index) and (1uL shl slot)) != 0uL) 1u else 0u,
                                    shiftType = shift.shiftType(index),
                                    earliestStart = shift.earliestStart(index),
                                    latestStart = shift.latestStart(index),
                                    idealStart = shift.idealStart(index),
                                    permissionedFrom = shift.permissionedFrom(index),
                                    permissionedTo = shift.permissionedTo(index),
                                    durationMins = shift.durationMins(index),
                                    maxLateMins = shift.maxLateMins(index),
                                    weight = shift.weight(index),
                                    maxEarlyLeaveMin = answer.toUByteOrNull() ?: CARE_LIST_SHIFT_RULE_UNSET,
                                    staffsEarlyLeaveCount = shift.staffsEarlyLeaveCount(index),
                                    gender = shift.gender(index),
                                    staffsRequired = shift.staffsRequired(index),
                                )
                                state.nav.navigateTo(WhatStaffsEarlyLeaveCountRoute(id, slot))
                            } catch (e: Exception) {
                                error = e.toString()
                            } finally {
                                working = false
                            }
                        }
                    },
                    enabled = shift.size > 0 && !working && answer.toIntOrNull() != null,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text("Next")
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
