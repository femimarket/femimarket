package market.femi.ui

import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.animation.SharedTransitionScope
import androidx.navigation3.ui.LocalNavAnimatedContentScope
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.Color
import androidx.compose.runtime.remember
import androidx.compose.runtime.mutableStateOf
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.FiniteAnimationSpec
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeContentPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.draw.blur
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInParent
import androidx.compose.ui.unit.dp
import androidx.window.core.layout.WindowSizeClass

// An element with on_click can read `pressed`, true while a finger or the mouse is down on it, in its look attributes.
@Composable
fun UiScope.modifier(
    block: UiBlock,
    modifier: Modifier = Modifier,
    clicks: Boolean = false,
): Modifier {
    val pressed = if (block.blocks("on_click").isEmpty()) null else remember { mutableStateOf(false) }
    val look = if (pressed == null) this else with("pressed", pressed.value)
    // shared_bounds = key is Compose's Modifier.sharedBounds with that key, in the Router's shared transition and this
    // screen's own visibility scope. resize_mode = "scale_to_bounds" or "remeasure_to_bounds" is its resizeMode, by
    // ResizeMode's own names; with none, sharedBounds' own default.
    val sharedBounds = word(block, "shared_bounds")
    val sharedScope = LocalSharedTransition.current
    // on_preview_key_event is Compose's Modifier.onPreviewKeyEvent. Its `return` is the lambda's own answer, read for
    // each key event with `it` the event: true takes the event, so nothing under this part gets the key, and then the
    // block's steps run. The event is read with key(it), type(it) and is_shift_pressed(it). `return` is read as any
    // flag is (UiPart.kt: kept compiled by the run), on one scope kept for the part, so a key that is not taken makes
    // nothing, and a `return` that fails takes no key.
    val keyed = block.blocks("on_preview_key_event").singleOrNull()
    val keyedKept = if (keyed == null) null else remember(keyed, locals) { HashMap(locals) }
    val keyedScope = if (keyedKept == null) null else remember(keyedKept) { UiScope(run, keyedKept) }
    return modifier
        .then(marginModifier(block))
        .then(
            if (sharedBounds == "" || sharedScope == null) Modifier
            else with(sharedScope) {
                // A resize_mode that is neither word is sharedBounds' own default, and the page's `error` says so.
                val resize = word(block, "resize_mode")
                if (resize != "" && resize != "scale_to_bounds" && resize != "remeasure_to_bounds") run.values["error"] = "resize_mode is scale_to_bounds or remeasure_to_bounds"
                when (resize) {
                    "scale_to_bounds" -> Modifier.sharedBounds(rememberSharedContentState(sharedBounds), LocalNavAnimatedContentScope.current, resizeMode = SharedTransitionScope.ResizeMode.scaleToBounds())
                    "remeasure_to_bounds" -> Modifier.sharedBounds(rememberSharedContentState(sharedBounds), LocalNavAnimatedContentScope.current, resizeMode = SharedTransitionScope.ResizeMode.RemeasureToBounds)
                    else -> Modifier.sharedBounds(rememberSharedContentState(sharedBounds), LocalNavAnimatedContentScope.current)
                }
            }
        )
        .then(fillModifier(block))
        .then(scrollModifier(block))
        .then(sizeModifier(block))
        .then(look.lookModifier(block))
        .then(look.surfaceModifier(block))
        .then(
            if (pressed == null) Modifier
            else
                Modifier.pointerInput(block.line) {
                    awaitEachGesture {
                        awaitFirstDown(requireUnconsumed = false, pass = PointerEventPass.Initial)
                        pressed.value = true
                        waitForUpOrCancellation(pass = PointerEventPass.Initial)
                        pressed.value = false
                    }
                },
        )
        .then(
            if (keyed == null || keyedKept == null || keyedScope == null) Modifier
            else
                Modifier.onPreviewKeyEvent { event ->
                    keyedKept["it"] = event.nativeKeyEvent
                    val taken = keyedScope.flag(keyed, "return")
                    if (taken) run.fire(keyed, keyedKept)
                    taken
                },
        )
        .then(clickModifier(block, clicks))
        .then(tapModifier(block, clicks))
        .then(dragModifier(block, clicks))
        .then(zoomModifier(block, clicks))
        .then(paddingModifier(block))
}

