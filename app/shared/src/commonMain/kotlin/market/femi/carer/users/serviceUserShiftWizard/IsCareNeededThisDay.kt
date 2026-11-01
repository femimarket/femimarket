//package market.femi.carer.users.serviceUserShiftWizard
//
//import market.femi.NAMESPACE_CARE
//import androidx.compose.foundation.layout.Arrangement
//import androidx.compose.foundation.layout.Column
//import androidx.compose.foundation.layout.fillMaxSize
//import androidx.compose.foundation.layout.fillMaxWidth
//import androidx.compose.foundation.layout.padding
//import androidx.compose.foundation.layout.widthIn
//import androidx.compose.foundation.layout.wrapContentWidth
//import androidx.compose.foundation.rememberScrollState
//import androidx.compose.foundation.verticalScroll
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.ArrowBack
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.Scaffold
//import androidx.compose.material3.SegmentedButton
//import androidx.compose.material3.SegmentedButtonDefaults
//import androidx.compose.material3.SingleChoiceSegmentedButtonRow
//import androidx.compose.material3.Text
//import androidx.compose.material3.TopAppBar
//import androidx.compose.material3.TopAppBarDefaults
//import androidx.compose.runtime.Composable
//import androidx.compose.runtime.LaunchedEffect
//import androidx.compose.runtime.getValue
//import androidx.compose.runtime.mutableStateOf
//import androidx.compose.runtime.remember
//import androidx.compose.runtime.setValue
//import androidx.compose.ui.Alignment
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.text.style.TextOverflow
//import androidx.compose.ui.unit.dp
//import androidx.window.core.layout.WindowSizeClass
//import kotlinx.coroutines.coroutineScope
//import kotlinx.coroutines.launch
//import market.femi.State
//import market.femi.models.CARE_LIST_SLOT_GENDER_FEMALE
//import market.femi.models.CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE
//import market.femi.models.dayLabel
//import market.femi.services.CareService
//
//@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
//@Composable
//fun IsCareNeededThisDay(state: State, id: Long, slot: Int) {
//    var loaded by remember { mutableStateOf(false) }
//    var needed by remember { mutableStateOf(false) }
//    var working by remember { mutableStateOf(false) }
//    var error by remember { mutableStateOf<String?>(null) }
//    LaunchedEffect(id, slot) {
//        if (state.userListId.size == 0) return@LaunchedEffect
//        try {
//            val rows = state.care.listSlot(namespace = NAMESPACE_CARE, userId = id, ops = CareService.ListSlot.OPS_USER_ID_EQ)
//            if (rows.size != 35) {
//                coroutineScope {
//                    for (availability in 0 until 35) {
//                        launch {
//                            state.care.createListSlot(
//                                namespace = NAMESPACE_CARE,
//                                userId = id,
//                                startTime = 0u,
//                                endTime = 0u,
//                                durationMins = 0u,
//                                earliestStart = 0u,
//                                latestStart = 0u,
//                                idealStart = 0u,
//                                permissionedFrom = 0u,
//                                permissionedTo = 0u,
//                                weight = 0u,
//                                maxLateMins = 0u,
//                                maxEarlyLeaveMin = 0u,
//                                staffsEarlyLeaveCount = 0u,
//                                staffsRequired = 0u,
//                                availability = availability.toUByte() or CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE,
//                                slotType = 1u,
//                                gender = CARE_LIST_SLOT_GENDER_FEMALE,
//                            )
//                        }
//                    }
//                }
//            }
//            var any = false
//            for (row in 0 until rows.size) {
//                if ((rows.availability(row) and CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE).toInt() == 0 && rows.availability(row).toInt() / 5 == slot / 5) any = true
//            }
//            needed = any
//            loaded = true
//        } catch (e: Exception) {
//            error = e.toString()
//        }
//    }
//    Scaffold(
//        topBar = {
//            TopAppBar(
//                title = { Text("${dayLabel(slot.toUByte())} - IsCareNeededThisDay.kt", maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                subtitle = { Text("Shift rules wizard") },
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
//        Column(
//            modifier = Modifier
//                .fillMaxSize()
//                .padding(padding)
//                .verticalScroll(rememberScrollState())
//                .wrapContentWidth(Alignment.CenterHorizontally)
//                .widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)
//                .fillMaxWidth()
//                .padding(24.dp),
//            verticalArrangement = Arrangement.spacedBy(24.dp),
//        ) {
//            if (state.userListId.size == 0) {
//                Text(
//                    text = "You are not logged in",
//                    style = MaterialTheme.typography.headlineMedium,
//                )
//            } else {
//                Text(
//                    text = "Does this person need care on ${dayLabel(slot.toUByte())}s?",
//                    style = MaterialTheme.typography.headlineMedium,
//                )
//                Text(
//                    text = "Answering no leaves ${dayLabel(slot.toUByte())}s with no visits at all, and the rota will not send anyone.",
//                    style = MaterialTheme.typography.bodyLarge,
//                )
//                if (loaded) {
//                    Text(
//                        text = "Saved answer: ${if (needed) "Yes" else "No"}",
//                        style = MaterialTheme.typography.bodyLarge,
//                        color = MaterialTheme.colorScheme.onSurfaceVariant,
//                    )
//                }
//                SingleChoiceSegmentedButtonRow(Modifier.fillMaxWidth()) {
//                SegmentedButton(
//                    selected = loaded && needed,
//                    shape = SegmentedButtonDefaults.itemShape(index = 0, count = 2),
//                    label = { Text("Yes") },
//                    enabled = !working,
//                    onClick = { state.nav.openUi("care/users/shift-wizard/is-care-needed-this-time", id, "slot = $slot") },
//                )
//                SegmentedButton(
//                    selected = loaded && !needed,
//                    shape = SegmentedButtonDefaults.itemShape(index = 1, count = 2),
//                    label = { Text("No") },
//                    enabled = !working,
//                onClick = {
//                    state.scope.launch {
//                        working = true
//                        error = null
//                        try {
//                            val rows = state.care.listSlot(namespace = NAMESPACE_CARE, userId = id, ops = CareService.ListSlot.OPS_USER_ID_EQ)
//                            for (meal in 0 until 5) {
//                                var at = 0
//                                for (row in 0 until rows.size) {
//                                    if ((rows.availability(row) and CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE.inv()).toInt() == slot + meal) {
//                                        at = row
//                                        break
//                                    }
//                                }
//                                state.care.patchListSlotAvailability(namespace = NAMESPACE_CARE, id = rows.id(at).toLong(), availability = (slot + meal).toUByte() or CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE)
//                            }
//                                if (slot / 5 < 6) state.nav.openUi("care/users/shift-wizard/is-same-as-day-before", id, "slot = ${slot + 5}")
//                                else state.nav.openUi("care/users/availability", id)
//                        } catch (e: Exception) {
//                            error = e.toString()
//                        } finally {
//                            working = false
//                        }
//                    }
//                },
//                )
//                }
//            }
//            error?.let {
//                Text(
//                    text = it,
//                    color = MaterialTheme.colorScheme.error,
//                )
//            }
//        }
//    }
//}
//