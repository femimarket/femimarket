package market.femi

import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.window.ComposeViewport
import io.ktor.http.formUrlEncode
import io.ktor.http.parseQueryString
import kotlinx.browser.window
import kotlinx.coroutines.launch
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

fun routePath(route: UiRoute): String {
    val head = if (route.a == 0L) route.name else "${route.name}/${route.a}"
    return if (route.b.isEmpty()) head else "$head?${listOf("b" to route.b).formUrlEncode()}"
}

fun routeOf(path: String): UiRoute {
    val head = path.substringBefore('?').trimEnd('/')
    val b = parseQueryString(path.substringAfter('?', ""))["b"]
    val last = head.substringAfterLast('/')
    val a = last.toLongOrNull()
    return UiRoute(if (a == null) head else head.substringBeforeLast('/'), if (a == null) 0L else a, if (b == null) "" else b)
}

@OptIn(ExperimentalComposeUiApi::class, ExperimentalResourceApi::class,
    ExperimentalWasmJsInterop::class
)
fun main() {
    configureWebResources { resourcePathMapping { path -> "/$path" } }
    ComposeViewport {
        val state = remember {
            lateinit var state: State
            var watchId = 0
            state = State(
                startTracking = {
                    if (watchId == 0) watchId = watchPosition { lat, lon, time ->
                        state.tracker.value = lat to lon
                        state.scope.launch {
                            state.geoService.createListTracker(namespace = NAMESPACE_CARE, userId = 0, lat = lat, long = lon, timestamp = time.toLong())
                        }
                    }
                },
                stopTracking = {
                    clearWatch(watchId)
                    watchId = 0
                },
                getLocation = {
                    suspendCancellableCoroutine { continuation ->
                        currentPosition(
                            onPosition = { lat, lon -> continuation.resume(lat to lon) },
                            onError = { message -> continuation.resumeWithException(IllegalStateException("no location: $message")) },
                        )
                    }
                },
            )
            state
        }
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
                val stack = keys.joinToString("\n") { key -> routePath(key as UiRoute) }
                val url = "/${stack.substringAfterLast('\n')}"
                when ((window.history.state as? JsString)?.toString()) {
                    null, stack -> window.history.replaceState(stack.toJsString(), "", url)
                    else -> window.history.pushState(stack.toJsString(), "", url)
                }
            }
        }
        App(state)
    }
}

@OptIn(ExperimentalWasmJsInterop::class)
fun watchPosition(onPosition: (Double, Double, Double) -> Unit): Int =
    js("navigator.geolocation.watchPosition((position) => onPosition(position.coords.latitude, position.coords.longitude, position.timestamp))")

@OptIn(ExperimentalWasmJsInterop::class)
fun clearWatch(watchId: Int): Unit = js("navigator.geolocation.clearWatch(watchId)")

@OptIn(ExperimentalWasmJsInterop::class)
fun currentPosition(onPosition: (Double, Double) -> Unit, onError: (String) -> Unit): Unit =
    js("navigator.geolocation.getCurrentPosition((position) => onPosition(position.coords.latitude, position.coords.longitude), (error) => onError(error.message), { enableHighAccuracy: true, maximumAge: 0 })")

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