// How a changing attribute moves to its new value, from the block's animate: { spring = { damping, stiffness } } or
// { millis }. Without animate it jumps.
fun <T> UiScope.motion(block: UiBlock): FiniteAnimationSpec<T>? {
    val animate = block.attr("animate")
    if (animate == null) return null
    // An animate that cannot be worked out is none: the attribute jumps.
    return try {
        val spec = map(eval(animate))
        val bounce = spec["spring"]
        if (bounce == null) tween(number(spec["millis"]).toInt())
        else spring(number(map(bounce)["damping"]).toFloat(), number(map(bounce)["stiffness"]).toFloat())
    } catch (e: RuntimeException) {
        run.state.logger.e(e) { "[UiDraw] ${e.message}" }
        run.values["error"] = (e.message ?: e.toString()).take(300)
        null
    }
}

@Composable
fun UiScope.moving(block: UiBlock, value: Float): Float {
    val spec = motion<Float>(block)
    return if (spec == null) value else animateFloatAsState(value, spec).value
}

@Composable
fun UiScope.movingColor(block: UiBlock, value: Color): Color {
    val spec = motion<Color>(block)
    return if (spec == null) value else animateColorAsState(value, spec).value
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
fun UiScope.marginModifier(block: UiBlock): Modifier {
    val sideMargins = SIDE_MARGINS.any { name -> amount(block, name) >= 0.0 }
    return Modifier.then(
            if (flag(block, "safe_content_padding")) Modifier.safeContentPadding() else Modifier,
        )
        .then(
            if (amount(block, "margin") >= 0.0) Modifier.padding(amount(block, "margin").dp)
            else Modifier,
        )
        .then(
            if (sideMargins)
                Modifier.padding(
                    start = maxOf(0.0, amount(block, "margin_start")).dp,
                    top = maxOf(0.0, amount(block, "margin_top")).dp,
                    end = maxOf(0.0, amount(block, "margin_end")).dp,
                    bottom = maxOf(0.0, amount(block, "margin_bottom")).dp,
                )
            else Modifier,
        )
        .then(
            if (
                amount(block, "margin_horizontal") >= 0.0 || amount(block, "margin_vertical") >= 0.0
            )
                Modifier.padding(
                    horizontal = maxOf(0.0, amount(block, "margin_horizontal")).dp,
                    vertical = maxOf(0.0, amount(block, "margin_vertical")).dp,
                )
            else Modifier,
        )
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
fun UiScope.fillModifier(block: UiBlock): Modifier {
    return Modifier.then(if (flag(block, "fill_max_size")) Modifier.fillMaxSize() else Modifier)
        .then(
            if (flag(block, "fill_max_height")) Modifier.fillMaxHeight()
            else if (amount(block, "fill_height") >= 0.0)
                Modifier.fillMaxHeight(amount(block, "fill_height").toFloat())
            else Modifier,
        )
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
fun UiScope.scrollModifier(block: UiBlock): Modifier {
    return Modifier.then(
            if (word(block, "scroll") == "vertical")
                Modifier.verticalScroll(
                    if (block.attr("scroll_name") == null) rememberScrollState()
                    else run.scroll(word(block, "scroll_name")),
                )
            else Modifier,
        )
        .then(
            if (word(block, "scroll") == "horizontal")
                Modifier.horizontalScroll(rememberScrollState())
            else Modifier,
        )
        .then(
            if (word(block, "scroll_x") != "")
                Modifier.horizontalScroll(run.scroll(word(block, "scroll_x")))
            else Modifier,
        )
        .then(
            if (word(block, "scroll_y") != "")
                Modifier.verticalScroll(run.scroll(word(block, "scroll_y")))
            else Modifier,
        )
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
fun UiScope.sizeModifier(block: UiBlock): Modifier {
    return Modifier.then(
            if (word(block, "wrap_content_width") == "center")
                Modifier.wrapContentWidth(Alignment.CenterHorizontally)
            else Modifier,
        )
        .then(
            if (word(block, "wrap_content_height") == "center")
                Modifier.wrapContentHeight(Alignment.CenterVertically)
            else Modifier,
        )
        .then(
            if (word(block, "width_in_max") == "expanded")
                Modifier.widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)
            else if (amount(block, "width_in_max") >= 0.0)
                Modifier.widthIn(max = amount(block, "width_in_max").dp)
            else Modifier,
        )
        .then(
            if (flag(block, "fill_max_width")) Modifier.fillMaxWidth()
            else if (amount(block, "fill_width") >= 0.0)
                Modifier.fillMaxWidth(amount(block, "fill_width").toFloat())
            else Modifier,
        )
        .then(
            if (amount(block, "width") >= 0.0) Modifier.width(amount(block, "width").dp)
            else Modifier,
        )
        .then(
            if (amount(block, "height") >= 0.0) Modifier.height(amount(block, "height").dp)
            else Modifier,
        )
        .then(
            if (amount(block, "aspect_ratio") > 0.0)
                Modifier.aspectRatio(amount(block, "aspect_ratio").toFloat())
            else Modifier,
        )
        .then(
            if (amount(block, "size") >= 0.0) Modifier.size(amount(block, "size").dp) else Modifier,
        )
        .then(if (flag(block, "nav_bars_padding")) Modifier.navigationBarsPadding() else Modifier)
        .then(if (flag(block, "ime_padding")) Modifier.imePadding() else Modifier)
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
fun UiScope.lookModifier(block: UiBlock): Modifier {
    val shimmer =
        if (flag(block, "shimmer") || block.attr("pulse") != null) {
            val transition = rememberInfiniteTransition()
            val glow by
                transition.animateFloat(
                    initialValue = if (flag(block, "shimmer")) 0.4f else 0.3f,
                    targetValue = 1f,
                    animationSpec =
                        infiniteRepeatable(
                            tween(
                                durationMillis = if (flag(block, "shimmer")) 700 else 600,
                                delayMillis =
                                    if (block.attr("pulse") == null) 0
                                    else amount(block, "pulse").toInt() * 200,
                            ),
                            RepeatMode.Reverse,
                        ),
                )
            glow
        } else {
            1f
        }
    return Modifier.then(
            if (block.attr("offset_x") == null && block.attr("offset_y") == null) Modifier
            else
                Modifier.offset(
                    x = moving(block, (if (block.attr("offset_x") == null) 0.0 else amount(block, "offset_x")).toFloat()).dp,
                    y = moving(block, (if (block.attr("offset_y") == null) 0.0 else amount(block, "offset_y")).toFloat()).dp,
                ),
        )
        .then(
            if (amount(block, "alpha") >= 0.0) Modifier.alpha(moving(block, amount(block, "alpha").toFloat()))
            else Modifier,
        )
        .then(
            // rotate = degrees turns the part about its centre, clockwise, as Compose's rotationZ does.
            if (block.attr("rotate") == null) Modifier
            else {
                val turn = moving(block, amount(block, "rotate").toFloat())
                Modifier.graphicsLayer { rotationZ = turn }
            },
        )
        .then(
            if (block.attr("scale") == null) Modifier
            else {
                val scale = moving(block, amount(block, "scale").toFloat())
                Modifier.graphicsLayer {
                    scaleX = scale
                    scaleY = scale
                }
            },
        )
        .then(
            if (amount(block, "blur") >= 0.0) Modifier.blur(amount(block, "blur").dp) else Modifier,
        )
        .then(if (shimmer < 1f) Modifier.alpha(shimmer) else Modifier)
        .then(
            if (word(block, "shape") != "") Modifier.clip(shapeOf(word(block, "shape")))
            else Modifier,
        )
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
fun UiScope.surfaceModifier(block: UiBlock): Modifier {
    return Modifier.then(
            if (block.attr("into_y") == null) Modifier
            else
                Modifier.onGloballyPositioned {
                    val y = it.positionInParent().y.toDouble()
                    val into = word(block, "into_y")
                    if (into != "" && run.values[into] != y) run.values[into] = y
                },
        )
        .then(
            if (word(block, "background") != "")
                Modifier.background(movingColor(block, colorOf(word(block, "background"))))
            else Modifier,
        )
        .then(
            // A gradient that cannot be worked out, or has fewer than the two colours a gradient is made of, is none.
            if (words(block, "gradient").size < 2) Modifier
            else
                Modifier.background(
                    Brush.linearGradient(
                        words(block, "gradient").map { movingColor(block, colorOf(it)) },
                    ),
                ),
        )
        .then(
            if (amount(block, "border") >= 0.0)
                Modifier.border(
                    amount(block, "border").dp,
                    colorOf(word(block, "border_color")),
                    if (word(block, "shape") == "") RectangleShape
                    else shapeOf(word(block, "shape")),
                )
            else Modifier,
        )
}

val SIDE_MARGINS = listOf("margin_top", "margin_bottom", "margin_start", "margin_end")

val SIDE_PADDINGS = listOf("padding_top", "padding_bottom", "padding_start", "padding_end")
