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
//import androidx.compose.material3.OutlinedTextField
//import androidx.compose.material3.Scaffold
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
//import market.femi.models.CARE_LIST_DOC_DOC_TYPE_SLOT
//import market.femi.models.CARE_LIST_SLOT_MASK_AVAILABILITY_NOT_AVAILABLE
//import market.femi.models.CareListSlotRef
//import market.femi.models.dayLabel
//import market.femi.models.mealLabel
//import market.femi.services.CareService
//
//@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
//@Composable
//fun WhatReason(state: State, id: Long, slot: Int) {
//    var shift by remember { mutableStateOf(CareListSlotRef(ByteArray(0))) }
//    var index by remember { mutableIntStateOf(0) }
//    var answer by remember { mutableStateOf("") }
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
//                title = { Text("${dayLabel(slot.toUByte())} ${mealLabel(slot.toUByte())} - WhatReason.kt", maxLines = 1, overflow = TextOverflow.Ellipsis) },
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
//                    text = "Why is this changing?",
//                    style = MaterialTheme.typography.headlineMedium,
//                )
//                Text(
//                    text = "The reason saved against this shift, so the change can be accounted for later.",
//                    style = MaterialTheme.typography.bodyLarge,
//                )
//            }
//            if (shift.size > 0) {
//                OutlinedTextField(
//                    value = answer,
//                    onValueChange = { if (it.length <= 32) answer = it },
//                    label = { Text("up to 32 characters") },
//                    modifier = Modifier.fillMaxWidth(),
//                )
//                Button(
//                    onClick = {
//                        state.scope.launch {
//                            working = true
//                            error = null
//                            try {
//                                state.care.createListDoc(
//                                    namespace = NAMESPACE_CARE,
//                                    userId = state.userListId.id().toLong(),
//                                    bId = shift.id(index).toLong(),
//                                    docType = CARE_LIST_DOC_DOC_TYPE_SLOT,
//                                )
//                                    if (slot % 5 < 4) state.nav.openUi("care/users/shift-wizard/is-care-needed-this-time", id, "slot = ${slot + 1}")
//                                    else if (slot / 5 < 6) state.nav.openUi("care/users/shift-wizard/is-same-as-day-before", id, "slot = ${slot + 1}")
//                                    else state.nav.openUi("care/users/availability", id)
//                            } catch (e: Exception) {
//                                error = e.toString()
//                            } finally {
//                                working = false
//                            }
//                        }
//                    },
//                    enabled = shift.size > 0 && !working && answer.isNotEmpty(),
//                    modifier = Modifier.fillMaxWidth(),
//                ) {
//                    Text("Next")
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