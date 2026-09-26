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
import market.femi.models.CARE_LIST_SHIFT_STATUS_FALSE
import market.femi.models.CARE_LIST_SHIFT_STATUS_TRUE
import market.femi.models.dayLabel
import market.femi.services.CareService

@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun IsCareNeededThisDay(state: State, id: Long, slot: Int) {
    var loaded by remember { mutableStateOf(false) }
    var needed by remember { mutableStateOf(false) }
    var working by remember { mutableStateOf(false) }
    var error by remember { mutableStateOf<String?>(null) }
    LaunchedEffect(id, slot) {
        if (state.user.user.size == 0) return@LaunchedEffect
        try {
            val rows = state.care.listShift(userId = id, ops = CareService.ListShift.OPS_USER_ID_EQ)
            var any = false
            for (row in 0 until rows.size) {
                if (rows.availability(row).toInt() / 5 == slot / 5 && rows.status(row) == CARE_LIST_SHIFT_STATUS_TRUE) any = true
            }
            needed = any
            loaded = true
        } catch (e: Exception) {
            error = e.toString()
        }
    }
    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text("${dayLabel(slot.toUByte())} - IsCareNeededThisDay.kt", maxLines = 1, overflow = TextOverflow.Ellipsis) },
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
                    text = "Does this person need care on ${dayLabel(slot.toUByte())}s?",
                    style = MaterialTheme.typography.headlineMedium,
                )
                Text(
                    text = "Answering no leaves ${dayLabel(slot.toUByte())}s with no visits at all, and the rota will not send anyone.",
                    style = MaterialTheme.typography.bodyLarge,
                )
                if (loaded) {
                    Text(
                        text = "Saved answer: ${if (needed) "Yes" else "No"}",
                        style = MaterialTheme.typography.bodyLarge,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                }
                SingleChoiceSegmentedButtonRow(Modifier.fillMaxWidth()) {
                SegmentedButton(
                    selected = loaded && needed,
                    shape = SegmentedButtonDefaults.itemShape(index = 0, count = 2),
                    label = { Text("Yes") },
                    enabled = !working,
                    onClick = { state.nav.navigateTo(IsCareNeededThisTimeRoute(id, slot)) },
                )
                SegmentedButton(
                    selected = loaded && !needed,
                    shape = SegmentedButtonDefaults.itemShape(index = 1, count = 2),
                    label = { Text("No") },
                    enabled = !working,
                onClick = {
                    state.scope.launch {
                        working = true
                        error = null
                        try {
                            val rows = state.care.listShift(userId = id, ops = CareService.ListShift.OPS_USER_ID_EQ)
                            for (meal in 0 until 5) {
                                var at = 0
                                for (row in 0 until rows.size) {
                                    if (rows.availability(row).toInt() == slot + meal) {
                                        at = row
                                        break
                                    }
                                }
                                state.care.updateShiftRule(
                                    id = rows.id(at).toLong(),
                                    status = CARE_LIST_SHIFT_STATUS_FALSE,
                                    shiftType = rows.shiftType(at),
                                    earliestStart = rows.earliestStart(at),
                                    latestStart = rows.latestStart(at),
                                    idealStart = rows.idealStart(at),
                                    permissionedFrom = rows.permissionedFrom(at),
                                    permissionedTo = rows.permissionedTo(at),
                                    durationMins = rows.durationMins(at),
                                    maxLateMins = rows.maxLateMins(at),
                                    weight = rows.weight(at),
                                    maxEarlyLeaveMin = rows.maxEarlyLeaveMin(at),
                                    staffsEarlyLeaveCount = rows.staffsEarlyLeaveCount(at),
                                    gender = rows.gender(at),
                                    staffsRequired = rows.staffsRequired(at),
                                )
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
