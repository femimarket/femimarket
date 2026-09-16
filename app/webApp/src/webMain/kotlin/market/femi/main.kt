package market.femi

import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.window.ComposeViewport
import kotlinx.browser.window
import kotlinx.coroutines.suspendCancellableCoroutine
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
import kotlin.js.Promise

@OptIn(ExperimentalComposeUiApi::class, ExperimentalResourceApi::class)
fun main() {
    configureWebResources { resourcePathMapping { path -> "/$path" } }
    ComposeViewport {
        val state = remember { State() }
        LaunchedEffect(Unit) {
            window.location.pathname.removePrefix("/").let { name ->
                if (name.isNotEmpty()) state.nav.navigateTo(
                    Json.decodeFromJsonElement(
                        Route.serializer(),
                        buildJsonObject { put("type", name) },
                    )
                )
            }
            window.addEventListener("popstate") {
                when (val stack = (window.history.state as? JsString)?.toString()) {
                    null -> window.location.pathname.removePrefix("/").let { name ->
                        if (name.isNotEmpty()) state.nav.navigateTo(
                            Json.decodeFromJsonElement(
                                Route.serializer(),
                                buildJsonObject { put("type", name) },
                            )
                        )
                    }
                    else -> stack.lines().map { name ->
                        Json.decodeFromJsonElement(
                            Route.serializer(),
                            buildJsonObject { put("type", name) },
                        )
                    }.let { restored ->
                        state.nav.backStack.clear()
                        state.nav.backStack.addAll(restored)
                    }
                }
            }
            snapshotFlow { state.nav.backStack.toList() }.collect { keys ->
                val stack = keys.joinToString("\n") { key ->
                    Json.encodeToJsonElement(Route.serializer(), key as Route)
                        .jsonObject
                        .getValue("type")
                        .jsonPrimitive
                        .content
                }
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