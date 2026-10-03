package market.femi.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import market.femi.AppJson
import market.femi.NAMESPACE_CARE
import market.femi.State
import market.femi.UiRoute

suspend fun uiArgs(state: State, route: UiRoute): Map<String, Any?> {
    if (route.b.isEmpty()) return emptyMap()
    val run = UiRun(state, route.name, route.a, route.b)
    val lines = uiBody(AppJson.parseToJsonElement(state.uiService.hclToAst(namespace = NAMESPACE_CARE, bytes = route.b.encodeToByteArray()).decodeToString()))
    return lines.associate { line ->
        if (line !is UiAttr) error("the second argument of ${route.name} holds a block at line ${line.line}, not a name = value line")
        line.name to run.scope.eval(line.expr)
    }
}

@Composable
fun UiArgs(state: State, route: UiRoute, content: @Composable (Map<String, Any?>) -> Unit) {
    var args by remember(route) { mutableStateOf<Map<String, Any?>?>(if (route.b.isEmpty()) emptyMap() else null) }
    LaunchedEffect(route) {
        if (args == null) args = uiArgs(state, route)
    }
    val found = args
    if (found == null) return
    content(found)
}
