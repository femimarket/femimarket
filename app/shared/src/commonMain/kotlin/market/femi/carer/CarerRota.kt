package market.femi.carer

import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.AutoAwesome
import androidx.compose.material.icons.filled.CalendarMonth
import androidx.compose.material.icons.filled.EditCalendar
import androidx.compose.material.icons.filled.EditNote
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.FloatingActionButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.DialogProperties
import kotlinx.coroutines.launch
import kotlin.time.Duration.Companion.hours
import femi.app.shared.generated.resources.Res
import femi.app.shared.generated.resources.care_nav_rota
import market.femi.ActiveShowState
import market.femi.State
import market.femi.Timeline
import market.femi.TimelineData
import market.femi.care.models.CareGetRota
import market.femi.care.models.RotaCreate
import market.femi.services.LogService
import market.femi.services.createRealLogService
import org.jetbrains.compose.resources.stringResource

fun minuteOf(time: String): Int =
    time.substring(0, 2).toInt() * 60 + time.substring(3, 5).toInt()

fun clockOf(minute: Int): String =
    "${(minute / 60).toString().padStart(2, '0')}:${(minute % 60).toString().padStart(2, '0')}"

class CareRotaState(private val state: State) : ActiveShowState(load = { state.isWorking = it }) {
    private val log: LogService = createRealLogService("CareRotaState")
    var careGetRotas by mutableStateOf<List<CareGetRota>>(emptyList())
    val users by derivedStateOf { careGetRotas.map { it.user }.distinctBy { it.id } }
    val timelineDatas = mutableStateMapOf<Pair<Int, Int>, TimelineData>()
    var chosen by mutableStateOf<Pair<Int, Int>?>(null)
    var note by mutableStateOf("")
    val snackbarHostState = SnackbarHostState()

    fun getRota() {
        working(state.scope, log, ::getRota.name, requireShown = false, setWorking = { state.isWorking = it }) {
            careGetRotas = state.care.getRota()
            timelineDatas.clear()
            timelineDatas.putAll(users.flatMapIndexed { row, user ->
                listOf((row to 0) to TimelineData(id = "carer-${user.id}", endMs = 0, label = user.firstName.orEmpty())) +
                    careGetRotas.filter { it.user.id == user.id }.map { careGetRota ->
                        (row to minuteOf(careGetRota.assignedTo.startTime) * 60_000) to TimelineData(
                            id = "${user.id}-${careGetRota.shift.id}",
                            endMs = minuteOf(careGetRota.assignedTo.endTime) * 60_000,
                            label = "${careGetRota.shift.serviceUserId}",
                        )
                    }
            })
        }
    }

    fun createRota() {
        working(state.scope, log, ::createRota.name) {
            val rota = state.care.createRota(RotaCreate(note = note.trim()))
            hide()
            note = ""
            state.scope.launch { snackbarHostState.showSnackbar("Rota ${rota.id} created") }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun CarerRota(state: State) {
    LaunchedEffect(Unit) { state.careApp.careRotaState.getRota() }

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
        snackbarHost = { SnackbarHost(state.careApp.careRotaState.snackbarHostState) },
        floatingActionButton = {
            FloatingActionButton(onClick = { state.careApp.careRotaState.click() }) {
                Icon(Icons.Filled.Add, contentDescription = "New rota")
            }
        },
    ) { innerPadding ->
        Column(modifier = Modifier.fillMaxSize().padding(innerPadding)) {
            Timeline(
                cells = state.careApp.careRotaState.timelineDatas,
                length = 24.hours,
                rows = state.careApp.careRotaState.users.size,
                viewFrom = 7.hours,
                onSelect = { coord, _ -> state.careApp.careRotaState.chosen = coord },
                modifier = Modifier.fillMaxWidth().weight(1f),
            )
            state.careApp.careRotaState.chosen?.let { coord ->
                state.careApp.careRotaState.timelineDatas[coord]?.let { data ->
                    val shift = state.careApp.careRotaState.careGetRotas.firstOrNull { "${it.user.id}-${it.shift.id}" == data.id }?.shift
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
                            modifier = Modifier.pointerInput(Unit) { detectTapGestures { state.careApp.careRotaState.chosen = null } },
                        )
                    }
                }
            }
        }
    }
    if (state.careApp.careRotaState.value) {
        AlertDialog(
            onDismissRequest = { if (!state.careApp.careRotaState.isWorking) state.careApp.careRotaState.hide() },
            icon = { Icon(Icons.Filled.EditCalendar, contentDescription = null) },
            title = { Text("New rota") },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(16.dp)) {
                    Text(
                        text = "The note names this rota and records anything worth saying about it.",
                        style = MaterialTheme.typography.bodyMedium,
                    )
                    OutlinedTextField(
                        value = state.careApp.careRotaState.note,
                        onValueChange = {
                            state.careApp.careRotaState.note = it
                            state.careApp.careRotaState.err = ""
                        },
                        label = { Text("Note") },
                        placeholder = { Text("Week of 28 September") },
                        leadingIcon = { Icon(Icons.Filled.EditNote, contentDescription = null) },
                        supportingText = { Text(if (state.careApp.careRotaState.err.isNotEmpty()) "Could not create the rota." else "Required") },
                        isError = state.careApp.careRotaState.err.isNotEmpty(),
                        singleLine = true,
                        enabled = !state.careApp.careRotaState.isWorking,
                        keyboardOptions = KeyboardOptions(
                            capitalization = KeyboardCapitalization.Sentences,
                            imeAction = ImeAction.Done,
                        ),
                        keyboardActions = KeyboardActions(onDone = { if (state.careApp.careRotaState.note.isNotBlank() && !state.careApp.careRotaState.isWorking) state.careApp.careRotaState.createRota() }),
                        modifier = Modifier.fillMaxWidth(),
                    )
                }
            },
            confirmButton = {
                TextButton(enabled = state.careApp.careRotaState.note.isNotBlank() && !state.careApp.careRotaState.isWorking, onClick = { state.careApp.careRotaState.createRota() }) {
                    if (state.careApp.careRotaState.isWorking) {
                        CircularProgressIndicator(modifier = Modifier.size(18.dp), strokeWidth = 2.dp)
                    } else {
                        Text("Create")
                    }
                }
            },
            dismissButton = {
                TextButton(enabled = !state.careApp.careRotaState.isWorking, onClick = { state.careApp.careRotaState.hide() }) {
                    Text("Cancel")
                }
            },
            properties = DialogProperties(dismissOnBackPress = !state.careApp.careRotaState.isWorking, dismissOnClickOutside = !state.careApp.careRotaState.isWorking),
        )
    }
}
