package market.femi

import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.window.ComposeViewport
import kotlinx.browser.window
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlinx.serialization.descriptors.elementNames
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.put
import org.jetbrains.compose.resources.ExperimentalResourceApi
import org.jetbrains.compose.resources.configureWebResources
import org.w3c.dom.MODULE
import org.w3c.dom.Worker
import org.w3c.dom.WorkerOptions
import org.w3c.dom.WorkerType
import kotlin.coroutines.resume
import kotlin.coroutines.resumeWithException
import kotlin.js.ExperimentalWasmJsInterop
import kotlin.js.JsAny
import kotlin.js.JsString
import kotlin.js.Promise
import market.femi.ui.State
import market.femi.ui.UiApp
import market.femi.ui.UiRoute

fun routePath(route: UiRoute): String {
    val head = if (route.a == 0L) route.name else "${route.name}/${route.a}"
    return if (route.b.isEmpty()) head else "$head?${route.b}"
}

fun routeOf(path: String): UiRoute {
    val head = path.substringBefore('?').trimEnd('/')
    val b = path.substringAfter('?', "")
    val last = head.substringAfterLast('/')
    val a = last.toLongOrNull()
    return UiRoute(if (a == null) head else head.substringBeforeLast('/'), if (a == null) 0L else a, b)
}

@OptIn(ExperimentalComposeUiApi::class, ExperimentalResourceApi::class,
    ExperimentalWasmJsInterop::class
)
fun main() {
    configureWebResources { resourcePathMapping { path -> "/$path" } }
    ComposeViewport {
        // The reader's server is the site the page came from, as a browser's page asks its own origin.
        val state = remember { State(window.location.origin) }
        LaunchedEffect(Unit) {
            window.location.pathname.removePrefix("/").let { name ->
                if (name.isNotEmpty()) state.nav.navigateTo(routeOf(name + window.location.search))
            }
            window.addEventListener("popstate") {
                when (val stack = (window.history.state as? JsString)?.toString()) {
                    null -> window.location.pathname.removePrefix("/").let { name ->
                        if (name.isNotEmpty()) state.nav.navigateTo(routeOf(name + window.location.search))
                    }
                    else -> stack.lines().map { name -> routeOf(name) }.let { restored ->
                        state.nav.backStack.clear()
                        state.nav.backStack.addAll(restored)
                    }
                }
            }
            snapshotFlow { state.nav.backStack.toList() }.collect { keys ->
                // Nothing open yet: the address stays the one the browser opened.
                if (keys.isEmpty()) return@collect
                val stack = keys.joinToString("\n") { key -> routePath(key as UiRoute) }
                val url = "/${stack.substringAfterLast('\n')}"
                when ((window.history.state as? JsString)?.toString()) {
                    null, stack -> window.history.replaceState(stack.toJsString(), "", url)
                    else -> window.history.pushState(stack.toJsString(), "", url)
                }
            }
        }
        UiApp(state)
    }
}

@OptIn(ExperimentalWasmJsInterop::class)
suspend fun <T : JsAny?> Promise<T>.await(): T = suspendCancellableCoroutine { cont ->
    this.then(
        onFulfilled = { result ->
            cont.resume(result)
            null // Return null to satisfy JS Promise signature
        },
        onRejected = { error ->
            // Wrap JS error in a Kotlin exception
            cont.resumeWithException(RuntimeException("Promise rejected: $error"))
            null
        }
    )
}