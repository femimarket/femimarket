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
//import androidx.compose.material3.Button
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
//import androidx.compose.runtime.mutableIntStateOf
//import androidx.compose.runtime.mutableStateOf
//import androidx.compose.runtime.remember
//import androidx.compose.runtime.setValue
//import androidx.compose.ui.Alignment
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.text.style.TextOverflow
//import androidx.compose.ui.unit.dp
//import androidx.window.core.layout.WindowSizeClass
//import kotlinx.coroutines.launch
//import market.femi.State
//import market.femi.models.CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE
//import market.femi.models.CareListSlotRef
//import market.femi.models.dayLabel
//import market.femi.models.mealLabel
//import market.femi.services.CareService
//
//@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
//@Composable
//fun IsCareNeededThisTime(state: State, id: Long, slot: Int) {
//    var shift by remember { mutableStateOf(CareListSlotRef(ByteArray(0))) }
//    var index by remember { mutableIntStateOf(0) }
//    var working by remember { mutableStateOf(false) }
//    var error by remember { mutableStateOf<String?>(null) }
//    LaunchedEffect(id, slot) {
//        if (state.userListId.size == 0) return@LaunchedEffect
//        try {
//            val rows = state.care.listSlot(namespace = NAMESPACE_CARE, userId = id, ops = CareService.ListSlot.OPS_USER_ID_EQ)
//            var at = 0
//            for (row in 0 until rows.size) {
//                if ((rows.availability(row) and CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE.inv()).toInt() == slot) {
//                    at = row
//                    break
//                }
//            }
//            shift = rows
//            index = at
//        } catch (e: Exception) {
//            error = e.toString()
//        }
//    }
//    Scaffold(
//        topBar = {
//            TopAppBar(
//                title = { Text("${dayLabel(slot.toUByte())} ${mealLabel(slot.toUByte())} - IsCareNeededThisTime.kt", maxLines = 1, overflow = TextOverflow.Ellipsis) },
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
//                    text = "Does this person need a ${mealLabel(slot.toUByte())} visit on ${dayLabel(slot.toUByte())}s?",
//                    style = MaterialTheme.typography.headlineMedium,
//                )
//                Text(
//                    text = "Answering yes ticks this slot, and the next fourteen questions set the rules the rota has to honour when it fills it.",
//                    style = MaterialTheme.typography.bodyLarge,
//                )
//                if (shift.size > 0) {
//                    Text(
//                        text = "Saved answer: ${if ((shift.availability(index) and CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE).toInt() == 0) "Yes" else "No"}",
//                        style = MaterialTheme.typography.bodyLarge,
//                        color = MaterialTheme.colorScheme.onSurfaceVariant,
//                    )
//                }
//            }
//            if (shift.size > 0) {
//                SingleChoiceSegmentedButtonRow(Modifier.fillMaxWidth()) {
//                    SegmentedButton(
//                        selected = (shift.availability(index) and CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE).toInt() == 0,
//                        shape = SegmentedButtonDefaults.itemShape(index = 0, count = 2),
//                        label = { Text("Yes") },
//                        enabled = !working,
//                        onClick = {
//                        state.scope.launch {
//                            working = true
//                            error = null
//                            try {
//                                state.care.patchListSlotAvailability(namespace = NAMESPACE_CARE, id = shift.id(index).toLong(), availability = slot.toUByte())
//                                state.nav.openUi("care/users/shift-wizard/what-slot-type", id, "slot = $slot")
//                            } catch (e: Exception) {
//                                error = e.toString()
//                            } finally {
//                                working = false
//                            }
//                        }
//                        },
//                    )
//                    SegmentedButton(
//                        selected = (shift.availability(index) and CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE).toInt() != 0,
//                        shape = SegmentedButtonDefaults.itemShape(index = 1, count = 2),
//                        label = { Text("No") },
//                        enabled = !working,
//                        onClick = {
//                        state.scope.launch {
//                            working = true
//                            error = null
//                            try {
//                                state.care.patchListSlotAvailability(namespace = NAMESPACE_CARE, id = shift.id(index).toLong(), availability = slot.toUByte() or CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE)
//                                    if (slot % 5 < 4) state.nav.openUi("care/users/shift-wizard/is-care-needed-this-time", id, "slot = ${slot + 1}")
//                                    else if (slot / 5 < 6) state.nav.openUi("care/users/shift-wizard/is-same-as-day-before", id, "slot = ${slot + 1}")
//                                    else state.nav.openUi("care/users/availability", id)
//                            } catch (e: Exception) {
//                                error = e.toString()
//                            } finally {
//                                working = false
//                            }
//                        }
//                        },
//                    )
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