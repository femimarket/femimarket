package market.femi.ui

import androidx.compose.ui.unit.IntOffset
import androidx.compose.animation.core.FiniteAnimationSpec
import androidx.compose.material3.MotionScheme
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.animation.SharedTransitionScope
import androidx.compose.animation.SharedTransitionLayout
import androidx.compose.ui.platform.LocalDensity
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
import io.ktor.client.request.header
import io.ktor.client.statement.readRawBytes
import io.ktor.http.ContentType
import io.ktor.http.HttpHeaders
import io.ktor.http.HttpStatusCode
import io.ktor.http.contentType
import kotlinx.coroutines.flow.first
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
    // The screen's pixels per dp, kept by the Router, so a transition's distance in dp is known outside composition.
    var density = 1f
    val opened = mutableMapOf<NavKey, Rect>()
    // Each route's page as its URL answered, fetched before the route is shown, so its own transition is known.
    val pages = mutableMapOf<NavKey, UiBlock>()
    // Each route whose URL answered 401 after the login dialog, with the answer's text: its screen draws the 401 page.
    val unauthorized = mutableStateMapOf<NavKey, String>()
    // Each route whose URL answered 404: its screen draws the 404 page.
    val notFound = mutableStateMapOf<NavKey, String>()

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
            UiRun(state, route.name, route.a, route.b).apply {
                seedValues(page)
                applySeed(page)
            }
        } catch (e: CancellationException) {
            throw e
        } catch (e: UiUnauthorized) {
            unauthorized[route] = e.text
        } catch (e: UiNotFound) {
            notFound[route] = e.text
        } catch (e: IllegalStateException) {
            logger.e(e) { "[RouterState] ${e.message}" }
        } catch (e: IllegalArgumentException) {
            logger.e(e) { "[RouterState] ${e.message}" }
        } catch (e: IOException) {
            logger.e(e) { "[RouterState] ${e.message}" }
        }
    }

    // A page is what its URL answers, as in a browser: a screen is the HCL file the name names, at its address on the
    // site with .hcl added. A page, which the server sends parsed, is drawn, any other answer's text is shown as text,
    // and an answer with nothing in it is an empty page. A 401 with WWW-Authenticate: Basic is asked in the login dialog by the HTTP layer first; a
    // 401 still answered after it is UiUnauthorized.
    suspend fun fetchPage(name: String, query: String = ""): UiBlock {
        val address = "${state.apiUrl}/$name.hcl" + if (query.isEmpty()) "" else "?$query"
        // A parsed page is kept on the device once seen, so the screen opens without a connection. The tag the
        // server gave it is kept in kv under "etag." and the address, as the Basic logins are, and sent back, so an
        // unchanged screen is answered 304 with no body and the kept copy is used.
        var source: io.ktor.client.statement.HttpResponse? = null
        val bytes = state.keptBytes(address) {
            val tag = state.kv.getStringOrNull("etag.$address")
            val answer = state.http.client.get(address) { if (tag != null) header(HttpHeaders.IfNoneMatch, tag) }
            source = answer
            if (answer.status == HttpStatusCode.NotModified) state.tables.locked(tableName(address)) { tableRead(tableName(address), 0, tableSize(tableName(address)).toInt()) }
            else if (answer.contentType()?.match(ContentType.Application.Json) == true) {
                answer.headers[HttpHeaders.ETag]?.let { state.kv.putString("etag.$address", it) }
                answer.readRawBytes()
            } else ByteArray(0)
        }
        val answered = source
        if (answered == null || answered.status == HttpStatusCode.NotModified || answered.contentType()?.match(ContentType.Application.Json) == true) {
            val block = uiBody(AppJson.parseToJsonElement(bytes.decodeToString())).single { it is UiBlock }
            if (block !is UiBlock) error("the page $name holds no block")
            return block
        }
        val text = answered.readRawBytes()
        if (answered.status == HttpStatusCode.Unauthorized) throw UiUnauthorized(text.decodeToString())
        if (answered.status == HttpStatusCode.NotFound) throw UiNotFound(text.decodeToString())
        return UiBlock(
            "screen",
            listOf(name),
            if (text.isEmpty()) emptyList()
            else listOf(UiBlock("text", emptyList(), listOf(UiAttr("value", UiStr(text.decodeToString()), 0)), 0)),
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
        // millis: every move takes that long. Else motion_scheme names Material's MotionScheme ("expressive" or
        // "standard"), and slide_animation_spec and fade_animation_spec name which of its specs a slide and a fade
        // use, by the scheme's own method names. With none of these a move uses its Compose function's own default.
        val millis = if (transition.attr("millis") == null) null else millis(transition)
        val scheme = when (transition.attr("motion_scheme")?.let { text(UiRun(state, "router", 0, "").scope.eval(it)) }) {
            null -> null
            "expressive" -> MotionScheme.expressive()
            "standard" -> MotionScheme.standard()
            else -> error("motion_scheme is expressive or standard")
        }
        val slide: FiniteAnimationSpec<IntOffset>? = when (transition.attr("slide_animation_spec")?.let { text(UiRun(state, "router", 0, "").scope.eval(it)) }) {
            null -> null
            "default_spatial_spec" -> scheme!!.defaultSpatialSpec()
            "fast_spatial_spec" -> scheme!!.fastSpatialSpec()
            "slow_spatial_spec" -> scheme!!.slowSpatialSpec()
            "default_effects_spec" -> scheme!!.defaultEffectsSpec()
            "fast_effects_spec" -> scheme!!.fastEffectsSpec()
            "slow_effects_spec" -> scheme!!.slowEffectsSpec()
            else -> error("slide_animation_spec is one of MotionScheme's six specs")
        }
        val fade: FiniteAnimationSpec<Float>? = when (transition.attr("fade_animation_spec")?.let { text(UiRun(state, "router", 0, "").scope.eval(it)) }) {
            null -> null
            "default_spatial_spec" -> scheme!!.defaultSpatialSpec()
            "fast_spatial_spec" -> scheme!!.fastSpatialSpec()
            "slow_spatial_spec" -> scheme!!.slowSpatialSpec()
            "default_effects_spec" -> scheme!!.defaultEffectsSpec()
            "fast_effects_spec" -> scheme!!.fastEffectsSpec()
            "slow_effects_spec" -> scheme!!.slowEffectsSpec()
            else -> error("fade_animation_spec is one of MotionScheme's six specs")
        }
        // distance = dp moves a slide only that far; with none it moves the whole width.
        val distance = transition.attr("distance")?.let { (number(UiRun(state, "router", 0, "").scope.eval(it)) * density).toInt() }
        return words(transition, name).fold(EnterTransition.None) { all, word ->
            all + when (word) {
                "grow_in" -> {
                    if (key == null) error("grow_in needs the route it opens")
                    val from = opened.getValue(key)
                    scaleIn(tween(millis ?: error("grow_in needs millis")), initialScale = from.width, transformOrigin = TransformOrigin(from.center.x, from.center.y))
                }
                "fade_in" -> if (millis != null) fadeIn(tween(millis)) else if (fade != null) fadeIn(fade) else fadeIn()
                "slide_in_from_end" -> if (millis != null) slideInHorizontally(tween(millis)) { distance ?: it } else if (slide != null) slideInHorizontally(slide) { distance ?: it } else slideInHorizontally { distance ?: it }
                "slide_in_from_start" -> if (millis != null) slideInHorizontally(tween(millis)) { -(distance ?: it) } else if (slide != null) slideInHorizontally(slide) { -(distance ?: it) } else slideInHorizontally { -(distance ?: it) }
                else -> error("no enter transition named ")
            }
        }
    }

    private fun exit(transition: UiBlock, name: String, key: NavKey?): ExitTransition {
        val millis = if (transition.attr("millis") == null) null else millis(transition)
        val scheme = when (transition.attr("motion_scheme")?.let { text(UiRun(state, "router", 0, "").scope.eval(it)) }) {
            null -> null
            "expressive" -> MotionScheme.expressive()
            "standard" -> MotionScheme.standard()
            else -> error("motion_scheme is expressive or standard")
        }
        val slide: FiniteAnimationSpec<IntOffset>? = when (transition.attr("slide_animation_spec")?.let { text(UiRun(state, "router", 0, "").scope.eval(it)) }) {
            null -> null
            "default_spatial_spec" -> scheme!!.defaultSpatialSpec()
            "fast_spatial_spec" -> scheme!!.fastSpatialSpec()
            "slow_spatial_spec" -> scheme!!.slowSpatialSpec()
            "default_effects_spec" -> scheme!!.defaultEffectsSpec()
            "fast_effects_spec" -> scheme!!.fastEffectsSpec()
            "slow_effects_spec" -> scheme!!.slowEffectsSpec()
            else -> error("slide_animation_spec is one of MotionScheme's six specs")
        }
        val fade: FiniteAnimationSpec<Float>? = when (transition.attr("fade_animation_spec")?.let { text(UiRun(state, "router", 0, "").scope.eval(it)) }) {
            null -> null
            "default_spatial_spec" -> scheme!!.defaultSpatialSpec()
            "fast_spatial_spec" -> scheme!!.fastSpatialSpec()
            "slow_spatial_spec" -> scheme!!.slowSpatialSpec()
            "default_effects_spec" -> scheme!!.defaultEffectsSpec()
            "fast_effects_spec" -> scheme!!.fastEffectsSpec()
            "slow_effects_spec" -> scheme!!.slowEffectsSpec()
            else -> error("fade_animation_spec is one of MotionScheme's six specs")
        }
        val distance = transition.attr("distance")?.let { (number(UiRun(state, "router", 0, "").scope.eval(it)) * density).toInt() }
        return words(transition, name).fold(ExitTransition.None) { all, word ->
            all + when (word) {
                "shrink_out" -> {
                    if (key == null) error("shrink_out needs the route it closes")
                    val from = opened.getValue(key)
                    scaleOut(tween(millis ?: error("shrink_out needs millis")), targetScale = from.width, transformOrigin = TransformOrigin(from.center.x, from.center.y))
                }
                "fade_out" -> if (millis != null) fadeOut(tween(millis)) else if (fade != null) fadeOut(fade) else fadeOut()
                "slide_out_to_end" -> if (millis != null) slideOutHorizontally(tween(millis)) { distance ?: it } else if (slide != null) slideOutHorizontally(slide) { distance ?: it } else slideOutHorizontally { distance ?: it }
                "slide_out_to_start" -> if (millis != null) slideOutHorizontally(tween(millis)) { -(distance ?: it) } else if (slide != null) slideOutHorizontally(slide) { -(distance ?: it) } else slideOutHorizontally { -(distance ?: it) }
                else -> error("no exit transition named ")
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
    nav.density = LocalDensity.current.density
    state.windowSizeClass = androidx.compose.material3.adaptive.currentWindowAdaptiveInfo().windowSizeClass
    HttpImages(state)
    // With no page asked for, the app opens at the site's root, the page named nothing; a browser opened at
    // another address has asked for that page already.
    LaunchedEffect(Unit) { if (nav.backStack.isEmpty() && nav.opening == 0) nav.navigateTo(UiRoute("", 0, "")) }
    if (nav.backStack.isEmpty()) return
    // backdrop = colour: every open page that names one has that colour of its own scheme drawn behind the screens, in
    // the order the pages were opened. The reader picks none: it draws what each page asks for.
    Box(modifier = Modifier.fillMaxSize()) {
    for (key in nav.backStack) {
        val route = key as UiRoute
        val seed = state.uiSeeds[route.name]
        val backdrop = nav.pages[key]?.attr("backdrop")
        if (seed != null && backdrop != null)
            Box(
                modifier =
                    Modifier.fillMaxSize()
                        .background(SCHEME_COLORS.getValue(text(UiRun(state, "router", 0, "").scope.eval(backdrop)))(rememberDynamicColorScheme(seedColor = seed, isDark = isSystemInDarkTheme(), style = state.uiStyles[route.name] ?: com.materialkolor.PaletteStyle.TonalSpot)))
            )
    }
    // Elements that carry the same `shared` name on two screens move between them as one, as Compose's shared
    // element transitions do.
    SharedTransitionLayout {
    CompositionLocalProvider(LocalSharedTransition provides this) {
    NavDisplay(
        sharedTransitionScope = this,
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
                    MaterialTheme(colorScheme = rememberDynamicColorScheme(seedColor = seed, isDark = isSystemInDarkTheme(), style = state.uiStyles[route.name] ?: com.materialkolor.PaletteStyle.TonalSpot)) {
                        Box(modifier = Modifier.fillMaxSize().background(MaterialTheme.colorScheme.background)) {
                            UiScreen(state, route.name, route.a, route.b)
                        }
                    }
                }
            }
        },
    )
    }
    }
    }
}

// The shared transition the Router's screens sit in, for elements that name a `shared` element.
val LocalSharedTransition = staticCompositionLocalOf<SharedTransitionScope?> { null }

@Serializable sealed interface Route : NavKey

@Serializable @SerialName("ui") data class UiRoute(val name: String, val a: Long, val b: String) : Route
