package market.femi

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp
import androidx.window.core.layout.WindowSizeClass
import femi.app.shared.generated.resources.Res
import femi.app.shared.generated.resources.care_login_as_guest
import femi.app.shared.generated.resources.care_login_enter
import femi.app.shared.generated.resources.care_login_password
import kotlinx.coroutines.launch
import org.jetbrains.compose.resources.stringResource

@Composable
fun Login(state: State) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .wrapContentWidth(Alignment.CenterHorizontally)
            .widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)
            .fillMaxWidth()
            .padding(24.dp),
        verticalArrangement = Arrangement.spacedBy(24.dp),
    ) {
        LaunchedEffect(Unit) {
            state.user.checkLogin()
        }
        Text(
            text = if (state.user.userId.isNotEmpty()) "You are logged in" else "You are not logged in",
            style = MaterialTheme.typography.headlineMedium,
        )
        Text(
            text = "Your username and password are automatically generated and can be changed later.",
            style = MaterialTheme.typography.bodyLarge,
        )
        if (state.user.userId.isNotEmpty()) {
            OutlinedButton(onClick = { state.scope.launch { state.user.signOut() } }) {
                Text("Log out")
            }
        } else {
            val loginError = remember { mutableStateOf("") }
            val showLogin = remember { mutableStateOf(false) }
            val password = remember { mutableStateOf("") }
            Button(
                onClick = {
                    state.scope.launch {
                        try {
                            state.user.loginAnonymously()
                        } catch (e: Exception) {
                            state.log.e(e) { "[Login] ${e.message}" }
                            loginError.value = e.toString()
                        }
                    }
                },
            ) {
                Text(stringResource(Res.string.care_login_as_guest))
            }
            OutlinedButton(onClick = { showLogin.value = true }) {
                Text(stringResource(Res.string.care_login_enter))
            }
            if (loginError.value.isNotEmpty()) {
                Text(loginError.value)
            }
            if (showLogin.value) {
                AlertDialog(
                    onDismissRequest = { showLogin.value = false },
                    confirmButton = {
                        Button(
                            onClick = {
                                state.scope.launch {
                                    try {
                                        state.user.login(password.value)
                                        showLogin.value = false
                                    } catch (e: Exception) {
                                        state.log.e(e) { "[Login] ${e.message}" }
                                        loginError.value = e.toString()
                                    }
                                }
                            },
                        ) {
                            Text(stringResource(Res.string.care_login_enter))
                        }
                    },
                    text = {
                        Column {
                            OutlinedTextField(
                                value = password.value,
                                onValueChange = { password.value = it },
                                label = { Text(stringResource(Res.string.care_login_password)) },
                                visualTransformation = PasswordVisualTransformation(),
                            )
                            if (loginError.value.isNotEmpty()) {
                                Text(loginError.value)
                            }
                        }
                    },
                )
            }
        }
    }
}
