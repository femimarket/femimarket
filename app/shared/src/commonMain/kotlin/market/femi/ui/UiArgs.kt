package market.femi.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import io.ktor.http.parseQueryString

suspend fun uiArgs(state: State, route: UiRoute): Map<String, Any?> {
    if (route.b.isEmpty()) return emptyMap()
    // b is the address's query, name=value pairs, as a browser has them after ?.
    return parseQueryString(route.b).entries().associate { (name, values) -> name to values.first() }
}

@Composable
fun UiArgs(state: State, route: UiRoute, content: @Composable (Map<String, Any?>) -> Unit) {
    var args by
        remember(route) {
            mutableStateOf<Map<String, Any?>?>(if (route.b.isEmpty()) emptyMap() else null)
        }
    LaunchedEffect(route) {
        if (args == null) args = uiArgs(state, route)
    }
    val found = args
    if (found == null) return
    content(found)
}
