//@file:OptIn(ExperimentalUuidApi::class)
//
//package market.femi.carer.users
//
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
//import androidx.compose.foundation.text.KeyboardActions
//import androidx.compose.foundation.text.KeyboardOptions
//import androidx.compose.foundation.verticalScroll
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.ArrowBack
//import androidx.compose.material.icons.filled.Check
//import androidx.compose.material.icons.filled.Person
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
//import androidx.compose.runtime.mutableStateOf
//import androidx.compose.runtime.remember
//import androidx.compose.runtime.setValue
//import androidx.compose.ui.Alignment
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.focus.FocusDirection
//import androidx.compose.ui.platform.LocalFocusManager
//import androidx.compose.ui.text.input.ImeAction
//import androidx.compose.ui.text.input.KeyboardCapitalization
//import androidx.compose.ui.text.style.TextOverflow
//import androidx.compose.ui.unit.dp
//import androidx.window.core.layout.WindowSizeClass
//import kotlinx.coroutines.launch
//import market.femi.State
//import market.femi.models.USER_LIST_ID_USER_TYPE_SERVICE_USER
//import market.femi.models.USER_LIST_PERSONAL_GENDER_FEMALE
//import market.femi.models.UserListPersonalRef
//import market.femi.services.UserService
//import kotlin.uuid.ExperimentalUuidApi
//import kotlin.uuid.Uuid
//
//@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
//@Composable
//fun CareUserCreateUserName(state: State, id: Long?) {
//    var userListPersonal by remember { mutableStateOf(UserListPersonalRef(ByteArray(0))) }
//    LaunchedEffect(id) {
//        id?.let { userListPersonal = state.user.listPersonal(namespace = NAMESPACE_CARE, userId = it, ops = UserService.ListPersonal.OPS_USER_ID_EQ) }
//    }
//    var firstName by remember(userListPersonal) { mutableStateOf(if (userListPersonal.size > 0) userListPersonal.firstName() else "") }
//    var lastName by remember(userListPersonal) { mutableStateOf(if (userListPersonal.size > 0) userListPersonal.lastName() else "") }
//    var working by remember { mutableStateOf(false) }
//    var error by remember { mutableStateOf<String?>(null) }
//    val create = {
//        state.scope.launch {
//            working = true
//            error = null
//            try {
//                val user = state.user.createListId(namespace = NAMESPACE_CARE, userType = USER_LIST_ID_USER_TYPE_SERVICE_USER, password = Uuid.random().toHexString(), assetId = 0)
//                state.user.createListPersonal(namespace = NAMESPACE_CARE, userId = user.id().toLong(), dateOfBirth = 0u, gender = USER_LIST_PERSONAL_GENDER_FEMALE, firstName = firstName, lastName = lastName)
//                state.nav.openUi("care/users/id", user.id().toLong())
//            } catch (e: Exception) {
//                error = e.toString()
//            } finally {
//                working = false
//            }
//        }
//    }
//    Scaffold(
//        topBar = {
//            TopAppBar(
//                title = { Text("Service user's name - CareUserCreateUserName.kt", maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                subtitle = { Text("Basic information") },
//                navigationIcon = {
//                    IconButton(onClick = { state.nav.goBack() }) {
//                        Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back")
//                    }
//                },
//                actions = {
//                    IconButton(
//                        onClick = { create() },
//                        enabled = firstName.isNotBlank() && lastName.isNotBlank() && !working,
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
//            val focus = LocalFocusManager.current
//            OutlinedTextField(
//                value = firstName,
//                onValueChange = { firstName = it },
//                label = { Text("First name") },
//                leadingIcon = { Icon(Icons.Filled.Person, contentDescription = null) },
//                supportingText = { Text("First name as written on their care plan") },
//                enabled = !working,
//                singleLine = true,
//                keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Words, imeAction = ImeAction.Next),
//                keyboardActions = KeyboardActions(onNext = { focus.moveFocus(FocusDirection.Down) }),
//                modifier = Modifier.fillMaxWidth(),
//            )
//            OutlinedTextField(
//                value = lastName,
//                onValueChange = { lastName = it },
//                label = { Text("Last name") },
//                leadingIcon = { Icon(Icons.Filled.Person, contentDescription = null) },
//                supportingText = { Text("Last name as written on their care plan") },
//                enabled = !working,
//                singleLine = true,
//                keyboardOptions = KeyboardOptions(capitalization = KeyboardCapitalization.Words, imeAction = ImeAction.Done),
//                keyboardActions = KeyboardActions(onDone = {
//                    if (firstName.isNotBlank() && lastName.isNotBlank()) {
//                        create()
//                    }
//                }),
//                modifier = Modifier.fillMaxWidth(),
//            )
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