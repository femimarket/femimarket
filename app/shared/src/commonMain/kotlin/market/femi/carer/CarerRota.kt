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
import market.femi.models.CareListRotaShiftRef
import market.femi.models.CareListShiftRef
import market.femi.services.CareService
import market.femi.services.LogService
import market.femi.services.UserService
import market.femi.services.createRealLogService
import org.jetbrains.compose.resources.stringResource

fun minuteOf(time: UInt): Int = (time / 60u).toInt()

fun clockOf(minute: Int): String =
    "${(minute / 60).toString().padStart(2, '0')}:${(minute % 60).toString().padStart(2, '0')}"

class CareRotaState(private val state: State) : ActiveShowState(load = { state.isWorking = it }) {
    private val log: LogService = createRealLogService("CareRotaState")
    var careGetRotas by mutableStateOf(CareListRotaShiftRef(ByteArray(0)))
    var careListShift by mutableStateOf(CareListShiftRef(ByteArray(0)))
    var rows by mutableStateOf(0)
    val timelineDatas = mutableStateMapOf<Pair<Int, Int>, TimelineData>()
    var chosen by mutableStateOf<Pair<Int, Int>?>(null)
    var note by mutableStateOf("")
    val snackbarHostState = SnackbarHostState()

    fun getRota() {
        working(state.scope, log, ::getRota.name, requireShown = false, setWorking = { state.isWorking = it }) {
            val careListRota = state.care.listRota()
            careGetRotas = state.care.listRotaShift(rotaId = careListRota.id(careListRota.size - 1).toLong(), ops = CareService.ListRotaShift.OPS_ROTA_ID_EQ)
            careListShift = state.care.listShift()
            timelineDatas.clear()
            val rowUserIds = LongArray(careGetRotas.size)
            var rowCount = 0
            for (index in 0 until careGetRotas.size) {
                val userId = careGetRotas.staffId(index)
                var row = (0 until rowCount).indexOfFirst { rowUserIds[it] == userId.toLong() }
                if (row == -1) {
                    row = rowCount
                    rowUserIds[row] = userId.toLong()
                    rowCount++
                    val userListPersonal = state.user.listPersonal(userId = userId.toLong(), ops = UserService.ListPersonal.OPS_USER_ID_EQ)
                    timelineDatas[row to 0] = TimelineData(id = "carer-$userId", endMs = 0, label = if (userListPersonal.size > 0) userListPersonal.firstName() else "")
                }
                val shift = (0 until careListShift.size).indexOfFirst { careListShift.id(it) == careGetRotas.shiftId(index) }
                timelineDatas[row to minuteOf(careGetRotas.startTime(index)) * 60_000] = TimelineData(
                    id = "$userId-${careGetRotas.shiftId(index)}",
                    endMs = minuteOf(careGetRotas.endTime(index)) * 60_000,
                    label = "${careListShift.userId(shift)}",
                )
            }
            rows = rowCount
        }
    }

    fun createRota() {
        working(state.scope, log, ::createRota.name) {
            val rota = state.care.createListRota(second3 = 0u, note = note.trim())
            hide()
            note = ""
            state.scope.launch { snackbarHostState.showSnackbar("Rota ${rota.id()} created") }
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
                rows = state.careApp.careRotaState.rows,
                viewFrom = 7.hours,
                onSelect = { coord, _ -> state.careApp.careRotaState.chosen = coord },
                modifier = Modifier.fillMaxWidth().weight(1f),
            )
            state.careApp.careRotaState.chosen?.let { coord ->
                state.careApp.careRotaState.timelineDatas[coord]?.let { data ->
                    val careGetRotas = state.careApp.careRotaState.careGetRotas
                    var staffsRequired = 0
                    for (index in 0 until careGetRotas.size) {
                        if ("${careGetRotas.staffId(index)}-${careGetRotas.shiftId(index)}" == data.id) {
                            val careListShift = state.careApp.careRotaState.careListShift
                            for (shift in 0 until careListShift.size) {
                                if (careListShift.id(shift) == careGetRotas.shiftId(index)) {
                                    staffsRequired = careListShift.staffsRequired(shift).toInt()
                                    break
                                }
                            }
                            break
                        }
                    }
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
                                    if (staffsRequired > 1) " · double-up" else "",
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
