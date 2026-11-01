package market.femi.ui

import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.material3.SnackbarHostState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.UriHandler
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
import kotlinx.io.IOException
import kotlinx.serialization.json.JsonElement

class UiRun(val state: State, val name: String, val a: Long, val b: String) {
    var given: List<UiNode> = emptyList()
    val values = mutableStateMapOf<String, Any?>()
    val records = HashMap<String, UiRecord>()
    var tree by mutableStateOf<UiBlock?>(null)
    var loaded by mutableStateOf(false)
    val lists = HashMap<String, LazyListState>()
    val scrolls = HashMap<String, ScrollState>()
    val boxes = HashMap<Int, Pair<Double, Double>>()
    val snackbar = SnackbarHostState()
    var density = 1f
    lateinit var uriHandler: UriHandler
    lateinit var frameScope: CoroutineScope

    val scope: UiScope
        get() = UiScope(this, emptyMap())

    fun list(name: String): LazyListState {
        val found = lists[name]
        if (found == null) error("no lazy_column named $name")
        return found
    }

    fun scroll(name: String): ScrollState = scrolls.getOrPut(name) { ScrollState(0) }

    fun fire(block: UiBlock, locals: Map<String, Any?>) {
        val scope = UiScope(this, locals)
        if (scope.setOnly(block.body)) {
            try {
                scope.stepsNow(block.body)
                keep()
            } catch (e: IllegalStateException) {
                state.logger.e(e) { "[UiScreen] ${e.message}" }
                values["error"] = e.message ?: e.toString()
            } catch (e: IllegalArgumentException) {
                state.logger.e(e) { "[UiScreen] ${e.message}" }
                values["error"] = e.message ?: e.toString()
            } catch (e: NoSuchElementException) {
                state.logger.e(e) { "[UiScreen] ${e.message}" }
                values["error"] = e.message ?: e.toString()
            } catch (e: IOException) {
                state.logger.e(e) { "[UiScreen] ${e.message}" }
                values["error"] = e.message ?: e.toString()
            }
            return
        }
        val busy = block.attr("busy")
        val flag = if (busy == null) "" else block.literal("busy")
        if (flag.isNotEmpty()) {
            if (values[flag] == true) return
            values[flag] = true
        }
        state.scope.launch { perform(block, locals) }
    }

    suspend fun perform(block: UiBlock, locals: Map<String, Any?>) {
        val scope = UiScope(this, locals)
        val busy = block.attr("busy")
        val flag = if (busy == null) "" else block.literal("busy")
        values["error"] = ""
        values["error_status"] = 0.0
        // A new action's answer replaces the last action's snackbar: one message on screen at a time.
        snackbar.currentSnackbarData?.dismiss()
        try {
            if (flag.isNotEmpty()) values[flag] = true
            try {
                scope.steps(block.body)
            } finally {
                if (flag.isNotEmpty()) values[flag] = false
            }
            keep()
        } catch (e: CancellationException) {
            throw e
        } catch (e: IllegalStateException) {
            state.logger.e(e) { "[UiScreen] ${e.message}" }
            values["error"] = e.message ?: e.toString()
        } catch (e: IllegalArgumentException) {
            state.logger.e(e) { "[UiScreen] ${e.message}" }
            values["error"] = e.message ?: e.toString()
        } catch (e: NoSuchElementException) {
            state.logger.e(e) { "[UiScreen] ${e.message}" }
            values["error"] = e.message ?: e.toString()
        } catch (e: IOException) {
            state.logger.e(e) { "[UiScreen] ${e.message}" }
            values["error"] = e.message ?: e.toString()
        }
    }

    fun localKey(kept: UiBlock): String =
        if (kept.attr("key") == null) "ui.$name.${kept.label}"
        else text(scope.eval(kept.required("key")))

    fun keep() {
        val screen = tree
        if (screen == null) return
        for (kept in screen.blocks("state")) if (
            kept.attr("local") != null && truth(scope.eval(kept.required("local")))
        ) {
            val key = localKey(kept)
            if (kept.attr("each") == null) {
                state.kv.putString(
                    key,
                    AppJson.encodeToString(
                        JsonElement.serializer(),
                        uiJsonExpr(scope.literal(values[kept.label])),
                    ),
                )
            } else {
                val field = text(scope.eval(kept.required("each")))
                val items = scope.list(values[kept.label])
                val itemKeys = items.map { "$key.${text(scope.get(it, field))}" }
                for (stored in
                    state.kv.keys.filter { it.startsWith("$key.") && it !in itemKeys }) state.kv
                    .remove(stored)
                for (position in items.indices) state.kv.putString(
                    itemKeys[position],
                    AppJson.encodeToString(
                        JsonElement.serializer(),
                        uiJsonExpr(scope.literal(items[position])),
                    ),
                )
                state.kv.remove(key)
            }
        }
    }

    fun reread(screen: UiBlock) {
        for (kept in screen.blocks("state")) if (
            kept.attr("local") != null && truth(scope.eval(kept.required("local")))
        ) {
            val key = localKey(kept)
            val saved = state.kv.getStringOrNull(key)
            if (kept.attr("each") == null) {
                if (saved != null)
                    values[kept.label] = scope.eval(uiExpr(AppJson.parseToJsonElement(saved)))
            } else {
                val items = ArrayList<Any?>()
                if (saved != null)
                    items.addAll(scope.list(scope.eval(uiExpr(AppJson.parseToJsonElement(saved)))))
                for (stored in state.kv.keys.filter { it.startsWith("$key.") }) {
                    val item = state.kv.getStringOrNull(stored)
                    if (item == null) error("$stored is listed but not saved")
                    items.add(scope.eval(uiExpr(AppJson.parseToJsonElement(item))))
                }
                if (saved != null || items.isNotEmpty()) values[kept.label] = items
            }
        }
    }

    suspend fun open() {
        val screen = readScreen()
        if (screen.kind != "screen") error("the file of $name does not hold a screen")
        applySeed(screen)
        for (declared in screen.blocks("record")) records[declared.label] = uiRecord(declared)
        seedValues(screen)
        applyGiven()
        tree = screen
        for (load in screen.blocks("load")) scope.steps(load.body)
    }

}

/** Counts `reopen` steps: each one opens the drawn screens again, as after a login. */
