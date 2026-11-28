package market.femi.ui

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.LocalUriHandler
import kotlinx.coroutines.CancellationException
import kotlinx.io.IOException

val uiReopens = mutableIntStateOf(0)

@Composable
fun UiScreen(state: State, name: String, a: Long, b: String, modifier: Modifier = Modifier) {
    val unauthorized = state.nav.unauthorized[UiRoute(name, a, b)]
    if (unauthorized != null) {
        Error401(state, UiRoute(name, a, b), unauthorized, modifier)
        return
    }
    if (state.nav.notFound[UiRoute(name, a, b)] != null) {
        Error404(state, UiRoute(name, a, b), modifier)
        return
    }
    val run = remember(name, a, b, uiReopens.intValue) { UiRun(state, name, a, b) }
    LaunchedEffect(run) {
        try {
            run.open()
        } catch (e: CancellationException) {
            throw e
        } catch (e: UiUnauthorized) {
            state.nav.unauthorized[UiRoute(name, a, b)] = e.text
        } catch (e: UiNotFound) {
            state.nav.notFound[UiRoute(name, a, b)] = e.text
        } catch (e: IllegalStateException) {
            state.logger.e(e) { "[UiScreen] ${e.message}" }
            run.values["error"] = e.message ?: e.toString()
        } catch (e: IllegalArgumentException) {
            state.logger.e(e) { "[UiScreen] ${e.message}" }
            run.values["error"] = e.message ?: e.toString()
        } catch (e: NoSuchElementException) {
            state.logger.e(e) { "[UiScreen] ${e.message}" }
            run.values["error"] = e.message ?: e.toString()
        } catch (e: IOException) {
            state.logger.e(e) { "[UiScreen] ${e.message}" }
            run.values["error"] = e.message ?: e.toString()
        }
        run.loaded = true
    }
    LaunchedEffect(run, state.nav.backStack.size) {
        val screen = run.tree
        if (run.loaded && screen != null) run.reread(screen)
    }
    run.density = LocalDensity.current.density
    run.uriHandler = LocalUriHandler.current
    run.clipboard = LocalClipboardManager.current
    run.frameScope = rememberCoroutineScope()
    val tree = run.tree
    if (tree == null) {
        val error = run.values["error"]
        if (error is String && error.isNotEmpty())
            Text(error, modifier = modifier, color = MaterialTheme.colorScheme.error)
        else LinearProgressIndicator(modifier = modifier.fillMaxWidth())
    } else {
        UiDrawBlock(run.scope, tree, modifier)
    }
}
