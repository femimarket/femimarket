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
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.io.IOException
import kotlin.coroutines.cancellation.CancellationException
import com.materialkolor.rememberDynamicColorScheme
import androidx.compose.foundation.isSystemInDarkTheme
import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import co.touchlab.kermit.Logger
import market.femi.firstPageHcl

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
    // Each route's page as it runs while its screen is shown (UiScreen), so a page whose file was read again (the
    // reload step) is given the new text where it is open, by a step of another page too.
    val runs = mutableMapOf<NavKey, UiRun>()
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

    // A page is an HCL file among the files this device keeps (fileRead): the file of the page's name with .hcl added,
    // and chat.hcl for the page named nothing, the one the app opens on. The text is turned into the tree here, by
    // the converter inside the app (hclToAst): no server is asked. A name this device keeps no file for is
    // UiNotFound, and a text that is not a page is refused with the converter's own words, shown by the screen as any
    // page's error is.
    suspend fun fetchPage(name: String, query: String = ""): UiBlock {
        val file = if (name.isEmpty()) "chat.hcl" else "$name.hcl"
        val size = fileSize(file)
        if (size < 0) throw UiNotFound("This device keeps no file named $file.")
        val text = fileRead(file, 0, size.toInt()).decodeToString()
        val tree = try {
            hclToAst(text)
        } catch (e: CancellationException) {
            throw e
        } catch (e: RuntimeException) {
            error(e.message ?: "the page $name could not be read")
        }
        val block = uiBody(AppJson.parseToJsonElement(tree)).single { it is UiBlock }
        if (block !is UiBlock) error("the page $name holds no block")
        return block
    }
    fun goBack() {
        if (backStack.size > 1) backStack.removeAt(backStack.lastIndex)
    }

    fun push(transition: UiBlock, key: NavKey?): ContentTransform = enter(transition, "enter", key) togetherWith exit(transition, "exit", key)

    fun pop(transition: UiBlock, key: NavKey?): ContentTransform = enter(transition, "pop_enter", key) togetherWith exit(transition, "pop_exit", key)

    private fun enter(transition: UiBlock, name: String, key: NavKey?): EnterTransition {
        // millis: every move takes that long. Else motion_scheme names Material's MotionScheme ("expressive" or
        // "standard"), and slide_animation_spec and fade_animation_spec name which of its specs a slide and a fade
        // use, by the scheme's own method names. With none of these a move uses its Compose function's own default.
        // The transition's values are read as a part's are (UiPart.kt), on the route's own page when it is open: one
        // that fails is left out of the move, and that page's `error` says why.
        val reads = (runs[key] ?: UiRun(state, "router", 0, "")).scope
        val millis = if (transition.attr("millis") == null) null else reads.amount(transition, "millis").toInt().coerceAtLeast(0)
        val schemeName = reads.word(transition, "motion_scheme")
        val scheme = when (schemeName) {
            "expressive" -> MotionScheme.expressive()
            "standard" -> MotionScheme.standard()
            else -> null
        }
        if (schemeName != "" && scheme == null) reads.run.values["error"] = "motion_scheme is expressive or standard"
        val slideName = reads.word(transition, "slide_animation_spec")
        val slide: FiniteAnimationSpec<IntOffset>? = when (slideName) {
            "default_spatial_spec" -> scheme?.defaultSpatialSpec()
            "fast_spatial_spec" -> scheme?.fastSpatialSpec()
            "slow_spatial_spec" -> scheme?.slowSpatialSpec()
            "default_effects_spec" -> scheme?.defaultEffectsSpec()
            "fast_effects_spec" -> scheme?.fastEffectsSpec()
            "slow_effects_spec" -> scheme?.slowEffectsSpec()
            else -> null
        }
        if (slideName != "" && slide == null) reads.run.values["error"] = "slide_animation_spec is one of MotionScheme's six specs, with a motion_scheme"
        val fadeName = reads.word(transition, "fade_animation_spec")
        val fade: FiniteAnimationSpec<Float>? = when (fadeName) {
            "default_spatial_spec" -> scheme?.defaultSpatialSpec()
            "fast_spatial_spec" -> scheme?.fastSpatialSpec()
            "slow_spatial_spec" -> scheme?.slowSpatialSpec()
            "default_effects_spec" -> scheme?.defaultEffectsSpec()
            "fast_effects_spec" -> scheme?.fastEffectsSpec()
            "slow_effects_spec" -> scheme?.slowEffectsSpec()
            else -> null
        }
        if (fadeName != "" && fade == null) reads.run.values["error"] = "fade_animation_spec is one of MotionScheme's six specs, with a motion_scheme"
        // distance = dp moves a slide only that far; with none it moves the whole width.
        val distance = if (transition.attr("distance") == null) null else (reads.amount(transition, "distance") * density).toInt()
        return reads.words(transition, name).fold(EnterTransition.None) { all, word ->
            all + when (word) {
                "grow_in" -> {
                    val from = if (key == null) null else opened[key]
                    if (from == null || millis == null) {
                        reads.run.values["error"] = "grow_in needs the route it opens and millis"
                        EnterTransition.None
                    } else scaleIn(tween(millis), initialScale = from.width, transformOrigin = TransformOrigin(from.center.x, from.center.y))
                }
                "fade_in" -> if (millis != null) fadeIn(tween(millis)) else if (fade != null) fadeIn(fade) else fadeIn()
                "slide_in_from_end" -> if (millis != null) slideInHorizontally(tween(millis)) { distance ?: it } else if (slide != null) slideInHorizontally(slide) { distance ?: it } else slideInHorizontally { distance ?: it }
                "slide_in_from_start" -> if (millis != null) slideInHorizontally(tween(millis)) { -(distance ?: it) } else if (slide != null) slideInHorizontally(slide) { -(distance ?: it) } else slideInHorizontally { -(distance ?: it) }
                else -> {
                    reads.run.values["error"] = "no enter transition named $word"
                    EnterTransition.None
                }
            }
        }
    }

    private fun exit(transition: UiBlock, name: String, key: NavKey?): ExitTransition {
        val reads = (runs[key] ?: UiRun(state, "router", 0, "")).scope
        val millis = if (transition.attr("millis") == null) null else reads.amount(transition, "millis").toInt().coerceAtLeast(0)
        val schemeName = reads.word(transition, "motion_scheme")
        val scheme = when (schemeName) {
            "expressive" -> MotionScheme.expressive()
            "standard" -> MotionScheme.standard()
            else -> null
        }
        if (schemeName != "" && scheme == null) reads.run.values["error"] = "motion_scheme is expressive or standard"
        val slideName = reads.word(transition, "slide_animation_spec")
        val slide: FiniteAnimationSpec<IntOffset>? = when (slideName) {
            "default_spatial_spec" -> scheme?.defaultSpatialSpec()
            "fast_spatial_spec" -> scheme?.fastSpatialSpec()
            "slow_spatial_spec" -> scheme?.slowSpatialSpec()
            "default_effects_spec" -> scheme?.defaultEffectsSpec()
            "fast_effects_spec" -> scheme?.fastEffectsSpec()
            "slow_effects_spec" -> scheme?.slowEffectsSpec()
            else -> null
        }
        if (slideName != "" && slide == null) reads.run.values["error"] = "slide_animation_spec is one of MotionScheme's six specs, with a motion_scheme"
        val fadeName = reads.word(transition, "fade_animation_spec")
        val fade: FiniteAnimationSpec<Float>? = when (fadeName) {
            "default_spatial_spec" -> scheme?.defaultSpatialSpec()
            "fast_spatial_spec" -> scheme?.fastSpatialSpec()
            "slow_spatial_spec" -> scheme?.slowSpatialSpec()
            "default_effects_spec" -> scheme?.defaultEffectsSpec()
            "fast_effects_spec" -> scheme?.fastEffectsSpec()
            "slow_effects_spec" -> scheme?.slowEffectsSpec()
            else -> null
        }
        if (fadeName != "" && fade == null) reads.run.values["error"] = "fade_animation_spec is one of MotionScheme's six specs, with a motion_scheme"
        val distance = if (transition.attr("distance") == null) null else (reads.amount(transition, "distance") * density).toInt()
        return reads.words(transition, name).fold(ExitTransition.None) { all, word ->
            all + when (word) {
                "shrink_out" -> {
                    val from = if (key == null) null else opened[key]
                    if (from == null || millis == null) {
                        reads.run.values["error"] = "shrink_out needs the route it closes and millis"
                        ExitTransition.None
                    } else scaleOut(tween(millis), targetScale = from.width, transformOrigin = TransformOrigin(from.center.x, from.center.y))
                }
                "fade_out" -> if (millis != null) fadeOut(tween(millis)) else if (fade != null) fadeOut(fade) else fadeOut()
                "slide_out_to_end" -> if (millis != null) slideOutHorizontally(tween(millis)) { distance ?: it } else if (slide != null) slideOutHorizontally(slide) { distance ?: it } else slideOutHorizontally { distance ?: it }
                "slide_out_to_start" -> if (millis != null) slideOutHorizontally(tween(millis)) { -(distance ?: it) } else if (slide != null) slideOutHorizontally(slide) { -(distance ?: it) } else slideOutHorizontally { -(distance ?: it) }
                else -> {
                    reads.run.values["error"] = "no exit transition named $word"
                    ExitTransition.None
                }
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
    // At start, a device that keeps no chat.hcl is given one: firstPageHcl, the text that is part of the app's own
    // code (market/femi/FirstPage.kt). A chat.hcl that is there is left as it is, so starting again changes nothing.
    // Then, with no page asked for, the app opens on the page named nothing, which is that file; a browser opened at
    // another address has asked for that page already.
    LaunchedEffect(Unit) {
        if (fileSize("chat.hcl") < 0) {
            fileWrite("chat.hcl", 0, firstPageHcl.encodeToByteArray())
            fileClose("chat.hcl")
        }
        if (nav.backStack.isEmpty() && nav.opening == 0) nav.navigateTo(UiRoute("", 0, ""))
    }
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
                        .background((SCHEME_COLORS[(nav.runs[key] ?: UiRun(state, "router", 0, "")).scope.word(nav.pages.getValue(key), "backdrop")] ?: SCHEME_COLORS.getValue("surface"))(rememberDynamicColorScheme(seedColor = seed, isDark = isSystemInDarkTheme(), style = state.uiStyles[route.name] ?: com.materialkolor.PaletteStyle.TonalSpot)))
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
