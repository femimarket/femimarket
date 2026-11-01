//@file:OptIn(ExperimentalUuidApi::class)
//
//package market.femi
//
//import androidx.compose.foundation.layout.Arrangement
//import androidx.compose.foundation.layout.Column
//import androidx.compose.foundation.layout.fillMaxSize
//import androidx.compose.foundation.layout.fillMaxWidth
//import androidx.compose.foundation.layout.padding
//import androidx.compose.foundation.layout.widthIn
//import androidx.compose.foundation.layout.wrapContentWidth
//import androidx.compose.foundation.rememberScrollState
//import androidx.compose.foundation.verticalScroll
//import androidx.compose.material3.AlertDialog
//import androidx.compose.material3.Button
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.OutlinedButton
//import androidx.compose.material3.OutlinedTextField
//import androidx.compose.material3.Text
//import androidx.compose.runtime.Composable
//import androidx.compose.runtime.LaunchedEffect
//import androidx.compose.runtime.mutableStateOf
//import androidx.compose.runtime.remember
//import androidx.compose.ui.Alignment
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.text.input.PasswordVisualTransformation
//import androidx.compose.ui.unit.dp
//import androidx.window.core.layout.WindowSizeClass
//import femi.app.shared.generated.resources.Res
//import femi.app.shared.generated.resources.care_login_as_guest
//import femi.app.shared.generated.resources.care_login_enter
//import femi.app.shared.generated.resources.care_login_password
//import io.ktor.client.plugins.auth.authProviders
//import io.ktor.client.plugins.auth.providers.BearerAuthProvider
//import kotlinx.coroutines.launch
//import kotlin.uuid.ExperimentalUuidApi
//import kotlin.uuid.Uuid
//import market.femi.models.USER_LIST_ID_USER_TYPE_CANDIDATE
//import market.femi.models.UserListIdRef
//import market.femi.services.UserService
//import org.jetbrains.compose.resources.stringResource
//
//@Composable
//fun Login(state: State) {
//    Column(
//        modifier = Modifier
//            .fillMaxSize()
//            .verticalScroll(rememberScrollState())
//            .wrapContentWidth(Alignment.CenterHorizontally)
//            .widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)
//            .fillMaxWidth()
//            .padding(24.dp),
//        verticalArrangement = Arrangement.spacedBy(24.dp),
//    ) {
//        LaunchedEffect(Unit) {
//            try {
//                state.userListId = if (state.kv.password.isEmpty()) UserListIdRef(ByteArray(0)) else state.user.listId(namespace = NAMESPACE_CARE, password = state.kv.password, ops = UserService.ListId.OPS_PASSWORD_EQ)
//            } catch (e: Exception) {
//                state.logger.e(e) { "[Login] login check failed: ${e.message}" }
//                state.userListId = UserListIdRef(ByteArray(0))
//            }
//        }
//        Text(
//            text = if (state.userListId.size > 0) "You are logged in" else "You are not logged in",
//            style = MaterialTheme.typography.headlineMedium,
//        )
//        Text(
//            text = "Your username and password are automatically generated and can be changed later.",
//            style = MaterialTheme.typography.bodyLarge,
//        )
//        if (state.userListId.size > 0) {
//            OutlinedButton(onClick = {
//                state.scope.launch {
//                    state.kv.username = ""
//                    state.kv.password = ""
//                    state.http.client.authProviders.filterIsInstance<BearerAuthProvider>().forEach { it.clearToken() }
//                    state.userListId = UserListIdRef(ByteArray(0))
//                }
//            }) {
//                Text("Log out")
//            }
//        } else {
//            val loginError = remember { mutableStateOf("") }
//            val showLogin = remember { mutableStateOf(false) }
//            val password = remember { mutableStateOf("") }
//            Button(
//                onClick = {
//                    state.scope.launch {
//                        try {
//                            state.kv.password = Uuid.random().toHexString()
//                            state.http.client.authProviders.filterIsInstance<BearerAuthProvider>().forEach { it.clearToken() }
//                            state.userListId = state.user.createListId(namespace = NAMESPACE_CARE, userType = USER_LIST_ID_USER_TYPE_CANDIDATE, password = state.kv.password, assetId = 0)
//                        } catch (e: Exception) {
//                            state.logger.e(e) { "[Login] ${e.message}" }
//                            loginError.value = e.toString()
//                        }
//                    }
//                },
//            ) {
//                Text(stringResource(Res.string.care_login_as_guest))
//            }
//            OutlinedButton(onClick = { showLogin.value = true }) {
//                Text(stringResource(Res.string.care_login_enter))
//            }
//            if (loginError.value.isNotEmpty()) {
//                Text(loginError.value)
//            }
//            if (showLogin.value) {
//                AlertDialog(
//                    onDismissRequest = { showLogin.value = false },
//                    confirmButton = {
//                        Button(
//                            onClick = {
//                                state.scope.launch {
//                                    try {
//                                        state.kv.password = password.value
//                                        state.http.client.authProviders.filterIsInstance<BearerAuthProvider>().forEach { it.clearToken() }
//                                        state.userListId = state.user.listId(namespace = NAMESPACE_CARE, password = state.kv.password, ops = UserService.ListId.OPS_PASSWORD_EQ)
//                                        if (state.userListId.size == 0) error("no user with this password")
//                                        showLogin.value = false
//                                    } catch (e: Exception) {
//                                        state.logger.e(e) { "[Login] ${e.message}" }
//                                        loginError.value = e.toString()
//                                    }
//                                }
//                            },
//                        ) {
//                            Text(stringResource(Res.string.care_login_enter))
//                        }
//                    },
//                    text = {
//                        Column {
//                            OutlinedTextField(
//                                value = password.value,
//                                onValueChange = { password.value = it },
//                                label = { Text(stringResource(Res.string.care_login_password)) },
//                                visualTransformation = PasswordVisualTransformation(),
//                            )
//                            if (loginError.value.isNotEmpty()) {
//                                Text(loginError.value)
//                            }
//                        }
//                    },
//                )
//            }
//        }
//    }
//}
//