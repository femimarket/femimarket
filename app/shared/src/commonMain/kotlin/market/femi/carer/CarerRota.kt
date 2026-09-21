package market.femi.carer

import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.AutoAwesome
import androidx.compose.material.icons.filled.CalendarMonth
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FloatingActionButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import kotlin.time.Duration.Companion.hours
import femi.app.shared.generated.resources.Res
import femi.app.shared.generated.resources.care_nav_rota
import market.femi.State
import market.femi.Timeline
import market.femi.TimelineData
import market.femi.care.models.ShiftGetRota
import org.jetbrains.compose.resources.stringResource

fun minuteOf(time: String): Int =
    time.substring(0, 2).toInt() * 60 + time.substring(3, 5).toInt()

fun clockOf(minute: Int): String =
    "${(minute / 60).toString().padStart(2, '0')}:${(minute % 60).toString().padStart(2, '0')}"

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun CarerRota(state: State) {
    var chosen by remember { mutableStateOf<Pair<Int, Int>?>(null) }
    var name by remember { mutableStateOf("") }
    var nameDialog by remember { mutableStateOf(false) }
    var shifts by remember { mutableStateOf<List<ShiftGetRota>>(emptyList()) }
    LaunchedEffect(Unit) { shifts = state.care.rota() }
    val carers = remember(shifts) { shifts.flatMap { it.staffs }.distinctBy { it.id } }
    val cells = remember(shifts) {
        val map = mutableStateMapOf<Pair<Int, Int>, TimelineData>()
        carers.forEachIndexed { row, carer ->
            map[row to 0] = TimelineData(id = "carer-${carer.id}", endMs = 0, label = carer.firstName.orEmpty())
            shifts.filter { shift -> shift.staffs.any { it.id == carer.id } }.forEach { shift ->
                val startMs = minuteOf(shift.startTime!!) * 60_000
                map[row to startMs] = TimelineData(
                    id = "${carer.id}-${shift.id}",
                    endMs = minuteOf(shift.endTime!!) * 60_000,
                    label = "${shift.serviceUser.firstName.orEmpty()} ${shift.serviceUser.lastName.orEmpty()}".trim(),
                )
            }
        }
        map
    }
    val byId = remember(shifts) {
        shifts.flatMap { shift -> shift.staffs.map { staff -> "${staff.id}-${shift.id}" to shift } }.toMap()
    }

    Scaffold(
        modifier = Modifier.fillMaxSize(),
        topBar = {
            TopAppBar(
                title = { Text(stringResource(Res.string.care_nav_rota), maxLines = 1, overflow = TextOverflow.Ellipsis) },
                navigationIcon = {
                    if (state.nav.backStack.size > 1) {
                        IconButton(onClick = { state.nav.goBack() }) {
                            Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back")
                        }
                    }
                },
                actions = {
                    IconButton(onClick = {}) {
                        Icon(Icons.Filled.CalendarMonth, contentDescription = null)
                    }
                    IconButton(onClick = {}) {
                        Icon(Icons.Filled.AutoAwesome, contentDescription = null)
                    }
                },
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = MaterialTheme.colorScheme.primaryContainer,
                    titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
                ),
            )
        },
        floatingActionButton = {
            FloatingActionButton(onClick = { nameDialog = true }) {
                Icon(Icons.Filled.Add, contentDescription = null)
            }
        },
    ) { innerPadding ->
        Column(modifier = Modifier.fillMaxSize().padding(innerPadding)) {
            Timeline(
                cells = cells,
                length = 24.hours,
                rows = carers.size,
                viewFrom = 7.hours,
                onSelect = { coord, _ -> chosen = coord },
                modifier = Modifier.fillMaxWidth().weight(1f),
            )
            chosen?.let { coord ->
                cells[coord]?.let { data ->
                    val shift = byId[data.id]
                    val startMinute = coord.second / 60_000
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(16.dp),
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Column {
                            Text(data.label, style = MaterialTheme.typography.titleMedium)
                            Text(
                                text = "${clockOf(startMinute)}–${clockOf(data.endMs / 60_000)}" +
                                    if ((shift?.staffsRequired ?: 0) > 1) " · double-up" else "",
                                style = MaterialTheme.typography.bodyMedium.copy(fontFamily = FontFamily.Monospace),
                            )
                        }
                        Text(
                            text = "close",
                            style = MaterialTheme.typography.labelLarge,
                            modifier = Modifier.pointerInput(Unit) { detectTapGestures { chosen = null } },
                        )
                    }
                }
            }
        }
    }
    if (nameDialog) {
        AlertDialog(
            onDismissRequest = { nameDialog = false },
            title = { Text("Name") },
            text = {
                OutlinedTextField(
                    value = name,
                    onValueChange = { name = it },
                    label = { Text("Name") },
                )
            },
            confirmButton = {
                TextButton(enabled = name.isNotBlank(), onClick = { nameDialog = false }) {
                    Text("OK")
                }
            },
            dismissButton = {
                TextButton(onClick = { nameDialog = false }) {
                    Text("Cancel")
                }
            },
        )
    }
}
