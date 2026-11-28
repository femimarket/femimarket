@file:OptIn(ExperimentalMaterial3ExpressiveApi::class)

package market.femi.ui

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.updateTransition
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.MotionScheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameMillis
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.rotate
import androidx.compose.ui.graphics.drawscope.scale
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.materialkolor.rememberDynamicColorScheme
import kotlin.math.abs
import kotlin.math.cos
import kotlin.math.sin
import kotlin.random.Random
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

/** A URL that answered 404: there is no screen at that address. */
class UiNotFound(val text: String) : Exception("404 $text")

/** Whether the device asks for less motion: the 404 page then fades in and holds still. */
@Composable expect fun reduceMotion(): Boolean

// The framework's page for a route whose URL answered 404. The lost page is a character: a sheet of paper with
// eyes and a torch, wandering the screen looking for itself; it blinks, peers, shrugs, jumps when tapped, and waves
// and runs off when Go home is pressed, and only then does home open. Behind it a gradient in the app's colours
// drifts very slowly across the whole screen. The 404 lands on an expressive spring, then the words arrive. With
// reduced motion everything fades in and stays still.
@Composable
fun Error404(state: State, route: UiRoute, modifier: Modifier = Modifier) {
    MaterialTheme(
        colorScheme = rememberDynamicColorScheme(seedColor = MaterialTheme.colorScheme.primary, isDark = isSystemInDarkTheme()),
        motionScheme = MotionScheme.expressive(),
    ) {
        val still = reduceMotion()
        var clock by remember { mutableLongStateOf(0L) }
        LaunchedEffect(still) { if (!still) while (true) withFrameMillis { clock = it } }
        // The entrance: the 404 drops in with an overshoot, then title, line and buttons rise in, 90 ms apart. It is
        // postponed until the 404 has been drawn once, since that first draw is slow and would swallow the drop.
        val hero = remember { Animatable(if (still) 1f else 0f) }
        val parts = remember { List(3) { Animatable(if (still) 1f else 0f) } }
        var drawn by remember { mutableStateOf(false) }
        LaunchedEffect(drawn) {
            if (still || !drawn) return@LaunchedEffect
            launch { hero.animateTo(1f, spring(dampingRatio = 0.45f, stiffness = Spring.StiffnessLow)) }
            parts.forEachIndexed { index, part ->
                launch {
                    delay(250L + 90L * index)
                    part.animateTo(1f, spring(dampingRatio = 0.8f, stiffness = Spring.StiffnessMediumLow))
                }
            }
        }
        // Leaving: the page waves and runs off, then home opens.
        var leaving by remember { mutableStateOf(false) }
        val scope = rememberCoroutineScope()
        val goHome: () -> Unit = {
            if (still) state.nav.navigateTo(UiRoute("", 0, ""))
            else if (!leaving) {
                leaving = true
                scope.launch {
                    delay(1100)
                    state.nav.navigateTo(UiRoute("", 0, ""))
                }
            }
        }
        val glowA = MaterialTheme.colorScheme.primaryContainer
        val glowB = MaterialTheme.colorScheme.tertiaryContainer
        val ground = MaterialTheme.colorScheme.surface
        Surface(modifier.fillMaxSize(), color = ground) {
            Box(Modifier.fillMaxSize()) {
                // The whole screen breathes: two soft glows drift side to side and up and down over 20 seconds.
                Canvas(Modifier.fillMaxSize().clearAndSetSemantics {}) {
                    val t = clock / 20000f * 2 * kotlin.math.PI.toFloat()
                    val r = maxOf(size.width, size.height) * 0.7f
                    val a = Offset(size.width * (0.3f + 0.12f * sin(t)), size.height * (0.3f + 0.08f * cos(t)))
                    val b = Offset(size.width * (0.75f - 0.1f * cos(t * 0.8f)), size.height * (0.75f + 0.08f * sin(t * 0.8f)))
                    drawCircle(Brush.radialGradient(listOf(glowA.copy(alpha = 0.55f), Color.Transparent), a, r), r, a)
                    drawCircle(Brush.radialGradient(listOf(glowB.copy(alpha = 0.45f), Color.Transparent), b, r), r, b)
                }
                Column(
                    Modifier.fillMaxSize().padding(24.dp).padding(bottom = 48.dp),
                    verticalArrangement = Arrangement.Center,
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Text(
                        "404",
                        fontSize = 112.sp,
                        fontWeight = FontWeight.Black,
                        letterSpacing = (-4).sp,
                        color = MaterialTheme.colorScheme.primary,
                        modifier = Modifier.clearAndSetSemantics {}.drawWithContent { drawContent(); drawn = true }.graphicsLayer {
                            alpha = hero.value.coerceIn(0f, 1f)
                            translationY = (1 - hero.value) * -80.dp.toPx()
                            scaleX = 0.8f + 0.2f * hero.value
                            scaleY = 0.8f + 0.2f * hero.value
                        },
                    )
                    LostPage(clock, still, leaving, Modifier.fillMaxWidth().widthIn(max = 640.dp).height(170.dp))
                    Column(
                        Modifier.widthIn(max = 480.dp),
                        horizontalAlignment = Alignment.CenterHorizontally,
                        verticalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        Text(
                            "Page not found",
                            style = MaterialTheme.typography.headlineMedium,
                            modifier = Modifier.semantics { heading() }.rise(parts[0].value),
                        )
                        Text(
                            "This page wandered off. The link may be old or mistyped.",
                            style = MaterialTheme.typography.bodyLarge,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                            textAlign = TextAlign.Center,
                            modifier = Modifier.rise(parts[1].value),
                        )
                        Row(
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            modifier = Modifier.padding(top = 14.dp).rise(parts[2].value),
                        ) {
                            if (state.nav.backStack.size > 1)
                                OutlinedButton(onClick = { state.nav.goBack() }, shapes = ButtonDefaults.shapes()) { Text("Go back") }
                            Button(onClick = goHome, shapes = ButtonDefaults.shapes()) { Text("Go home") }
                        }
                    }
                }
            }
        }
    }
}

