package market.femi.ui

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.unit.dp

/** The browser's login prompt: shown while a page's 401 with WWW-Authenticate: Basic waits for a username and password. */
@Composable
fun BasicLoginDialog(state: State) {
    val ask = state.http.basicLogin.asking ?: return
    var username by remember(ask) { mutableStateOf("") }
    var password by remember(ask) { mutableStateOf("") }
    AlertDialog(
        onDismissRequest = { ask.answer.complete(null) },
        title = { Text("Sign in") },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                Text(if (ask.realm.isEmpty()) "${ask.site} asks you to sign in." else "${ask.site} asks you to sign in to \"${ask.realm}\".")
                OutlinedTextField(
                    value = username,
                    onValueChange = { username = it },
                    label = { Text("Username") },
                    singleLine = true,
                    modifier = Modifier.fillMaxWidth(),
                )
                OutlinedTextField(
                    value = password,
                    onValueChange = { password = it },
                    label = { Text("Password") },
                    singleLine = true,
                    visualTransformation = PasswordVisualTransformation(),
                    keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password),
                    isError = ask.wrong,
                    supportingText = if (ask.wrong) ({ Text("That username and password are wrong.") }) else null,
                    modifier = Modifier.fillMaxWidth(),
                )
            }
        },
        confirmButton = {
            TextButton(onClick = { ask.answer.complete("$username:$password") }, enabled = username.isNotBlank() && password.isNotBlank()) {
                Text("Sign in")
            }
        },
        dismissButton = {
            TextButton(onClick = { ask.answer.complete(null) }) {
                Text("Cancel")
            }
        },
    )
}
