//package market.femi.carer.rota
//
//import market.femi.NAMESPACE_CARE
//import androidx.compose.material3.DropdownMenu
//import androidx.compose.material3.DropdownMenuItem
//import androidx.compose.foundation.gestures.detectTapGestures
//import androidx.compose.foundation.layout.Arrangement
//import androidx.compose.foundation.layout.Column
//import androidx.compose.foundation.layout.Row
//import androidx.compose.foundation.layout.fillMaxSize
//import androidx.compose.foundation.layout.fillMaxWidth
//import androidx.compose.foundation.layout.padding
//import androidx.compose.foundation.rememberScrollState
//import androidx.compose.foundation.verticalScroll
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.ArrowBack
//import androidx.compose.material.icons.automirrored.filled.Chat
//import androidx.compose.material.icons.automirrored.filled.Send
//import androidx.compose.material.icons.filled.AutoAwesome
//import androidx.compose.material.icons.filled.CalendarMonth
//import androidx.compose.material.icons.filled.Close
//import androidx.compose.material3.Badge
//import androidx.compose.material3.DatePicker
//import androidx.compose.material3.DatePickerDialog
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
//import androidx.compose.material3.FloatingActionButton
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.LinearProgressIndicator
//import androidx.compose.material3.LocalMinimumInteractiveComponentSize
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.OutlinedTextField
//import androidx.compose.material3.Scaffold
//import androidx.compose.material3.SnackbarHost
//import androidx.compose.material3.SnackbarHostState
//import androidx.compose.material3.SuggestionChip
//import androidx.compose.material3.Text
//import androidx.compose.material3.TextButton
//import androidx.compose.material3.TopAppBar
//import androidx.compose.material3.TopAppBarDefaults
//import androidx.compose.material3.rememberDatePickerState
//import androidx.compose.runtime.Composable
//import androidx.compose.runtime.CompositionLocalProvider
//import androidx.compose.runtime.LaunchedEffect
//import androidx.compose.runtime.remember
//import androidx.compose.material3.AlertDialog
//import market.femi.services.UserService
//import androidx.compose.runtime.derivedStateOf
//import androidx.compose.runtime.getValue
//import androidx.compose.runtime.mutableStateMapOf
//import androidx.compose.runtime.mutableStateOf
//import androidx.compose.runtime.setValue
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.input.pointer.pointerInput
//import androidx.compose.ui.text.font.FontFamily
//import androidx.compose.ui.text.font.FontWeight
//import androidx.compose.ui.text.style.TextOverflow
//import androidx.compose.ui.unit.Dp
//import androidx.compose.ui.unit.dp
//import androidx.compose.ui.window.Dialog
//import androidx.compose.ui.window.DialogProperties
//import kotlinx.coroutines.launch
//import kotlinx.datetime.DateTimeUnit
//import kotlinx.datetime.LocalDate
//import kotlinx.datetime.TimeZone
//import kotlinx.datetime.atStartOfDayIn
//import kotlinx.datetime.daysUntil
//import kotlinx.datetime.isoDayNumber
//import kotlinx.datetime.plus
//import kotlinx.datetime.toLocalDateTime
//import kotlin.time.Clock
//import kotlin.time.Duration.Companion.hours
//import kotlin.time.Instant
//import femi.app.shared.generated.resources.Res
//import femi.app.shared.generated.resources.care_nav_rota
//import market.femi.ActiveShowState
//import market.femi.State
//import market.femi.Timeline
//import market.femi.TimelineData
//import market.femi.models.CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE
//import market.femi.models.CareListRotaRef
//import market.femi.models.CareListShiftRef
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_CLOCK_IN
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_CLOCK_OUT
//import market.femi.models.CareListSlotRef
//import market.femi.models.UserListMetaRef
//import market.femi.models.UserListPersonalRef
//import market.femi.models.availabilityLabel
//import market.femi.models.USER_LIST_ID_USER_TYPE_MANAGEMENT
//import market.femi.models.USER_LIST_META_TRANSPORT_PUBLIC
//import market.femi.models.dayLabel
//import market.femi.services.CareService
//import market.femi.services.LoggerService
//import market.femi.services.createRealLoggerService
//import org.jetbrains.compose.resources.stringResource
//
//fun minuteOf(time: UInt): Int = (time / 60u).toInt()
//
//fun clockOf(minute: Int): String =
//    "${(minute / 60).toString().padStart(2, '0')}:${(minute % 60).toString().padStart(2, '0')}"
//
//class CareRotaState(private val state: State) : ActiveShowState(load = { state.isWorking = it }) {
//    private val logger: LoggerService = createRealLoggerService("CareRotaState")
//    var rotaId by mutableStateOf(0L)
//    var localDate by mutableStateOf(Clock.System.now().toLocalDateTime(TimeZone.currentSystemDefault()).date)
//    val slot by derivedStateOf { (localDate.dayOfWeek.isoDayNumber - 1) * 5 }
//    val datePickerDialog = ActiveShowState()
//    var careListRota by mutableStateOf(CareListRotaRef(ByteArray(0)))
//    var careGetRotas by mutableStateOf(CareListShiftRef(ByteArray(0)))
//    var careListSlot by mutableStateOf(CareListSlotRef(ByteArray(0)))
//    var userListPersonal by mutableStateOf(UserListPersonalRef(ByteArray(0)))
//    var userListMeta by mutableStateOf(UserListMetaRef(ByteArray(0)))
//    var rows by mutableStateOf(0)
//    val timelineDatas = mutableStateMapOf<Pair<Int, Int>, TimelineData>()
//    var chosen by mutableStateOf<Pair<Int, Int>?>(null)
//    val snackbarHostState = SnackbarHostState()
//    var prompt by mutableStateOf("")
//    var conversation by mutableStateOf("")
//    var careAiRotaAssetId by mutableStateOf(0L)
//    var careAiRota by mutableStateOf(ByteArray(0))
//    val careAiRotaText by derivedStateOf { if (careAiRota.isEmpty()) "" else careAiRota.decodeToString(0, careAiRota.indexOf(0)) }
//    val careAiRotaFrom by derivedStateOf { (careAiRota.indexOf(0) / 64 + 1) * 64 }
//    val careAiRotaChanges by derivedStateOf { (0 until (careAiRota.size - careAiRotaFrom) / 64).count { careAiRotaChanged(it) } }
//
//    fun careAiRotaChanged(index: Int): Boolean {
//        val careListShift = CareListShiftRef(careAiRota)
//        val stored = (0 until careGetRotas.size).indexOfFirst { careGetRotas.id(it) == careListShift.id(index, careAiRotaFrom) }
//        return stored == -1 ||
//            careGetRotas.staffId(stored) != careListShift.staffId(index, careAiRotaFrom) ||
//            careGetRotas.startTime(stored) != careListShift.startTime(index, careAiRotaFrom) ||
//            careGetRotas.endTime(stored) != careListShift.endTime(index, careAiRotaFrom)
//    }
//
//    fun open() {
//        prompt = ""
//        conversation = ""
//        careAiRotaAssetId = 0L
//        careAiRota = ByteArray(0)
//        click()
//    }
//
//    fun askAiRota() {
//        working(state.scope, logger, ::askAiRota.name) {
//            val text = if (conversation.isEmpty()) "Manager: $prompt" else "$conversation\nManager: $prompt"
//            if (careAiRotaAssetId == 0L) {
//                careAiRotaAssetId = state.assetService.createListFile(namespace = NAMESPACE_CARE, bytes = text.encodeToByteArray()).id().toLong()
//            } else {
//                state.assetService.updateListFile(namespace = NAMESPACE_CARE, id = careAiRotaAssetId, bytes = text.encodeToByteArray())
//            }
//            careAiRota = state.care.aiRota(namespace = NAMESPACE_CARE, assetId = careAiRotaAssetId, rotaId = rotaId, availability = slot.toUByte())
//            conversation = "$text\nAssistant: $careAiRotaText"
//            prompt = ""
//        }
//    }
//
//    fun saveAiRota() {
//        working(state.scope, logger, ::saveAiRota.name) {
//            val careListShift = CareListShiftRef(careAiRota)
//            for (index in 0 until (careAiRota.size - careAiRotaFrom) / 64) {
//                if (careListShift.id(index, careAiRotaFrom) == 0uL) {
//                    state.care.createListShift(
//                        namespace = NAMESPACE_CARE,
//                        rotaId = rotaId,
//                        staffId = careListShift.staffId(index, careAiRotaFrom).toLong(),
//                        slotId = careListShift.slotId(index, careAiRotaFrom).toLong(),
//                        startTime = careListShift.startTime(index, careAiRotaFrom),
//                        endTime = careListShift.endTime(index, careAiRotaFrom),
//                        status = careListShift.status(index, careAiRotaFrom),
//                        clockIn = careListShift.clockIn(index, careAiRotaFrom),
//                        clockOut = careListShift.clockOut(index, careAiRotaFrom),
//                        rating = careListShift.rating(index, careAiRotaFrom),
//                    )
//                } else if (careAiRotaChanged(index)) {
//                    state.care.updateListShift(
//                        namespace = NAMESPACE_CARE,
//                        id = careListShift.id(index, careAiRotaFrom).toLong(),
//                        rotaId = rotaId,
//                        staffId = careListShift.staffId(index, careAiRotaFrom).toLong(),
//                        slotId = careListShift.slotId(index, careAiRotaFrom).toLong(),
//                        startTime = careListShift.startTime(index, careAiRotaFrom),
//                        endTime = careListShift.endTime(index, careAiRotaFrom),
//                        status = careListShift.status(index, careAiRotaFrom),
//                        clockIn = careListShift.clockIn(index, careAiRotaFrom),
//                        clockOut = careListShift.clockOut(index, careAiRotaFrom),
//                        rating = careListShift.rating(index, careAiRotaFrom),
//                    )
//                }
//            }
//            state.scope.launch { snackbarHostState.showSnackbar("Rota $rotaId saved") }
//            getRota()
//        }
//    }
//
//    fun selectDay(day: LocalDate) {
//        working(state.scope, logger, ::selectDay.name, requireShown = false, setWorking = { state.isWorking = it }) {
//            localDate = day
//            val careListRotaRef = state.care.listRota(namespace = NAMESPACE_CARE)
//            val published = (0 until careListRotaRef.size).lastOrNull { careListRotaRef.timestamp(it).toLong() / 86_400_000 == day.toEpochDays().toLong() }
//            if (published == null) {
//                timelineDatas.clear()
//                return@working
//            }
//            rotaId = careListRotaRef.id(published).toLong()
//            getRota()
//        }
//    }
//
//    fun getRota() {
//        working(state.scope, logger, ::getRota.name, requireShown = false, setWorking = { state.isWorking = it }) {
//            careListRota = CareListRotaRef(ByteArray(0))
//            careAiRota = ByteArray(0)
//            if (rotaId == 0L) {
//                val careListRotaRef = state.care.listRota(namespace = NAMESPACE_CARE)
//                if (careListRotaRef.size == 0) return@working
//                rotaId = careListRotaRef.id(careListRotaRef.size - 1).toLong()
//            }
//            careListRota = state.care.listRota(namespace = NAMESPACE_CARE, id = rotaId, ops = CareService.ListRota.OPS_ID_EQ)
//            careGetRotas = state.care.listShift(namespace = NAMESPACE_CARE, rotaId = rotaId, ops = CareService.ListShift.OPS_ROTA_ID_EQ)
//            careListSlot = state.care.listSlot(namespace = NAMESPACE_CARE)
//            userListPersonal = state.user.listPersonal(namespace = NAMESPACE_CARE)
//            userListMeta = state.user.listMeta(namespace = NAMESPACE_CARE)
//            timelineDatas.clear()
//            val rowUserIds = LongArray(careGetRotas.size)
//            var rowCount = 0
//            for (index in 0 until careGetRotas.size) {
//                val shift = (0 until careListSlot.size).indexOfFirst { careListSlot.id(it) == careGetRotas.slotId(index) }
//                if ((careListSlot.availability(shift) and CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE.inv()).toInt() / 5 != slot / 5) continue
//                val userId = careGetRotas.staffId(index)
//                var row = (0 until rowCount).indexOfFirst { rowUserIds[it] == userId.toLong() }
//                if (row == -1) {
//                    row = rowCount
//                    rowUserIds[row] = userId.toLong()
//                    rowCount++
//                    val carer = (0 until userListPersonal.size).indexOfFirst { userListPersonal.userId(it) == userId }
//                    timelineDatas[row to 0] = TimelineData(id = "carer-$userId", endMs = 0, label = if (carer == -1) "" else userListPersonal.firstName(carer))
//                }
//                timelineDatas[row to minuteOf(careGetRotas.startTime(index)) * 60_000] = TimelineData(
//                    id = "$userId-${careGetRotas.slotId(index)}",
//                    endMs = minuteOf(careGetRotas.endTime(index)) * 60_000,
//                    label = "",
//                )
//            }
//            rows = rowCount
//        }
//    }
//}
//
//@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
//@Composable
//fun CarerRota(state: State) {
//    var notLoggedIn by remember { mutableStateOf(false) }
//    LaunchedEffect(Unit) {
//        if (state.userListId.size == 0 && state.kv.password.isNotEmpty()) state.userListId = state.user.listId(namespace = NAMESPACE_CARE, password = state.kv.password, ops = UserService.ListId.OPS_PASSWORD_EQ)
//        notLoggedIn = state.userListId.size == 0
//    }
//    if (notLoggedIn) {
//        AlertDialog(
//            onDismissRequest = {},
//            title = { Text("You are not logged in") },
//            text = { Text("Log in to open this page.") },
//            confirmButton = { TextButton(onClick = { notLoggedIn = false; /* state.nav.openCare() */ }) { Text("OK") } },
//        )
//    }
//    if (state.userListId.size == 0) return
//    LaunchedEffect(Unit) { state.careApp.careRotaState.getRota() }
//
//    Scaffold(
//        modifier = Modifier.fillMaxSize(),
//        topBar = {
//            TopAppBar(
//                title = { Text(stringResource(Res.string.care_nav_rota), maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                subtitle = { Text("${dayLabel(state.careApp.careRotaState.slot.toUByte())} ${state.careApp.careRotaState.localDate}") },
//                navigationIcon = {
//                    if (state.nav.backStack.size > 1) {
//                        IconButton(onClick = { state.nav.goBack() }) {
//                            Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back")
//                        }
//                    }
//                },
//                actions = {
//                    IconButton(onClick = { state.careApp.careRotaState.datePickerDialog.click() }) {
//                        Icon(Icons.Filled.CalendarMonth, contentDescription = null)
//                    }
//                    if (state.userListId.size > 0 && state.userListId.userType() == USER_LIST_ID_USER_TYPE_MANAGEMENT) {
//                        IconButton(onClick = { /* state.nav.openCareAccount() */ }) {
//                            Icon(Icons.Filled.AutoAwesome, contentDescription = null)
//                        }
//                    }
//                },
//                colors = TopAppBarDefaults.topAppBarColors(
//                    containerColor = MaterialTheme.colorScheme.primaryContainer,
//                    titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
//                ),
//            )
//        },
//        snackbarHost = { SnackbarHost(state.careApp.careRotaState.snackbarHostState) },
//        floatingActionButton = {
//            FloatingActionButton(
//                onClick = { /* state.nav.openCareChatPost(0, "", 0u) */ },
//            ) {
//                Icon(Icons.AutoMirrored.Filled.Chat, contentDescription = "Chat")
//            }
//        },
//    ) { innerPadding ->
//        Column(modifier = Modifier.fillMaxSize().padding(innerPadding)) {
//            Timeline(
//                cells = state.careApp.careRotaState.timelineDatas,
//                length = 24.hours,
//                rows = state.careApp.careRotaState.rows,
//                viewFrom = 7.hours,
//                onSelect = { coord, _ -> state.careApp.careRotaState.chosen = coord },
//                modifier = Modifier.fillMaxWidth().weight(1f),
//                click = { coord, data ->
//                    val careRotaState = state.careApp.careRotaState
//                    val careGetRotas = careRotaState.careGetRotas
//                    val index = (0 until careGetRotas.size).indexOfFirst { "${careGetRotas.staffId(it)}-${careGetRotas.slotId(it)}" == data.id }
//                    DropdownMenu(expanded = careRotaState.chosen == coord && index != -1, onDismissRequest = { careRotaState.chosen = null }) {
//                        for ((label, graphLinkType) in listOf("Clock in" to GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_CLOCK_IN, "Clock out" to GRAPH_LIST_LINK_LINK_TYPE_USER_TYPE_CLOCK_OUT)) {
//                            DropdownMenuItem(
//                                text = { Text(label) },
//                                onClick = {
//                                    careRotaState.chosen = null
//                                    val careListSlot = careRotaState.careListSlot
//                                    val userListPersonal = careRotaState.userListPersonal
//                                    val slot = (0 until careListSlot.size).indexOfFirst { careListSlot.id(it) == careGetRotas.slotId(index) }
//                                    if (slot == -1) error("the shift's slot ${careGetRotas.slotId(index)} is not loaded")
//                                    val client = careListSlot.userId(slot)
//                                    val person = (0 until userListPersonal.size).indexOfFirst { userListPersonal.userId(it) == client }
//                                    if (person == -1) error("service user $client has no personal record")
//                                    val visit = careListSlot.availabilityLabel(slot).replace(Regex("([a-z])([A-Z])"), "$1 $2")
//                                    // state.nav.openCareChatPost(careGetRotas.id(index).toLong(), "$label $client - $visit ${userListPersonal.firstName(person)}", graphLinkType)
//                                },
//                            )
//                        }
//                    }
//                },
//                topLeft = { _, data ->
//                    val careGetRotas = state.careApp.careRotaState.careGetRotas
//                    val careListSlot = state.careApp.careRotaState.careListSlot
//                    val userListPersonal = state.careApp.careRotaState.userListPersonal
//                    val index = (0 until careGetRotas.size).indexOfFirst { "${careGetRotas.staffId(it)}-${careGetRotas.slotId(it)}" == data.id }
//                    val shift = if (index == -1) -1 else (0 until careListSlot.size).indexOfFirst { careListSlot.id(it) == careGetRotas.slotId(index) }
//                    val serviceUser = if (shift == -1) -1 else (0 until userListPersonal.size).indexOfFirst { userListPersonal.userId(it) == careListSlot.userId(shift) }
//                    Text(
//                        text = if (serviceUser == -1) "" else userListPersonal.firstName(serviceUser),
//                        style = MaterialTheme.typography.labelMedium.copy(fontWeight = FontWeight.SemiBold),
//                        color = MaterialTheme.colorScheme.onTertiaryContainer,
//                        maxLines = 1,
//                        overflow = TextOverflow.Ellipsis,
//                    )
//                },
//                topRight = { _, data ->
//                    val careGetRotas = state.careApp.careRotaState.careGetRotas
//                    val careListSlot = state.careApp.careRotaState.careListSlot
//                    val index = (0 until careGetRotas.size).indexOfFirst { "${careGetRotas.staffId(it)}-${careGetRotas.slotId(it)}" == data.id }
//                    val shift = if (index == -1) -1 else (0 until careListSlot.size).indexOfFirst { careListSlot.id(it) == careGetRotas.slotId(index) }
//                    val late = if (shift == -1) 0 else minuteOf(careGetRotas.startTime(index)) - (minuteOf(careGetRotas.endTime(index)) - careListSlot.durationMins(shift).toInt())
//                    if (late > 0) {
//                        Badge(containerColor = MaterialTheme.colorScheme.error, contentColor = MaterialTheme.colorScheme.onError) {
//                            Text(text = "+${late}m", fontFamily = FontFamily.Monospace)
//                        }
//                    }
//                },
//                bottomLeft = { coord, data ->
//                    val careGetRotas = state.careApp.careRotaState.careGetRotas
//                    val userListPersonal = state.careApp.careRotaState.userListPersonal
//                    val index = (0 until careGetRotas.size).indexOfFirst { "${careGetRotas.staffId(it)}-${careGetRotas.slotId(it)}" == data.id }
//                    val partner = if (index == -1) -1 else (0 until careGetRotas.size).indexOfFirst { careGetRotas.slotId(it) == careGetRotas.slotId(index) && careGetRotas.staffId(it) != careGetRotas.staffId(index) }
//                    val partnerName = if (partner == -1) -1 else (0 until userListPersonal.size).indexOfFirst { userListPersonal.userId(it) == careGetRotas.staffId(partner) }
//                    Column {
//                        Text(
//                            text = "${clockOf(coord.second / 60_000)}–${clockOf(data.endMs / 60_000)}",
//                            style = MaterialTheme.typography.labelSmall.copy(fontFamily = FontFamily.Monospace),
//                            color = MaterialTheme.colorScheme.onTertiaryContainer,
//                            maxLines = 1,
//                        )
//                        if (partnerName != -1) {
//                            CompositionLocalProvider(LocalMinimumInteractiveComponentSize provides Dp.Unspecified) {
//                                SuggestionChip(
//                                    onClick = {},
//                                    label = { Text(text = userListPersonal.firstName(partnerName), maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                                )
//                            }
//                        }
//                    }
//                },
//                bottomRight = { _, data ->
//                    val careGetRotas = state.careApp.careRotaState.careGetRotas
//                    val userListMeta = state.careApp.careRotaState.userListMeta
//                    val index = (0 until careGetRotas.size).indexOfFirst { "${careGetRotas.staffId(it)}-${careGetRotas.slotId(it)}" == data.id }
//                    val partner = if (index == -1) -1 else (0 until careGetRotas.size).indexOfFirst { careGetRotas.slotId(it) == careGetRotas.slotId(index) && careGetRotas.staffId(it) != careGetRotas.staffId(index) }
//                    val meta = if (index == -1) -1 else (0 until userListMeta.size).indexOfFirst { userListMeta.userId(it) == careGetRotas.staffId(index) }
//                    val partnerMeta = if (partner == -1) -1 else (0 until userListMeta.size).indexOfFirst { userListMeta.userId(it) == careGetRotas.staffId(partner) }
//                    if (meta != -1 && partnerMeta != -1 && userListMeta.transport(meta) == USER_LIST_META_TRANSPORT_PUBLIC && userListMeta.transport(partnerMeta) != USER_LIST_META_TRANSPORT_PUBLIC) {
//                        Badge(containerColor = MaterialTheme.colorScheme.tertiary, contentColor = MaterialTheme.colorScheme.onTertiary) {
//                            Text(text = "lift")
//                        }
//                    }
//                },
//            )
//            state.careApp.careRotaState.chosen?.let { coord ->
//                state.careApp.careRotaState.timelineDatas[coord]?.let { data ->
//                    val careGetRotas = state.careApp.careRotaState.careGetRotas
//                    val userListPersonal = state.careApp.careRotaState.userListPersonal
//                    var staffsRequired = 0
//                    var serviceUserName = ""
//                    for (index in 0 until careGetRotas.size) {
//                        if ("${careGetRotas.staffId(index)}-${careGetRotas.slotId(index)}" == data.id) {
//                            val careListSlot = state.careApp.careRotaState.careListSlot
//                            for (shift in 0 until careListSlot.size) {
//                                if (careListSlot.id(shift) == careGetRotas.slotId(index)) {
//                                    staffsRequired = careListSlot.staffsRequired(shift).toInt()
//                                    val serviceUser = (0 until userListPersonal.size).indexOfFirst { userListPersonal.userId(it) == careListSlot.userId(shift) }
//                                    if (serviceUser != -1) serviceUserName = userListPersonal.firstName(serviceUser)
//                                    break
//                                }
//                            }
//                            break
//                        }
//                    }
//                    val startMinute = coord.second / 60_000
//                    Row(
//                        modifier = Modifier
//                            .fillMaxWidth()
//                            .padding(16.dp),
//                        horizontalArrangement = Arrangement.SpaceBetween,
//                    ) {
//                        Column {
//                            Text(serviceUserName, style = MaterialTheme.typography.titleMedium)
//                            Text(
//                                text = "${clockOf(startMinute)}–${clockOf(data.endMs / 60_000)}" +
//                                    if (staffsRequired > 1) " · double-up" else "",
//                                style = MaterialTheme.typography.bodyMedium.copy(fontFamily = FontFamily.Monospace),
//                            )
//                        }
//                        Text(
//                            text = "close",
//                            style = MaterialTheme.typography.labelLarge,
//                            modifier = Modifier.pointerInput(Unit) { detectTapGestures { state.careApp.careRotaState.chosen = null } },
//                        )
//                    }
//                }
//            }
//        }
//    }
//    if (state.careApp.careRotaState.value) {
//        val scrollState = rememberScrollState()
//        LaunchedEffect(scrollState.maxValue) {
//            scrollState.animateScrollTo(scrollState.maxValue)
//        }
//        Dialog(
//            onDismissRequest = { if (!state.careApp.careRotaState.isWorking) state.careApp.careRotaState.hide() },
//            properties = DialogProperties(usePlatformDefaultWidth = false),
//        ) {
//            Scaffold(
//                topBar = {
//                    TopAppBar(
//                        title = { Text("${dayLabel(state.careApp.careRotaState.slot.toUByte())} ${state.careApp.careRotaState.localDate}") },
//                        navigationIcon = {
//                            IconButton(enabled = !state.careApp.careRotaState.isWorking, onClick = { state.careApp.careRotaState.hide() }) {
//                                Icon(Icons.Filled.Close, contentDescription = "Close")
//                            }
//                        },
//                    )
//                },
//                snackbarHost = { SnackbarHost(state.careApp.careRotaState.snackbarHostState) },
//            ) { innerPadding ->
//                Column(
//                    modifier = Modifier.fillMaxSize().padding(innerPadding).padding(start = 24.dp, end = 24.dp, bottom = 24.dp),
//                    verticalArrangement = Arrangement.spacedBy(16.dp),
//                ) {
//                    Text(
//                        if (state.careApp.careRotaState.rotaId == 0L) {
//                            "There is no rota yet."
//                        } else if (state.careApp.careRotaState.careListRota.size == 0) {
//                            "Rota ${state.careApp.careRotaState.rotaId}."
//                        } else if (state.careApp.careRotaState.careListRota.timestamp() == 0uL) {
//                            "Rota ${state.careApp.careRotaState.rotaId} is not published."
//                        } else {
//                            "Rota ${state.careApp.careRotaState.rotaId} is published for ${Instant.fromEpochMilliseconds(state.careApp.careRotaState.careListRota.timestamp().toLong()).toLocalDateTime(TimeZone.UTC).date}. It is changed by hand only."
//                        },
//                    )
//                    Text(
//                        text = state.careApp.careRotaState.conversation,
//                        modifier = Modifier.weight(1f).fillMaxWidth().verticalScroll(scrollState),
//                    )
//                    if (state.careApp.careRotaState.careAiRotaChanges != 0) {
//                        Row(modifier = Modifier.fillMaxWidth()) {
//                            Text(
//                                text = "${state.careApp.careRotaState.careAiRotaChanges} shifts would change. Save puts them in the rota.",
//                                modifier = Modifier.weight(1f),
//                            )
//                            TextButton(enabled = !state.careApp.careRotaState.isWorking, onClick = { state.careApp.careRotaState.careAiRota = ByteArray(0) }) {
//                                Text("Discard")
//                            }
//                            TextButton(enabled = !state.careApp.careRotaState.isWorking, onClick = { state.careApp.careRotaState.saveAiRota() }) {
//                                Text("Save")
//                            }
//                        }
//                    }
//                    if (state.careApp.careRotaState.isWorking) {
//                        LinearProgressIndicator(modifier = Modifier.fillMaxWidth())
//                    }
//                    if (state.careApp.careRotaState.err.isNotEmpty()) {
//                        Text(
//                            text = state.careApp.careRotaState.err,
//                            color = MaterialTheme.colorScheme.error,
//                        )
//                    }
//                    OutlinedTextField(
//                        value = state.careApp.careRotaState.prompt,
//                        onValueChange = { state.careApp.careRotaState.prompt = it },
//                        label = { Text("Ask about this day, or ask for a change") },
//                        enabled = state.careApp.careRotaState.careListRota.size != 0 && state.careApp.careRotaState.careAiRotaChanges == 0 && !state.careApp.careRotaState.isWorking,
//                        trailingIcon = {
//                            IconButton(
//                                enabled = state.careApp.careRotaState.prompt.isNotBlank() && state.careApp.careRotaState.careListRota.size != 0 && state.careApp.careRotaState.careAiRotaChanges == 0 && !state.careApp.careRotaState.isWorking,
//                                onClick = { state.careApp.careRotaState.askAiRota() },
//                            ) {
//                                Icon(Icons.AutoMirrored.Filled.Send, contentDescription = "Ask")
//                            }
//                        },
//                        modifier = Modifier.fillMaxWidth(),
//                    )
//                }
//            }
//        }
//    }
//    if (state.careApp.careRotaState.datePickerDialog.value) {
//        val datePickerState = rememberDatePickerState(
//            initialSelectedDateMillis = state.careApp.careRotaState.localDate.atStartOfDayIn(TimeZone.UTC).toEpochMilliseconds(),
//        )
//        DatePickerDialog(
//            onDismissRequest = { state.careApp.careRotaState.datePickerDialog.hide() },
//            confirmButton = {
//                TextButton(
//                    enabled = datePickerState.selectedDateMillis != null,
//                    onClick = {
//                        datePickerState.selectedDateMillis?.let { selectedDateMillis ->
//                            state.careApp.careRotaState.datePickerDialog.hide()
//                            state.careApp.careRotaState.selectDay(Instant.fromEpochMilliseconds(selectedDateMillis).toLocalDateTime(TimeZone.UTC).date)
//                        }
//                    },
//                ) {
//                    Text("OK")
//                }
//            },
//            dismissButton = {
//                TextButton(onClick = { state.careApp.careRotaState.datePickerDialog.hide() }) {
//                    Text("Cancel")
//                }
//            },
//        ) {
//            DatePicker(
//                state = datePickerState,
//                title = {
//                    Text(
//                        text = "Which date do you want to see?",
//                        modifier = Modifier.padding(start = 24.dp, end = 12.dp, top = 16.dp),
//                    )
//                },
//            )
//        }
//    }
//}
//