package market.femi.carer.rota

import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.AutoAwesome
import androidx.compose.material.icons.filled.CalendarMonth
import androidx.compose.material.icons.filled.EditCalendar
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Checkbox
import androidx.compose.material3.DatePicker
import androidx.compose.material3.DatePickerDialog
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.FloatingActionButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.ListItem
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.rememberDatePickerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.DialogProperties
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.launch
import kotlinx.datetime.DateTimeUnit
import kotlinx.datetime.LocalDate
import kotlinx.datetime.TimeZone
import kotlinx.datetime.atStartOfDayIn
import kotlinx.datetime.daysUntil
import kotlinx.datetime.isoDayNumber
import kotlinx.datetime.plus
import kotlinx.datetime.toLocalDateTime
import kotlin.time.Clock
import kotlin.time.Duration.Companion.hours
import kotlin.time.Instant
import femi.app.shared.generated.resources.Res
import femi.app.shared.generated.resources.care_nav_rota
import market.femi.ActiveShowState
import market.femi.State
import market.femi.Timeline
import market.femi.TimelineData
import market.femi.models.CARE_LIST_SHIFT_STATUS_FALSE
import market.femi.models.CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE
import market.femi.models.CareListRotaRef
import market.femi.models.CareListShiftRef
import market.femi.models.CareListSlotRef
import market.femi.models.dayLabel
import market.femi.models.mealLabel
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
    var rotaId by mutableStateOf(0L)
    var localDate by mutableStateOf(Clock.System.now().toLocalDateTime(TimeZone.currentSystemDefault()).date)
    val slot by derivedStateOf { (localDate.dayOfWeek.isoDayNumber - 1) * 5 }
    var availability by mutableStateOf(0uL)
    val datePickerDialog = ActiveShowState()
    var careListRota by mutableStateOf(CareListRotaRef(ByteArray(0)))
    var careGetRotas by mutableStateOf(CareListShiftRef(ByteArray(0)))
    var careListSlot by mutableStateOf(CareListSlotRef(ByteArray(0)))
    var rows by mutableStateOf(0)
    val timelineDatas = mutableStateMapOf<Pair<Int, Int>, TimelineData>()
    var chosen by mutableStateOf<Pair<Int, Int>?>(null)
    val snackbarHostState = SnackbarHostState()

    fun getRota() {
        working(state.scope, log, ::getRota.name, requireShown = false, setWorking = { state.isWorking = it }) {
            careListRota = CareListRotaRef(ByteArray(0))
            if (rotaId == 0L) {
                val careListRotaRef = state.care.listRota()
                if (careListRotaRef.size == 0) return@working
                rotaId = careListRotaRef.id(careListRotaRef.size - 1).toLong()
            }
            careListRota = state.care.listRota(id = rotaId, ops = CareService.ListRota.OPS_ID_EQ)
            careGetRotas = state.care.listShift(rotaId = rotaId, ops = CareService.ListShift.OPS_ROTA_ID_EQ)
            careListSlot = state.care.listSlot()
            timelineDatas.clear()
            val rowUserIds = LongArray(careGetRotas.size)
            var rowCount = 0
            for (index in 0 until careGetRotas.size) {
                val shift = (0 until careListSlot.size).indexOfFirst { careListSlot.id(it) == careGetRotas.slotId(index) }
                if ((careListSlot.availability(shift) and CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE.inv()).toInt() / 5 != slot / 5) continue
                val userId = careGetRotas.staffId(index)
                var row = (0 until rowCount).indexOfFirst { rowUserIds[it] == userId.toLong() }
                if (row == -1) {
                    row = rowCount
                    rowUserIds[row] = userId.toLong()
                    rowCount++
                    val userListPersonal = state.user.listPersonal(userId = userId.toLong(), ops = UserService.ListPersonal.OPS_USER_ID_EQ)
                    timelineDatas[row to 0] = TimelineData(id = "carer-$userId", endMs = 0, label = if (userListPersonal.size > 0) userListPersonal.firstName() else "")
                }
                timelineDatas[row to minuteOf(careGetRotas.startTime(index)) * 60_000] = TimelineData(
                    id = "$userId-${careGetRotas.slotId(index)}",
                    endMs = minuteOf(careGetRotas.endTime(index)) * 60_000,
                    label = "${careListSlot.userId(shift)}",
                )
            }
            rows = rowCount
        }
    }

    private suspend fun solve() {
        careGetRotas = state.care.listShift(rotaId = rotaId, ops = CareService.ListShift.OPS_ROTA_ID_EQ)
        val careListShift = state.care.solveRota(id = rotaId, availability = availability)
        val used = BooleanArray(careGetRotas.size)
        coroutineScope {
            for (index in 0 until careListShift.size) {
                if (careListShift.id(index) != 0uL) continue
                val row = (0 until careGetRotas.size).indexOfFirst {
                    !used[it] && careGetRotas.slotId(it) == careListShift.slotId(index) && careGetRotas.status(it) == CARE_LIST_SHIFT_STATUS_FALSE
                }
                if (row == -1) {
                    launch {
                        state.care.createListShift(
                            rotaId = careListShift.rotaId(index).toLong(),
                            staffId = careListShift.staffId(index).toLong(),
                            slotId = careListShift.slotId(index).toLong(),
                            startTime = careListShift.startTime(index),
                            endTime = careListShift.endTime(index),
                            status = careListShift.status(index),
                        )
                    }
                } else {
                    used[row] = true
                    launch {
                        state.care.updateListShift(
                            id = careGetRotas.id(row).toLong(),
                            rotaId = careListShift.rotaId(index).toLong(),
                            staffId = careListShift.staffId(index).toLong(),
                            slotId = careListShift.slotId(index).toLong(),
                            startTime = careListShift.startTime(index),
                            endTime = careListShift.endTime(index),
                            status = careListShift.status(index),
                        )
                    }
                }
            }
        }
        hide()
        getRota()
    }

    fun createRota() {
        working(state.scope, log, ::createRota.name) {
            careListRota = state.care.createListRota(userId = state.userListId.id().toLong(), second3 = 0u, dayFrom280926 = 0u)
            rotaId = careListRota.id().toLong()
            timelineDatas.clear()
            rows = 0
            chosen = null
            solve()
            state.scope.launch { snackbarHostState.showSnackbar("Rota $rotaId created") }
        }
    }

    fun solveRota() {
        working(state.scope, log, ::solveRota.name) {
            solve()
        }
    }

    fun publishRota() {
        working(state.scope, log, ::publishRota.name) {
            state.care.patchListRotaDayFrom280926(id = rotaId, dayFrom280926 = LocalDate(2026, 9, 28).daysUntil(localDate).toUShort())
            hide()
            state.scope.launch { snackbarHostState.showSnackbar("Rota $rotaId published for $localDate") }
            getRota()
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun CarerRota(state: State) {
    LaunchedEffect(Unit) { state.careApp.careRotaState.getRota() }

    Scaffold(
        modifier = Modifier.fillMaxSize(),
        topBar = {
            TopAppBar(
                title = { Text(stringResource(Res.string.care_nav_rota), maxLines = 1, overflow = TextOverflow.Ellipsis) },
                subtitle = { Text("${dayLabel(state.careApp.careRotaState.slot.toUByte())} ${state.careApp.careRotaState.localDate}") },
                navigationIcon = {
                    if (state.nav.backStack.size > 1) {
                        IconButton(onClick = { state.nav.goBack() }) {
                            Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back")
                        }
                    }
                },
                actions = {
                    IconButton(onClick = { state.careApp.careRotaState.datePickerDialog.click() }) {
                        Icon(Icons.Filled.CalendarMonth, contentDescription = null)
                    }
                    IconButton(enabled = state.careApp.careRotaState.rotaId != 0L, onClick = { state.nav.openCareRotaSettings() }) {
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
            FloatingActionButton(
                onClick = {
                    state.careApp.careRotaState.availability = 0x1FuL shl state.careApp.careRotaState.slot
                    state.careApp.careRotaState.click()
                },
            ) {
                Icon(Icons.Filled.Add, contentDescription = "Solve and publish")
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
                        if ("${careGetRotas.staffId(index)}-${careGetRotas.slotId(index)}" == data.id) {
                            val careListSlot = state.careApp.careRotaState.careListSlot
                            for (shift in 0 until careListSlot.size) {
                                if (careListSlot.id(shift) == careGetRotas.slotId(index)) {
                                    staffsRequired = careListSlot.staffsRequired(shift).toInt()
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
            title = { Text("${dayLabel(state.careApp.careRotaState.slot.toUByte())} ${state.careApp.careRotaState.localDate}") },
            text = {
                Column(
                    modifier = Modifier.verticalScroll(rememberScrollState()),
                    verticalArrangement = Arrangement.spacedBy(16.dp),
                ) {
                    Text(
                        if (state.careApp.careRotaState.rotaId == 0L) {
                            "There is no rota yet. Solve from scratch makes one."
                        } else if (state.careApp.careRotaState.careListRota.size == 0) {
                            "Rota ${state.careApp.careRotaState.rotaId}."
                        } else if (state.careApp.careRotaState.careListRota.dayFrom280926().toInt() == 0) {
                            "Rota ${state.careApp.careRotaState.rotaId} is not published. Solve it, then publish it for this day."
                        } else {
                            "Rota ${state.careApp.careRotaState.rotaId} is published for ${LocalDate(2026, 9, 28).plus(state.careApp.careRotaState.careListRota.dayFrom280926().toInt(), DateTimeUnit.DAY)}. It is changed by hand only. Solve from scratch makes a new rota."
                        },
                    )
                    Column {
                        for (meal in 0 until 5) {
                            ListItem(
                                headlineContent = { Text(mealLabel((state.careApp.careRotaState.slot + meal).toUByte())) },
                                leadingContent = {
                                    Checkbox(
                                        checked = (state.careApp.careRotaState.availability and (1uL shl (state.careApp.careRotaState.slot + meal))) != 0uL,
                                        onCheckedChange = null,
                                        enabled = !state.isWorking,
                                    )
                                },
                                colors = ListItemDefaults.colors(containerColor = Color.Transparent),
                                modifier = Modifier.toggleable(
                                    value = (state.careApp.careRotaState.availability and (1uL shl (state.careApp.careRotaState.slot + meal))) != 0uL,
                                    enabled = !state.isWorking,
                                    role = Role.Checkbox,
                                    onValueChange = { state.careApp.careRotaState.availability = state.careApp.careRotaState.availability xor (1uL shl (state.careApp.careRotaState.slot + meal)) },
                                ),
                            )
                        }
                    }
                    Button(
                        enabled = state.careApp.careRotaState.availability != 0uL && !state.isWorking,
                        onClick = { state.careApp.careRotaState.createRota() },
                        modifier = Modifier.fillMaxWidth(),
                    ) {
                        Text("Solve from scratch")
                    }
                    if (state.careApp.careRotaState.careListRota.size != 0 && state.careApp.careRotaState.careListRota.dayFrom280926().toInt() == 0) {
                        OutlinedButton(
                            enabled = state.careApp.careRotaState.availability != 0uL && !state.isWorking,
                            onClick = { state.careApp.careRotaState.solveRota() },
                            modifier = Modifier.fillMaxWidth(),
                        ) {
                            Text("Solve these parts of rota ${state.careApp.careRotaState.rotaId}")
                        }
                    }
                    if (state.careApp.careRotaState.isWorking) {
                        LinearProgressIndicator(modifier = Modifier.fillMaxWidth())
                    }
                    if (state.careApp.careRotaState.err.isNotEmpty()) {
                        Text(
                            text = state.careApp.careRotaState.err,
                            color = MaterialTheme.colorScheme.error,
                        )
                    }
                }
            },
            confirmButton = {
                TextButton(
                    enabled = state.careApp.careRotaState.careListRota.size != 0 &&
                        state.careApp.careRotaState.careListRota.dayFrom280926().toInt() == 0 &&
                        LocalDate(2026, 9, 28) < state.careApp.careRotaState.localDate &&
                        !state.isWorking,
                    onClick = { state.careApp.careRotaState.publishRota() },
                ) {
                    Text("Publish")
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
    if (state.careApp.careRotaState.datePickerDialog.value) {
        val datePickerState = rememberDatePickerState(
            initialSelectedDateMillis = state.careApp.careRotaState.localDate.atStartOfDayIn(TimeZone.UTC).toEpochMilliseconds(),
        )
        DatePickerDialog(
            onDismissRequest = { state.careApp.careRotaState.datePickerDialog.hide() },
            confirmButton = {
                TextButton(
                    enabled = datePickerState.selectedDateMillis != null,
                    onClick = {
                        datePickerState.selectedDateMillis?.let { selectedDateMillis ->
                            state.careApp.careRotaState.localDate = Instant.fromEpochMilliseconds(selectedDateMillis).toLocalDateTime(TimeZone.UTC).date
                            state.careApp.careRotaState.datePickerDialog.hide()
                            state.careApp.careRotaState.getRota()
                        }
                    },
                ) {
                    Text("OK")
                }
            },
            dismissButton = {
                TextButton(onClick = { state.careApp.careRotaState.datePickerDialog.hide() }) {
                    Text("Cancel")
                }
            },
        ) {
            DatePicker(
                state = datePickerState,
                title = {
                    Text(
                        text = "Which date do you want to see?",
                        modifier = Modifier.padding(start = 24.dp, end = 12.dp, top = 16.dp),
                    )
                },
            )
        }
    }
}
