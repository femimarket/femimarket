//package market.femi.carer.rota
//
//import market.femi.NAMESPACE_CARE
//import androidx.compose.foundation.clickable
//import androidx.compose.foundation.layout.Arrangement
//import androidx.compose.foundation.layout.Column
//import androidx.compose.foundation.layout.fillMaxSize
//import androidx.compose.foundation.layout.fillMaxWidth
//import androidx.compose.foundation.layout.padding
//import androidx.compose.foundation.layout.widthIn
//import androidx.compose.foundation.layout.wrapContentWidth
//import androidx.compose.foundation.rememberScrollState
//import androidx.compose.foundation.shape.RoundedCornerShape
//import androidx.compose.foundation.verticalScroll
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.ArrowBack
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.ListItem
//import androidx.compose.material3.ListItemDefaults
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.RadioButton
//import androidx.compose.material3.Scaffold
//import androidx.compose.material3.Text
//import androidx.compose.material3.TopAppBar
//import androidx.compose.material3.TopAppBarDefaults
//import androidx.compose.runtime.Composable
//import androidx.compose.runtime.LaunchedEffect
//import androidx.compose.runtime.getValue
//import androidx.compose.runtime.mutableStateOf
//import androidx.compose.runtime.setValue
//import androidx.compose.ui.Alignment
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.draw.clip
//import androidx.compose.ui.text.style.TextOverflow
//import androidx.compose.ui.unit.dp
//import androidx.window.core.layout.WindowSizeClass
//import kotlinx.coroutines.coroutineScope
//import kotlinx.coroutines.launch
//import kotlinx.datetime.DateTimeUnit
//import kotlinx.datetime.LocalDate
//import kotlinx.datetime.plus
//import kotlinx.datetime.TimeZone
//import kotlinx.datetime.toLocalDateTime
//import kotlin.time.Instant
//import market.femi.ActiveShowState
//import market.femi.State
//import market.femi.models.CareListRotaRef
//import market.femi.models.dayLabel
//import market.femi.services.CareService
//import market.femi.services.LoggerService
//import market.femi.services.createRealLoggerService
//
//class CareRotaSettingsState(private val state: State) : ActiveShowState(load = { state.isWorking = it }) {
//    private val logger: LoggerService = createRealLoggerService("CareRotaSettingsState")
//    var careListRota by mutableStateOf(CareListRotaRef(ByteArray(0)))
//    var shifts by mutableStateOf(IntArray(0))
//    var staffs by mutableStateOf(IntArray(0))
//
//    fun listRota() {
//        working(state.scope, logger, ::listRota.name, requireShown = false, setWorking = { state.isWorking = it }) {
//            val careListRotaRef = state.care.listRota(namespace = NAMESPACE_CARE)
//            val shiftCounts = IntArray(careListRotaRef.size)
//            val staffCounts = IntArray(careListRotaRef.size)
//            coroutineScope {
//                for (index in 0 until careListRotaRef.size) {
//                    launch {
//                        val careListShift = state.care.listShift(namespace = NAMESPACE_CARE, rotaId = careListRotaRef.id(index).toLong(), ops = CareService.ListShift.OPS_ROTA_ID_EQ)
//                        shiftCounts[index] = careListShift.size
//                        staffCounts[index] = (0 until careListShift.size).count { row ->
//                            (0 until row).indexOfFirst { careListShift.staffId(it) == careListShift.staffId(row) } == -1
//                        }
//                    }
//                }
//            }
//            shifts = shiftCounts
//            staffs = staffCounts
//            careListRota = careListRotaRef
//        }
//    }
//}
//
//@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
//@Composable
//fun CareRotaSettings(state: State) {
//    LaunchedEffect(Unit) { state.careApp.careRotaSettingsState.listRota() }
//
//    Scaffold(
//        topBar = {
//            TopAppBar(
//                title = { Text("${dayLabel(state.careApp.careRotaState.slot.toUByte())} ${state.careApp.careRotaState.localDate} - CareRotaSettings.kt", maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                subtitle = { Text("Rota settings") },
//                navigationIcon = {
//                    IconButton(onClick = { state.nav.goBack() }) {
//                        Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back")
//                    }
//                },
//                colors = TopAppBarDefaults.topAppBarColors(
//                    containerColor = MaterialTheme.colorScheme.primaryContainer,
//                    titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
//                ),
//            )
//        },
//    ) { padding ->
//        Column(modifier = Modifier.fillMaxSize().padding(padding)) {
//            Column(
//                modifier = Modifier
//                    .fillMaxSize()
//                    .verticalScroll(rememberScrollState())
//                    .wrapContentWidth(Alignment.CenterHorizontally)
//                    .widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)
//                    .fillMaxWidth()
//                    .padding(24.dp),
//                verticalArrangement = Arrangement.spacedBy(24.dp),
//            ) {
//                Text(
//                    text = "Rotas",
//                    style = MaterialTheme.typography.headlineMedium,
//                )
//                Text(
//                    text = "Every rota the solver has made. Tap a rota to see it on the rota screen.",
//                    style = MaterialTheme.typography.bodyLarge,
//                )
//                if (state.careApp.careRotaSettingsState.err.isNotEmpty()) {
//                    Text(
//                        text = state.careApp.careRotaSettingsState.err,
//                        color = MaterialTheme.colorScheme.error,
//                    )
//                }
//                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
//                    for (index in 0 until state.careApp.careRotaSettingsState.careListRota.size) {
//                        ListItem(
//                            overlineContent = { Text("Rota ${state.careApp.careRotaSettingsState.careListRota.id(index)}") },
//                            headlineContent = {
//                                val timestamp = state.careApp.careRotaSettingsState.careListRota.timestamp(index)
//                                Text(if (timestamp == 0uL) "Not published" else "Published ${Instant.fromEpochMilliseconds(timestamp.toLong()).toLocalDateTime(TimeZone.UTC).date}")
//                            },
//                            supportingContent = {
//                                Text("Shifts ${state.careApp.careRotaSettingsState.shifts[index]}, carers ${state.careApp.careRotaSettingsState.staffs[index]}")
//                            },
//                            leadingContent = {
//                                RadioButton(
//                                    selected = state.careApp.careRotaSettingsState.careListRota.id(index).toLong() == state.careApp.careRotaState.rotaId,
//                                    onClick = null,
//                                )
//                            },
//                            colors = ListItemDefaults.colors(containerColor = MaterialTheme.colorScheme.surfaceContainerLow),
//                            tonalElevation = 1.dp,
//                            modifier = Modifier
//                                .clip(RoundedCornerShape(10.dp))
//                                .clickable {
//                                    state.careApp.careRotaState.rotaId = state.careApp.careRotaSettingsState.careListRota.id(index).toLong()
//                                    state.nav.goBack()
//                                },
//                        )
//                    }
//                }
//            }
//        }
//    }
//}
//