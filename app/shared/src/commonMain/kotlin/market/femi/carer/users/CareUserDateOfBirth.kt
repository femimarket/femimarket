//package market.femi.carer.users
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
//import androidx.compose.material.icons.filled.Check
//import androidx.compose.material3.DatePicker
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.Scaffold
//import androidx.compose.material3.SelectableDates
//import androidx.compose.material3.Text
//import androidx.compose.material3.TopAppBar
//import androidx.compose.material3.TopAppBarDefaults
//import androidx.compose.material3.rememberDatePickerState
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
//import kotlin.time.Clock
//import kotlin.time.Instant
//import kotlinx.coroutines.launch
//import kotlinx.datetime.LocalDate
//import kotlinx.datetime.TimeZone
//import kotlinx.datetime.atStartOfDayIn
//import kotlinx.datetime.number
//import kotlinx.datetime.toLocalDateTime
//import market.femi.State
//import market.femi.models.USER_LIST_PERSONAL_DATE_OF_BIRTH_YEAR_FROM
//import market.femi.models.USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_DAY
//import market.femi.models.USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_MONTH
//import market.femi.models.USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_YEAR
//import market.femi.models.USER_LIST_PERSONAL_SHIFT_DATE_OF_BIRTH_MONTH
//import market.femi.models.USER_LIST_PERSONAL_SHIFT_DATE_OF_BIRTH_YEAR
//import market.femi.models.UserListPersonalRef
//import market.femi.services.UserService
//
//@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
//@Composable
//fun CareUserDateOfBirth(state: State, id: Long) {
//    var userListPersonal by remember { mutableStateOf(UserListPersonalRef(ByteArray(0))) }
//    LaunchedEffect(id) {
//        userListPersonal = state.user.listPersonal(namespace = NAMESPACE_CARE, userId = id, ops = UserService.ListPersonal.OPS_USER_ID_EQ)
//    }
//    var working by remember { mutableStateOf(false) }
//    var error by remember { mutableStateOf<String?>(null) }
//    var selected by remember { mutableStateOf<Long?>(null) }
//    val save = {
//        selected?.let { millis ->
//            state.scope.launch {
//                working = true
//                error = null
//                try {
//                    val date = Instant.fromEpochMilliseconds(millis).toLocalDateTime(TimeZone.UTC).date
//                    state.user.patchListPersonalDateOfBirth(
//                        namespace = NAMESPACE_CARE,
//                        id = userListPersonal.id().toLong(),
//                        dateOfBirth = ((date.year - USER_LIST_PERSONAL_DATE_OF_BIRTH_YEAR_FROM.toInt()) shl USER_LIST_PERSONAL_SHIFT_DATE_OF_BIRTH_YEAR.toInt() or (date.month.number shl USER_LIST_PERSONAL_SHIFT_DATE_OF_BIRTH_MONTH.toInt()) or date.day).toUShort(),
//                    )
//                    state.nav.goBack()
//                } catch (e: Exception) {
//                    error = e.toString()
//                } finally {
//                    working = false
//                }
//            }
//        }
//    }
//    Scaffold(
//        topBar = {
//            TopAppBar(
//                title = { Text("Service user's date of birth - CareUserDateOfBirth.kt", maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                subtitle = { Text("Birthday") },
//                navigationIcon = {
//                    IconButton(onClick = { state.nav.goBack() }) {
//                        Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back")
//                    }
//                },
//                actions = {
//                    IconButton(
//                        onClick = { save() },
//                        enabled = selected != null && !working,
//                    ) {
//                        Icon(Icons.Filled.Check, contentDescription = "Save")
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
//            verticalArrangement = Arrangement.spacedBy(10.dp),
//        ) {
//            if (userListPersonal.size > 0) {
//                val dateOfBirth = userListPersonal.dateOfBirth()
//                val picker = rememberDatePickerState(
//                    initialSelectedDateMillis = if (dateOfBirth.toInt() == 0) null else LocalDate(
//                        USER_LIST_PERSONAL_DATE_OF_BIRTH_YEAR_FROM.toInt() + ((dateOfBirth and USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_YEAR).toInt() shr USER_LIST_PERSONAL_SHIFT_DATE_OF_BIRTH_YEAR.toInt()),
//                        (dateOfBirth and USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_MONTH).toInt() shr USER_LIST_PERSONAL_SHIFT_DATE_OF_BIRTH_MONTH.toInt(),
//                        (dateOfBirth and USER_LIST_PERSONAL_MASK_DATE_OF_BIRTH_DAY).toInt(),
//                    ).atStartOfDayIn(TimeZone.UTC).toEpochMilliseconds(),
//                    selectableDates = object : SelectableDates {
//                        override fun isSelectableDate(utcTimeMillis: Long): Boolean =
//                            utcTimeMillis <= Clock.System.now().toEpochMilliseconds()
//                    },
//                )
//                LaunchedEffect(picker.selectedDateMillis) {
//                    selected = picker.selectedDateMillis
//                }
//                DatePicker(
//                    state = picker,
//                    modifier = Modifier.fillMaxWidth(),
//                )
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