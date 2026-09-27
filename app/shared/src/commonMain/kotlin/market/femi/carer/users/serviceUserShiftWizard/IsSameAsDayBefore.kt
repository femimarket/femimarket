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
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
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
import market.femi.CareUserServiceUserAvailabilityRoute
import market.femi.IsCareNeededThisDayRoute
import market.femi.IsSameAsDayBeforeRoute
import market.femi.State
import market.femi.models.CARE_LIST_SHIFT_MASK_AVAILABILITY_NOT_AVAILABLE
import market.femi.models.dayLabel
import market.femi.services.CareService

@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun IsSameAsDayBefore(state: State, id: Long, slot: Int) {
    var working by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text("${dayLabel(slot.toUByte())} - IsSameAsDayBefore.kt", maxLines = 1, overflow = TextOverflow.Ellipsis) },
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
                    text = "Are ${dayLabel(slot.toUByte())}s the same as ${dayLabel((slot - 5).toUByte())}s?",
                    style = MaterialTheme.typography.headlineMedium,
                )
                Text(
                    text = "Answering yes gives ${dayLabel(slot.toUByte())}s the same five visits, with the same rules, as ${dayLabel((slot - 5).toUByte())}s.",
                    style = MaterialTheme.typography.bodyLarge,
                )
                Button(
                onClick = {
                    state.scope.launch {
                        working = true
                        error = null
                        try {
                            val rows = state.care.listShift(userId = id, ops = CareService.ListShift.OPS_USER_ID_EQ)
                            for (meal in 0 until 5) {
                                var from = 0
                                var into = 0
                                for (row in 0 until rows.size) {
                                    if ((rows.availability(row) and CARE_LIST_SHIFT_MASK_AVAILABILITY_NOT_AVAILABLE.inv()).toInt() == slot - 5 + meal) from = row
                                    if ((rows.availability(row) and CARE_LIST_SHIFT_MASK_AVAILABILITY_NOT_AVAILABLE.inv()).toInt() == slot + meal) into = row
                                }
                                state.care.patchListShiftAvailability(id = rows.id(into).toLong(), availability = (slot + meal).toUByte() or (rows.availability(from) and CARE_LIST_SHIFT_MASK_AVAILABILITY_NOT_AVAILABLE))
                                state.care.patchListShiftShiftType(id = rows.id(into).toLong(), shiftType = rows.shiftType(from))
                                state.care.patchListShiftEarliestStart(id = rows.id(into).toLong(), earliestStart = rows.earliestStart(from))
                                state.care.patchListShiftLatestStart(id = rows.id(into).toLong(), latestStart = rows.latestStart(from))
                                state.care.patchListShiftIdealStart(id = rows.id(into).toLong(), idealStart = rows.idealStart(from))
                                state.care.patchListShiftPermissionedFrom(id = rows.id(into).toLong(), permissionedFrom = rows.permissionedFrom(from))
                                state.care.patchListShiftPermissionedTo(id = rows.id(into).toLong(), permissionedTo = rows.permissionedTo(from))
                                state.care.patchListShiftDurationMins(id = rows.id(into).toLong(), durationMins = rows.durationMins(from))
                                state.care.patchListShiftMaxLateMins(id = rows.id(into).toLong(), maxLateMins = rows.maxLateMins(from))
                                state.care.patchListShiftWeight(id = rows.id(into).toLong(), weight = rows.weight(from))
                                state.care.patchListShiftMaxEarlyLeaveMin(id = rows.id(into).toLong(), maxEarlyLeaveMin = rows.maxEarlyLeaveMin(from))
                                state.care.patchListShiftStaffsEarlyLeaveCount(id = rows.id(into).toLong(), staffsEarlyLeaveCount = rows.staffsEarlyLeaveCount(from))
                                state.care.patchListShiftGender(id = rows.id(into).toLong(), gender = rows.gender(from))
                                state.care.patchListShiftStaffsRequired(id = rows.id(into).toLong(), staffsRequired = rows.staffsRequired(from))
                            }
                            state.nav.navigateTo(
                                if (slot / 5 < 6) IsSameAsDayBeforeRoute(id, slot + 5)
                                else CareUserServiceUserAvailabilityRoute(id)
                            )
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
                Text("Yes, the same as ${dayLabel((slot - 5).toUByte())}")
            }
                OutlinedButton(
                    onClick = { state.nav.navigateTo(IsCareNeededThisDayRoute(id, slot)) },
                    enabled = !working,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text("No")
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
