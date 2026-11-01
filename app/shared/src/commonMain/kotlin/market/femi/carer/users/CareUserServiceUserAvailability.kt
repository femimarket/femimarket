//package market.femi.carer.users
//
//import market.femi.NAMESPACE_CARE
//import androidx.compose.animation.AnimatedVisibility
//import androidx.compose.foundation.background
//import androidx.compose.foundation.combinedClickable
//import androidx.compose.foundation.horizontalScroll
//import androidx.compose.foundation.layout.Arrangement
//import androidx.compose.foundation.layout.Box
//import androidx.compose.foundation.layout.BoxWithConstraints
//import androidx.compose.foundation.layout.Column
//import androidx.compose.foundation.layout.ExperimentalLayoutApi
//import androidx.compose.foundation.layout.FlowRow
//import androidx.compose.foundation.layout.fillMaxSize
//import androidx.compose.foundation.layout.fillMaxWidth
//import androidx.compose.foundation.layout.height
//import androidx.compose.foundation.layout.padding
//import androidx.compose.foundation.layout.size
//import androidx.compose.foundation.layout.width
//import androidx.compose.foundation.layout.widthIn
//import androidx.compose.foundation.layout.wrapContentHeight
//import androidx.compose.foundation.layout.wrapContentWidth
//import androidx.compose.foundation.rememberScrollState
//import androidx.compose.foundation.shape.RoundedCornerShape
//import androidx.compose.foundation.verticalScroll
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.ArrowBack
//import androidx.compose.material3.AlertDialog
//import androidx.compose.material3.Button
//import androidx.compose.material3.CircularProgressIndicator
//import androidx.compose.material3.DropdownMenu
//import androidx.compose.material3.DropdownMenuItem
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.LinearProgressIndicator
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.OutlinedTextField
//import androidx.compose.material3.Scaffold
//import androidx.compose.material3.Surface
//import androidx.compose.material3.Text
//import androidx.compose.material3.TextButton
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
//import androidx.compose.ui.draw.clip
//import androidx.compose.ui.graphics.Color
//import androidx.compose.ui.input.pointer.PointerEventType
//import androidx.compose.ui.input.pointer.isSecondaryPressed
//import androidx.compose.ui.input.pointer.pointerInput
//import androidx.compose.ui.text.style.TextOverflow
//import androidx.compose.ui.unit.dp
//import androidx.window.core.layout.WindowSizeClass
//import kotlinx.coroutines.launch
//import market.femi.State
//import market.femi.models.CARE_LIST_DOC_DOC_TYPE_SLOT
//import market.femi.models.CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE
//import market.femi.models.CARE_LIST_SLOT_RECORD_STRIDE
//import market.femi.models.CareListSlotRef
//import market.femi.models.UserListPersonalRef
//import market.femi.models.availabilityLabel
//import market.femi.services.CareService
//import market.femi.services.UserService
//
//@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class, ExperimentalLayoutApi::class)
//@Composable
//fun CareUserServiceUserAvailability(state: State, id: Long) {
//    var userListPersonal by remember { mutableStateOf(UserListPersonalRef(ByteArray(0))) }
//    var shifts by remember { mutableStateOf(CareListSlotRef(ByteArray(0))) }
//    var draftShifts by remember { mutableStateOf(CareListSlotRef(ByteArray(0))) }
//    var reason by remember { mutableStateOf("") }
//    var reasonDialog by remember { mutableStateOf(false) }
//    var slotMenu by remember { mutableStateOf<UByte?>(null) }
//    var rev by remember { mutableIntStateOf(0) }
//    var working by remember { mutableStateOf(false) }
//    LaunchedEffect(id) {
//        userListPersonal = state.user.listPersonal(namespace = NAMESPACE_CARE, userId = id, ops = UserService.ListPersonal.OPS_USER_ID_EQ)
//        val shiftRef = state.care.listSlot(namespace = NAMESPACE_CARE, userId = id, ops = CareService.ListSlot.OPS_USER_ID_EQ)
//        shifts = shiftRef
//        draftShifts = CareListSlotRef(shiftRef.bytes.copyOf())
//    }
//    Scaffold(
//        topBar = {
//            Column {
//                TopAppBar(
//                    title = { if (userListPersonal.size > 0) Text("${userListPersonal.firstName()} ${userListPersonal.lastName()}'s Availability - CareUserServiceUserAvailability.kt", maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                    navigationIcon = {
//                        IconButton(onClick = { state.nav.goBack() }) {
//                            Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back")
//                        }
//                    },
//                    colors = TopAppBarDefaults.topAppBarColors(
//                        containerColor = MaterialTheme.colorScheme.primaryContainer,
//                        titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
//                    ),
//                )
//                AnimatedVisibility(visible = working) {
//                    LinearProgressIndicator(
//                        modifier = Modifier.fillMaxWidth().height(2.dp),
//                        color = MaterialTheme.colorScheme.primary,
//                        trackColor = Color.Transparent,
//                    )
//                }
//            }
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
//            verticalArrangement = Arrangement.spacedBy(12.dp),
//        ) {
//            Text(
//                text = "Service User's Shift Pattern",
//                style = MaterialTheme.typography.headlineMedium,
//            )
//            Text(
//                text = "Each block is a shift. Long tap to edit shift rules. Toggle to allocate slot. An allocated slot is a shift the rota must cover every week. Nothing is saved until you tick, and every change needs a reason.",
//                style = MaterialTheme.typography.bodyLarge,
//                color = MaterialTheme.colorScheme.onSurfaceVariant,
//            )
//            Surface(
//                modifier = Modifier.fillMaxWidth(),
//                shape = RoundedCornerShape(12.dp),
//                color = MaterialTheme.colorScheme.surfaceContainerLow,
//            ) {
//                Column(
//                    modifier = Modifier.padding(14.dp),
//                    verticalArrangement = Arrangement.spacedBy(6.dp),
//                ) {
//                    BoxWithConstraints {
//                    val compact = maxWidth < 600.dp
//                    FlowRow(
//                        modifier = if (compact) Modifier.horizontalScroll(rememberScrollState()) else Modifier.fillMaxWidth(),
//                        verticalArrangement = Arrangement.spacedBy(6.dp),
//                        itemVerticalAlignment = Alignment.Bottom,
//                        maxItemsInEachRow = 8,
//                    ) {
//                        for (cell in 0 until draftShifts.size) {
//                            rev.let {
//                            val slot = (cell % 7) * 5 + cell / 7
//                            var index = 0
//                            for (row in 0 until draftShifts.size) {
//                                if ((draftShifts.availability(row) and CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE.inv()).toInt() == slot) {
//                                    index = row
//                                    break
//                                }
//                            }
//                            if (cell % 7 == 0) {
//                                Text(
//                                    text = timeOfDay(draftShifts.availabilityLabel(index)),
//                                    style = MaterialTheme.typography.bodyMedium,
//                                    modifier = Modifier.width(74.dp).height(36.dp).wrapContentHeight(Alignment.CenterVertically),
//                                )
//                            }
//                            Column(
//                                modifier = if (compact) Modifier.width(72.dp) else Modifier.weight(1f),
//                                horizontalAlignment = Alignment.CenterHorizontally,
//                                verticalArrangement = Arrangement.spacedBy(6.dp),
//                            ) {
//                                if (cell < 7) {
//                                    Text(dayOfWeek(draftShifts.availabilityLabel(index)), style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
//                                }
//                                Box(
//                                    modifier = Modifier
//                                        .fillMaxWidth()
//                                        .padding(2.dp)
//                                        .height(32.dp)
//                                        .clip(RoundedCornerShape(6.dp))
//                                        .background(
//                                            if ((draftShifts.availability(index) and CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE).toInt() == 0) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.surfaceContainerHighest
//                                        )
//                                        .combinedClickable(
//                                            onClick = {
//                                                draftShifts.write(
//                                                    index,
//                                                    availability = draftShifts.availability(index) xor CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE,
//                                                )
//                                                rev++
//                                            },
//                                            onLongClick = { slotMenu = draftShifts.availability(index) },
//                                        )
//                                        .pointerInput(draftShifts.availability(index)) {
//                                            awaitPointerEventScope {
//                                                while (true) {
//                                                    val event = awaitPointerEvent()
//                                                    if (event.type == PointerEventType.Press && event.buttons.isSecondaryPressed) {
//                                                        slotMenu = draftShifts.availability(index)
//                                                    }
//                                                }
//                                            }
//                                        },
//                                ) {
//                                    DropdownMenu(
//                                        expanded = slotMenu == draftShifts.availability(index),
//                                        onDismissRequest = { slotMenu = null },
//                                    ) {
//                                        DropdownMenuItem(
//                                            text = { Text("Rules") },
//                                            onClick = {
//                                                slotMenu = null
//                                                state.nav.openUi("care/users/shift", draftShifts.id(index).toLong())
//                                            },
//                                        )
//                                        DropdownMenuItem(
//                                            text = { Text("Apply every other ${timeOfDay(draftShifts.availabilityLabel(index)).lowercase()}") },
//                                            onClick = {
//                                                slotMenu = null
//                                                for (other in 0 until draftShifts.size) {
//                                                    if (other == index) continue
//                                                    if (timeOfDay(draftShifts.availabilityLabel(other)) != timeOfDay(draftShifts.availabilityLabel(index))) continue
//                                                    draftShifts.write(
//                                                        other,
//                                                        durationMins = draftShifts.durationMins(index),
//                                                        earliestStart = draftShifts.earliestStart(index),
//                                                        endTime = draftShifts.endTime(index),
//                                                        gender = draftShifts.gender(index),
//                                                        idealStart = draftShifts.idealStart(index),
//                                                        latestStart = draftShifts.latestStart(index),
//                                                        maxEarlyLeaveMin = draftShifts.maxEarlyLeaveMin(index),
//                                                        maxLateMins = draftShifts.maxLateMins(index),
//                                                        permissionedFrom = draftShifts.permissionedFrom(index),
//                                                        permissionedTo = draftShifts.permissionedTo(index),
//                                                        slotType = draftShifts.slotType(index),
//                                                        staffsEarlyLeaveCount = draftShifts.staffsEarlyLeaveCount(index),
//                                                        staffsRequired = draftShifts.staffsRequired(index),
//                                                        startTime = draftShifts.startTime(index),
//                                                        weight = draftShifts.weight(index),
//                                                    )
//                                                }
//                                                rev++
//                                            },
//                                        )
//                                    }
//                                }
//                            }
//                            }
//                        }
//                    }
//                    }
//                }
//            }
//            Button(
//                onClick = { reasonDialog = true },
//                enabled = rev > 0 && !working && !draftShifts.bytes.contentEquals(shifts.bytes),
//            ) {
//                if (working) {
//                    CircularProgressIndicator(modifier = Modifier.size(20.dp), strokeWidth = 2.dp)
//                } else {
//                    Text("Save")
//                }
//            }
//        }
//    }
//    if (reasonDialog) {
//        AlertDialog(
//            onDismissRequest = { reasonDialog = false },
//            title = { Text("Why is this changing?") },
//            text = {
//                OutlinedTextField(
//                    value = reason,
//                    onValueChange = { reason = it },
//                    label = { Text("Reason") },
//                )
//            },
//            confirmButton = {
//                TextButton(
//                    enabled = reason.isNotBlank(),
//                    onClick = {
//                        reasonDialog = false
//                        state.scope.launch {
//                            working = true
//                            try {
//                            for (index in 0 until draftShifts.size) {
//                                val start = index * CARE_LIST_SLOT_RECORD_STRIDE
//                                var changed = false
//                                for (offset in start until start + CARE_LIST_SLOT_RECORD_STRIDE) {
//                                    if (draftShifts.bytes[offset] != shifts.bytes[offset]) {
//                                        changed = true
//                                        break
//                                    }
//                                }
//                                if (!changed) continue
//                                state.care.patchListSlotAvailability(namespace = NAMESPACE_CARE, id = draftShifts.id(index).toLong(), availability = draftShifts.availability(index))
//                                state.care.patchListSlotSlotType(namespace = NAMESPACE_CARE, id = draftShifts.id(index).toLong(), slotType = draftShifts.slotType(index))
//                                state.care.patchListSlotEarliestStart(namespace = NAMESPACE_CARE, id = draftShifts.id(index).toLong(), earliestStart = draftShifts.earliestStart(index))
//                                state.care.patchListSlotLatestStart(namespace = NAMESPACE_CARE, id = draftShifts.id(index).toLong(), latestStart = draftShifts.latestStart(index))
//                                state.care.patchListSlotIdealStart(namespace = NAMESPACE_CARE, id = draftShifts.id(index).toLong(), idealStart = draftShifts.idealStart(index))
//                                state.care.patchListSlotPermissionedFrom(namespace = NAMESPACE_CARE, id = draftShifts.id(index).toLong(), permissionedFrom = draftShifts.permissionedFrom(index))
//                                state.care.patchListSlotPermissionedTo(namespace = NAMESPACE_CARE, id = draftShifts.id(index).toLong(), permissionedTo = draftShifts.permissionedTo(index))
//                                state.care.patchListSlotDurationMins(namespace = NAMESPACE_CARE, id = draftShifts.id(index).toLong(), durationMins = draftShifts.durationMins(index))
//                                state.care.patchListSlotMaxLateMins(namespace = NAMESPACE_CARE, id = draftShifts.id(index).toLong(), maxLateMins = draftShifts.maxLateMins(index))
//                                state.care.patchListSlotWeight(namespace = NAMESPACE_CARE, id = draftShifts.id(index).toLong(), weight = draftShifts.weight(index))
//                                state.care.patchListSlotMaxEarlyLeaveMin(namespace = NAMESPACE_CARE, id = draftShifts.id(index).toLong(), maxEarlyLeaveMin = draftShifts.maxEarlyLeaveMin(index))
//                                state.care.patchListSlotStaffsEarlyLeaveCount(namespace = NAMESPACE_CARE, id = draftShifts.id(index).toLong(), staffsEarlyLeaveCount = draftShifts.staffsEarlyLeaveCount(index))
//                                state.care.patchListSlotGender(namespace = NAMESPACE_CARE, id = draftShifts.id(index).toLong(), gender = draftShifts.gender(index))
//                                state.care.patchListSlotStaffsRequired(namespace = NAMESPACE_CARE, id = draftShifts.id(index).toLong(), staffsRequired = draftShifts.staffsRequired(index))
//                                state.care.createListDoc(namespace = NAMESPACE_CARE, userId = state.userListId.id().toLong(), bId = draftShifts.id(index).toLong(), docType = CARE_LIST_DOC_DOC_TYPE_SLOT)
//                            }
//                            val shiftRef = state.care.listSlot(namespace = NAMESPACE_CARE, userId = id, ops = CareService.ListSlot.OPS_USER_ID_EQ)
//                            shifts = shiftRef
//                            draftShifts = CareListSlotRef(shiftRef.bytes.copyOf())
//                            rev = 0
//                            reason = ""
//                            } finally {
//                                working = false
//                            }
//                        }
//                    },
//                ) {
//                    Text("Save")
//                }
//            },
//            dismissButton = {
//                TextButton(onClick = { reasonDialog = false }) {
//                    Text("Cancel")
//                }
//            },
//        )
//    }
//}
//
//private fun dayOfWeek(availability: String) = when {
//    availability.startsWith("Monday") -> "Mon"
//    availability.startsWith("Tuesday") -> "Tue"
//    availability.startsWith("Wednesday") -> "Wed"
//    availability.startsWith("Thursday") -> "Thu"
//    availability.startsWith("Friday") -> "Fri"
//    availability.startsWith("Saturday") -> "Sat"
//    availability.startsWith("Sunday") -> "Sun"
//    else -> error(availability)
//}
//
//private fun timeOfDay(availability: String) = when {
//    availability.endsWith("Morning") -> "Morning"
//    availability.endsWith("Lunch") -> "Lunch"
//    availability.endsWith("Tea") -> "Tea"
//    availability.endsWith("Evening") -> "Evening"
//    availability.endsWith("Night") -> "Night"
//    else -> error(availability)
//}
//