package market.femi.ui

import androidx.compose.animation.ContentTransform
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.TransformOrigin
import androidx.navigation3.runtime.NavEntry
import androidx.navigation3.runtime.NavKey
import androidx.navigation3.ui.NavDisplay
import io.ktor.client.request.get
import io.ktor.client.statement.readRawBytes
import io.ktor.http.ContentType
import io.ktor.http.HttpStatusCode
import io.ktor.http.contentType
import kotlinx.coroutines.launch
import kotlinx.io.IOException
import kotlin.coroutines.cancellation.CancellationException
import com.materialkolor.rememberDynamicColorScheme
import androidx.compose.foundation.isSystemInDarkTheme
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import co.touchlab.kermit.Logger

class RouterState(private val state: State) {
    private val logger = Logger.withTag("RouterState")
    val backStack = mutableStateListOf<NavKey>()
    // Pages asked for and not yet on the stack: the root waits for them, so a page the browser opened by its
    // address, still waiting on its login, is not covered by the root.
    var opening by mutableIntStateOf(0)
    val route by derivedStateOf {
        backStack.lastOrNull() as UiRoute?
    }
    var tap = Rect.Zero
    val opened = mutableMapOf<NavKey, Rect>()
    // Each route's page as its URL answered, fetched before the route is shown, so its own transition is known.
    val pages = mutableMapOf<NavKey, UiBlock>()
    // Each route whose URL answered 401 after the login dialog, with the answer's text: its screen draws the 401 page.
    val unauthorized = mutableStateMapOf<NavKey, String>()

    fun navigateTo(route: Route) {
        if (backStack.lastOrNull() == route) return
        val tapped = tap
        opening += 1
        state.scope.launch {
            try {
                load(route as UiRoute)
                opened[route] = tapped
                backStack.add(route)
            } finally {
                opening -= 1
            }
        }
    }

    fun replaceTop(route: Route) {
        state.scope.launch {
            load(route as UiRoute)
            backStack[backStack.lastIndex] = route
        }
    }

    // A page that cannot be fetched here is fetched again by its own screen, which shows the error.
    private suspend fun load(route: UiRoute) {
        try {
            val page = fetchPage(route.name)
            pages[route] = page
            UiRun(state, route.name, route.a, route.b).applySeed(page)
        } catch (e: CancellationException) {
            throw e
        } catch (e: UiUnauthorized) {
            unauthorized[route] = e.text
        } catch (e: IllegalStateException) {
            logger.e(e) { "[RouterState] ${e.message}" }
        } catch (e: IllegalArgumentException) {
            logger.e(e) { "[RouterState] ${e.message}" }
        } catch (e: IOException) {
            logger.e(e) { "[RouterState] ${e.message}" }
        }
    }

    // A page is what its URL answers, as in a browser: a page, which the server sends parsed, is drawn, any other answer's text is shown as
    // text, and an answer with nothing in it is an empty page. A 401 with WWW-Authenticate: Basic is asked in the
    // login dialog by the HTTP layer first; a 401 still answered after it is UiUnauthorized.
    suspend fun fetchPage(name: String, query: String = ""): UiBlock {
        val path = if (name.isEmpty()) "" else "/${name.replace('_', '-')}"
        val source = state.http.client.get("${state.apiUrl}/api$path" + if (query.isEmpty()) "" else "?$query")
        val bytes = source.readRawBytes()
        if (source.contentType()?.match(ContentType("application", "hcl+json")) == true) {
            val block = uiBody(AppJson.parseToJsonElement(bytes.decodeToString())).single { it is UiBlock }
            if (block !is UiBlock) error("the page $name holds no block")
            return block
        }
        if (source.status == HttpStatusCode.Unauthorized) throw UiUnauthorized(bytes.decodeToString())
        return UiBlock(
            "screen",
            listOf(name),
            if (bytes.isEmpty()) emptyList()
            else listOf(UiBlock("text", emptyList(), listOf(UiAttr("value", UiStr(bytes.decodeToString()), 0)), 0)),
            0,
        )
    }
    fun goBack() {
        if (backStack.size > 1) backStack.removeAt(backStack.lastIndex)
    }

    fun push(transition: UiBlock, key: NavKey?): ContentTransform = enter(transition, "enter", key) togetherWith exit(transition, "exit", key)