// A part of the entrance: `shown` 0 is 24 dp low and clear, 1 in place.
private fun Modifier.rise(shown: Float): Modifier = graphicsLayer {
    alpha = shown.coerceIn(0f, 1f)
    translationY = (1 - shown) * 24.dp.toPx()
}

// The lost page: a sheet with a folded corner, two eyes and a torch, walking its stage left and right, stopping to
// look around, blinking, now and then shrugging. A tap makes it jump and look at you; `leaving` makes it wave and
// run off the right edge.
@Composable
fun LostPage(clock: Long, still: Boolean, leaving: Boolean, modifier: Modifier) {
    // Paper reads as paper in light and dark alike: the light end of the scheme, with dark ink on it.
    val dark = isSystemInDarkTheme()
    val paper = if (dark) MaterialTheme.colorScheme.inverseSurface else MaterialTheme.colorScheme.surfaceContainerLowest
    val edge = if (dark) MaterialTheme.colorScheme.inverseSurface.copy(alpha = 0.6f) else MaterialTheme.colorScheme.outlineVariant
    val ink = if (dark) MaterialTheme.colorScheme.inverseOnSurface else MaterialTheme.colorScheme.onSurface
    val lineInk = ink.copy(alpha = 0.25f)
    val shadow = MaterialTheme.colorScheme.onSurface
    val torch = MaterialTheme.colorScheme.primary
    val beam = MaterialTheme.colorScheme.tertiary
    // Where it stands, 0 to 1 across the stage, and which way it faces.
    val walk = remember { Animatable(0.5f) }
    var facing by remember { mutableFloatStateOf(1f) }
    var looking by remember { mutableStateOf(false) }
    val jump = remember { Animatable(0f) }
    val shrug = remember { Animatable(0f) }
    val run = remember { Animatable(0f) }
    var faceYou by remember { mutableStateOf(false) }
    val scope = rememberCoroutineScope()
    LaunchedEffect(still) {
        if (still) return@LaunchedEffect
        val random = Random(404)
        while (true) {
            val to = 0.12f + random.nextFloat() * 0.76f
            facing = if (to > walk.value) 1f else -1f
            looking = false
            walk.animateTo(to, tween((abs(to - walk.value) * 4200).toInt() + 300))
            looking = true
            if (random.nextInt(3) == 0) {
                shrug.animateTo(1f, spring(dampingRatio = 0.5f, stiffness = Spring.StiffnessMedium))
                delay(350)
                shrug.animateTo(0f, spring(dampingRatio = 0.7f))
            }
            delay(900L + random.nextInt(900))
        }
    }
    LaunchedEffect(leaving) {
        if (!leaving) return@LaunchedEffect
        faceYou = false
        facing = 1f
        delay(450)
        run.animateTo(1f, tween(650))
    }
    // One transition moves every part of its pose together, so nothing changes in a single frame: the turn squeezes
    // the sheet thin and opens it the other way, the tilt settles on a spring, the step bounce dies away, the beam
    // fades, the eyes glide, the wave hand rises.
    val pose = updateTransition(Pose(facing, !still && !looking && !leaving, faceYou, leaving), label = "pose")
    val turn by pose.animateFloat({ tween(260) }, label = "turn") { it.facing }
    val tilt by pose.animateFloat({ spring(dampingRatio = 0.5f, stiffness = Spring.StiffnessLow) }, label = "tilt") { if (it.moving) 6f * it.facing else 0f }
    val stride by pose.animateFloat({ tween(220) }, label = "stride") { if (it.moving) 1f else 0f }
    val lit by pose.animateFloat({ tween(180) }, label = "beam") { if (!it.faceYou && !it.leaving) 1f else 0f }
    val you by pose.animateFloat({ spring(dampingRatio = 0.8f, stiffness = Spring.StiffnessMediumLow) }, label = "you") { if (it.faceYou) 1f else 0f }
    val peer by pose.animateFloat({ tween(250) }, label = "peer") { if (!it.moving && !it.faceYou && !it.leaving) 1f else 0f }
    val wave by pose.animateFloat({ spring(dampingRatio = 0.6f, stiffness = Spring.StiffnessMediumLow) }, label = "wave") { if (it.leaving) 1f else 0f }
    Canvas(
        modifier.clearAndSetSemantics {}.pointerInput(still) {
            detectTapGestures {
                if (still) return@detectTapGestures
                scope.launch {
                    faceYou = true
                    jump.snapTo(0f)
                    jump.animateTo(1f, tween(170))
                    jump.animateTo(0f, spring(dampingRatio = 0.35f, stiffness = Spring.StiffnessMediumLow))
                    delay(600)
                    faceYou = false
                }
            }
        },
    ) {
        val u = size.height / 170f
        val t = clock / 1000f
        val bob = abs(sin(t * 9f)) * 6 * u * stride
        val x = size.width * walk.value + run.value * size.width
        val ground = size.height - 18 * u
        val w = 74 * u
        val h = 96 * u
        val left = x - w / 2
        val top = ground - h - bob - jump.value * 46 * u
        val waving = wave * (1 - run.value)
        val lean = tilt + waving * (-8f + 16f * abs(sin(t * 12f)))
        // Its shadow on the ground, smaller as it leaves the ground.
        drawOval(shadow.copy(alpha = 0.14f), Offset(x - w * 0.45f * (1 - jump.value * 0.4f), ground - 4 * u), Size(w * 0.9f * (1 - jump.value * 0.4f), 8 * u))
        rotate(lean, Offset(x, ground - h / 2)) {
            // Drawn facing right; the turn mirrors it, passing through edge-on.
            scale(turn, 1f, Offset(x, ground - h / 2)) {
                // The torch's beam, ahead of it, swinging a little.
                if (lit > 0.01f) {
                    val swing = if (still) 0f else sin(t * 1.6f) * 0.12f
                    val from = Offset(x + w * 0.55f, top + h * 0.62f)
                    val beamPath = Path().apply {
                        moveTo(from.x, from.y)
                        lineTo(from.x + 150 * u, from.y + (-60 + swing * 200) * u)
                        lineTo(from.x + 150 * u, from.y + (40 + swing * 200) * u)
                        close()
                    }
                    drawPath(beamPath, Brush.horizontalGradient(listOf(beam.copy(alpha = 0.35f * lit), Color.Transparent), from.x, from.x + 150 * u))
                }
                // The sheet, its folded corner and three lines.
                val fold = 18 * u
                val sheet = Path().apply {
                    moveTo(left, top + 8 * u)
                    quadraticTo(left, top, left + 8 * u, top)
                    lineTo(left + w - fold, top)
                    lineTo(left + w, top + fold)
                    lineTo(left + w, top + h - 8 * u)
                    quadraticTo(left + w, top + h, left + w - 8 * u, top + h)
                    lineTo(left + 8 * u, top + h)
                    quadraticTo(left, top + h, left, top + h - 8 * u)
                    close()
                }
                drawPath(sheet, paper)
                drawPath(sheet, edge, style = Stroke(2 * u))
                drawPath(Path().apply { moveTo(left + w - fold, top); lineTo(left + w - fold, top + fold); lineTo(left + w, top + fold); close() }, edge)
                for (row in 0 until 3)
                    drawLine(lineInk, Offset(left + 14 * u, top + (58 + row * 11) * u), Offset(left + w - (14 + row * 8) * u, top + (58 + row * 11) * u), 4 * u, StrokeCap.Round)
                // The eyes: they look ahead, up while it peers, or at you; a blink closes and opens them over 140 ms.
                val phase = clock % 3700
                val blink = if (still || phase >= 140) 1f else 0.12f + 0.88f * abs(phase - 70) / 70f
                val look = Offset(3.5f * u * (1 - you), -2 * u * peer + 2 * u * you)
                for (side in listOf(-1f, 1f)) {
                    val eye = Offset(x + side * 14 * u, top + 32 * u + shrug.value * -4 * u)
                    scale(1f, blink, eye) {
                        drawOval(Color.White, eye - Offset(8 * u, 10 * u), Size(16 * u, 20 * u))
                        drawCircle(ink, 4.5f * u, eye + look)
                    }
                    drawOval(ink.copy(alpha = 0.5f), eye - Offset(8 * u, 10 * u), Size(16 * u, 20 * u), style = Stroke(1.5f * u))
                }
                // A small worried mouth, higher when it shrugs.
                translate(top = shrug.value * -3 * u) {
                    drawArc(ink, 200f, 140f, false, Offset(x - 6 * u, top + 46 * u), Size(12 * u, 8 * u), style = Stroke(2 * u, cap = StrokeCap.Round))
                }
                // The torch in its front hand, rising to wave as it leaves.
                val front = Offset(x + w * 0.55f, top + h * 0.62f)
                val up = Offset(x + w * 0.62f, top + 10 * u)
                val hand = front + (up - front) * waving
                drawLine(torch, hand - Offset(14 * u, 0f), hand, 9 * u, StrokeCap.Round)
                drawCircle(beam, 4 * u, hand)
                // Shrug: two little marks either side.
                if (shrug.value > 0.05f)
                    for (side in listOf(-1f, 1f))
                        drawLine(edge.copy(alpha = shrug.value), Offset(x + side * (w / 2 + 8 * u), top + 18 * u), Offset(x + side * (w / 2 + 16 * u), top + 10 * u), 3 * u, StrokeCap.Round)
            }
        }
    }
}

// The lost page's pose: which way it faces, whether it walks, looks at you, or is leaving.
private data class Pose(val facing: Float, val moving: Boolean, val faceYou: Boolean, val leaving: Boolean)
