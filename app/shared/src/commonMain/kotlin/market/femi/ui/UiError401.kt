package market.femi.ui

import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import com.materialkolor.rememberDynamicColorScheme

/** A URL that still answers 401 after the login dialog, with the answer's text. */
class UiUnauthorized(val text: String) : Exception("401 $text")

// The framework's page for a route whose URL answered 401: a padlock whose shackle lifts while a key slides to it,
// the answer's text, Go back when there is a page to go back to, and Try again, which asks the URL again.
@Composable
fun Error401(state: State, route: UiRoute, text: String, modifier: Modifier = Modifier) {
    MaterialTheme(colorScheme = rememberDynamicColorScheme(seedColor = MaterialTheme.colorScheme.primary, isDark = isSystemInDarkTheme())) {
        Scaffold(modifier) { padding ->
            Column(
                Modifier.fillMaxSize().padding(padding).padding(24.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp, Alignment.CenterVertically),
                horizontalAlignment = Alignment.CenterHorizontally,
            ) {
                Padlock(Modifier.size(200.dp))
                Spacer(Modifier.height(8.dp))
                Text("Log in to continue", style = MaterialTheme.typography.headlineSmall)
                if (text.isNotEmpty())
                    Text(text, style = MaterialTheme.typography.bodyLarge, color = MaterialTheme.colorScheme.onSurfaceVariant, textAlign = TextAlign.Center)
                Spacer(Modifier.height(8.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    if (state.nav.backStack.size > 1) OutlinedButton(onClick = { state.nav.goBack() }) { Text("Go back") }
                    Button(onClick = { state.nav.unauthorized.remove(route) }) { Text("Try again") }
                }
            }
        }
    }
}

@Composable
fun Padlock(modifier: Modifier) {
    val swing by rememberInfiniteTransition().animateFloat(0f, 1f, infiniteRepeatable(tween(2000, easing = FastOutSlowInEasing), RepeatMode.Reverse))
    val primary = MaterialTheme.colorScheme.primary
    val container = MaterialTheme.colorScheme.primaryContainer
    val onContainer = MaterialTheme.colorScheme.onPrimaryContainer
    val key = MaterialTheme.colorScheme.tertiary
    Canvas(modifier) {
        val u = size.width / 200f
        drawCircle(container.copy(alpha = 0.35f), radius = 96 * u, center = Offset(100 * u, 100 * u))
        val lift = 10 * u * swing
        drawArc(primary, 180f, 180f, false, Offset(62 * u, 40 * u - lift), Size(56 * u, 60 * u), style = Stroke(12 * u, cap = StrokeCap.Round))
        drawRoundRect(primary, Offset(50 * u, 70 * u), Size(80 * u, 70 * u), CornerRadius(14 * u))
        drawCircle(onContainer, 9 * u, Offset(90 * u, 98 * u))
        drawRoundRect(onContainer, Offset(86 * u, 98 * u), Size(8 * u, 22 * u), CornerRadius(4 * u))
        val x = 140 * u + 22 * u * (1 - swing)
        val y = 150 * u
        drawCircle(key, 13 * u, Offset(x + 34 * u, y), style = Stroke(7 * u))
        drawLine(key, Offset(x - 14 * u, y), Offset(x + 21 * u, y), 7 * u, StrokeCap.Round)
        drawLine(key, Offset(x - 10 * u, y), Offset(x - 10 * u, y + 10 * u), 6 * u, StrokeCap.Round)
        drawLine(key, Offset(x, y), Offset(x, y + 8 * u), 6 * u, StrokeCap.Round)
    }
}