    fun pop(transition: UiBlock, key: NavKey?): ContentTransform = enter(transition, "pop_enter", key) togetherWith exit(transition, "pop_exit", key)

    private fun words(transition: UiBlock, name: String): List<String> {
        val value = UiRun(state, "router", 0, "").scope.eval(transition.required(name))
        return if (value is List<*>) value.map { text(it) } else listOf(text(value))
    }

    private fun millis(transition: UiBlock): Int = number(UiRun(state, "router", 0, "").scope.eval(transition.required("millis"))).toInt()

    private fun enter(transition: UiBlock, name: String, key: NavKey?): EnterTransition {
        val millis = millis(transition)
        return words(transition, name).fold(EnterTransition.None) { all, word ->
            all + when (word) {
                "grow_in" -> {
                    if (key == null) error("grow_in needs the route it opens")
                    val from = opened.getValue(key)
                    scaleIn(tween(millis), initialScale = from.width, transformOrigin = TransformOrigin(from.center.x, from.center.y))
                }
                "fade_in" -> fadeIn(tween(millis))
                "slide_in_from_end" -> slideInHorizontally(tween(millis)) { it }
                "slide_in_from_start" -> slideInHorizontally(tween(millis)) { -it }
                else -> error("no enter transition named $word")
            }
        }
    }

    private fun exit(transition: UiBlock, name: String, key: NavKey?): ExitTransition {
        val millis = millis(transition)
        return words(transition, name).fold(ExitTransition.None) { all, word ->
            all + when (word) {
                "shrink_out" -> {
                    if (key == null) error("shrink_out needs the route it closes")
                    val from = opened.getValue(key)
                    scaleOut(tween(millis), targetScale = from.width, transformOrigin = TransformOrigin(from.center.x, from.center.y))
                }
                "fade_out" -> fadeOut(tween(millis))
                "slide_out_to_end" -> slideOutHorizontally(tween(millis)) { it }
                "slide_out_to_start" -> slideOutHorizontally(tween(millis)) { -it }
                else -> error("no exit transition named $word")
            }
        }
    }

    fun openUi(name: String, a: Long = 0, b: String = "") {
        navigateTo(UiRoute(name, a, b))
    }
}

@Composable
fun Router(state: State) {
    val nav = state.nav
    HttpImages(state)
    BasicLoginDialog(state)
    // With no page asked for, the app opens at the site's root, whose page is index.hcl; a browser opened at
    // another address has asked for that page already.
    LaunchedEffect(Unit) { if (nav.backStack.isEmpty() && nav.opening == 0) nav.navigateTo(UiRoute("", 0, "")) }
    if (nav.backStack.isEmpty()) return
    NavDisplay(
        transitionSpec = { EnterTransition.None togetherWith ExitTransition.None },
        popTransitionSpec = { EnterTransition.None togetherWith ExitTransition.None },
        predictivePopTransitionSpec = { EnterTransition.None togetherWith ExitTransition.None },
        backStack = nav.backStack,
        onBack = { nav.goBack() },
        entryProvider = { key ->
            val route = key as UiRoute
            // The page says how it enters and leaves; a page that says nothing just appears.
            val transition = nav.pages[key]?.blocks("transition")?.singleOrNull()
            NavEntry(
                key,
                metadata =
                    if (transition == null) emptyMap()
                    else NavDisplay.transitionSpec { nav.push(transition, key) } +
                        NavDisplay.popTransitionSpec { nav.pop(transition, key) } +
                        NavDisplay.predictivePopTransitionSpec { _ -> nav.pop(transition, key) },
            ) {
                // The page says its own theme with its seed; a page that says none gets none.
                val seed = state.uiSeeds[route.name]
                if (seed == null) {
                    Box(modifier = Modifier.fillMaxSize()) { UiScreen(state, route.name, route.a, route.b) }
                } else {
                    MaterialTheme(colorScheme = rememberDynamicColorScheme(seedColor = seed, isDark = isSystemInDarkTheme())) {
                        Box(modifier = Modifier.fillMaxSize().background(MaterialTheme.colorScheme.background)) {
                            UiScreen(state, route.name, route.a, route.b)
                        }
                    }
                }
            }
        },
    )
}

@Serializable sealed interface Route : NavKey

@Serializable @SerialName("ui") data class UiRoute(val name: String, val a: Long, val b: String) : Route
