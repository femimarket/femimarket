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
import market.femi.models.dayLabel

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
                            val rows = state.care.listServiceUserShift(id)
                            for (meal in 0 until 5) {
                                var from = 0
                                var into = 0
                                for (row in 0 until rows.size) {
                                    if (rows.availability(row).toInt() == slot - 5 + meal) from = row
                                    if (rows.availability(row).toInt() == slot + meal) into = row
                                }
                                state.care.updateShiftRule(
                                    id = rows.id(into).toLong(),
                                    status = rows.status(from),
                                    shiftType = rows.shiftType(from),
                                    earliestStart = rows.earliestStart(from),
                                    latestStart = rows.latestStart(from),
                                    idealStart = rows.idealStart(from),
                                    permissionedFrom = rows.permissionedFrom(from),
                                    permissionedTo = rows.permissionedTo(from),
                                    durationMins = rows.durationMins(from),
                                    maxLateMins = rows.maxLateMins(from),
                                    weight = rows.weight(from),
                                    maxEarlyLeaveMin = rows.maxEarlyLeaveMin(from),
                                    staffsEarlyLeaveCount = rows.staffsEarlyLeaveCount(from),
                                    gender = rows.gender(from),
                                    staffsRequired = rows.staffsRequired(from),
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
