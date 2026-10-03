package market.femi.ui

import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.UriHandler
import io.ktor.client.request.get
import io.ktor.client.statement.readRawBytes
import io.ktor.http.isSuccess
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock
import kotlinx.serialization.json.JsonElement
import market.femi.AppJson
import market.femi.NAMESPACE_CARE
import market.femi.State
import market.femi.models.UserListIdRef
import market.femi.services.UiService

class UiRun(val state: State, val name: String, val a: Long, val b: String) {
    val namespace = NAMESPACE_CARE
    var database = ""
    var user = UserListIdRef(ByteArray(0))
    var given: List<UiNode> = emptyList()
    val values = mutableStateMapOf<String, Any?>()
    var tree by mutableStateOf<UiBlock?>(null)
    var loaded by mutableStateOf(false)
    var screenId = 0L
    var instanceAssetId = 0L
    val lists = HashMap<String, LazyListState>()
    val scrolls = HashMap<String, ScrollState>()
    val boxes = HashMap<Int, Pair<Double, Double>>()
    val saving = Mutex()
    val snackbar = SnackbarHostState()
    var density = 1f
    lateinit var uriHandler: UriHandler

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
            } catch (e: Exception) {
                state.log.e(e) { "[UiScreen] ${e.message}" }
                values["error"] = e.toString()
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
        try {
            if (flag.isNotEmpty()) values[flag] = true
            try {
                scope.steps(block.body)
            } finally {
                if (flag.isNotEmpty()) values[flag] = false
            }
            keep()
            save()
        } catch (e: CancellationException) {
            throw e
        } catch (e: Exception) {
            state.log.e(e) { "[UiScreen] ${e.message}" }
            values["error"] = e.toString()
        }
    }

    fun localKey(kept: UiBlock): String = if (kept.attr("key") == null) "ui.$name.${kept.label}" else text(scope.eval(kept.required("key")))

    fun keep() {
        val screen = tree
        if (screen == null) return
        for (kept in screen.blocks("state")) if (kept.attr("local") != null && truth(scope.eval(kept.required("local")))) {
            val key = localKey(kept)
            if (kept.attr("each") == null) {
                state.kv.putString(key, AppJson.encodeToString(JsonElement.serializer(), uiJsonExpr(scope.literal(values[kept.label]))))
            } else {
                val field = text(scope.eval(kept.required("each")))
                val items = scope.list(values[kept.label])
                val itemKeys = items.map { "$key.${text(scope.get(it, field))}" }
                for (stored in state.kv.keys.filter { it.startsWith("$key.") && it !in itemKeys }) state.kv.remove(stored)
                for (position in items.indices) state.kv.putString(itemKeys[position], AppJson.encodeToString(JsonElement.serializer(), uiJsonExpr(scope.literal(items[position]))))
                state.kv.remove(key)
            }
        }
    }

    fun reread(screen: UiBlock) {
        for (kept in screen.blocks("state")) if (kept.attr("local") != null && truth(scope.eval(kept.required("local")))) {
            val key = localKey(kept)
            val saved = state.kv.getStringOrNull(key)
            if (kept.attr("each") == null) {
                if (saved != null) values[kept.label] = scope.eval(uiExpr(AppJson.parseToJsonElement(saved)))
            } else {
                val items = ArrayList<Any?>()
                if (saved != null) items.addAll(scope.list(scope.eval(uiExpr(AppJson.parseToJsonElement(saved)))))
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
        val handedId = name.toLongOrNull()
        screenId = if (handedId == null) state.nav.hclFileId("screen", name) else handedId
        val screen = state.nav.hclFile(screenId)
        if (screen.kind != "screen") error("the file of $name does not hold a screen")
        val seed = screen.attr("seed")
        if (seed != null) {
            val word = text(scope.eval(seed))
            if (!(word.startsWith("#") && word.length == 7)) error("$name has seed $word; a seed is a #rrggbb colour")
            state.theme.uiSeeds[name] = Color(("FF" + word.substring(1)).toLong(16))
        }
        values["error"] = ""
        values["me"] = 0.0
        val args = screen.blocks("arg")
        if (args.size > 2) error("$name has ${args.size} args; a screen has at most two")
        if (args.size > 0) values[args[0].label] = a.toDouble()
        if (args.size > 1) values[args[1].label] = 0.0
        for (kept in screen.blocks("state")) values[kept.label] = scope.eval(kept.required("value"))
        reread(screen)
        given = if (b.isEmpty()) emptyList() else uiBody(AppJson.parseToJsonElement(state.uiService.hclToAst(namespace = namespace, bytes = b.encodeToByteArray()).decodeToString()))
        for (line in given) {
            if (line !is UiAttr) error("the second argument of $name holds a block at line ${line.line}, not a name = value line")
            values[line.name] = scope.eval(line.expr)
        }
        tree = screen
        for (load in screen.blocks("load")) scope.steps(load.body)
        save()
    }

    suspend fun attach(store: String, found: UserListIdRef) {
        val screen = tree
        if (screen == null) error("$name logs in before its screen is read")
        if (found.size > 0) {
            database = store
            user = found
            val me = found.id().toLong()
            values["me"] = me.toDouble()
            val instances = state.uiService.listInstance(
                namespace = database,
                userId = me,
                screenId = screenId,
                argA = a.toULong(),
                ops = UiService.ListInstance.OPS_USER_ID_EQ or UiService.ListInstance.OPS_SCREEN_ID_EQ or UiService.ListInstance.OPS_ARG_A_EQ,
            )
            if (instances.size > 1) error("${instances.size} instances of $name for the same user and first argument")
            if (instances.size == 1) {
                instanceAssetId = instances.assetId(0).toLong()
                val instanceFile = state.http.client.get("${state.kv.apiUrl}/$database/$instanceAssetId.txt")
                if (!instanceFile.status.isSuccess()) error("the instance's file $instanceAssetId.txt answered ${instanceFile.status}")
                val saved = uiBody(AppJson.parseToJsonElement(state.uiService.hclToAst(namespace = database, bytes = instanceFile.readRawBytes()).decodeToString()))
                if (saved.size != 1) error("instance asset $instanceAssetId of $name holds ${saved.size} blocks, not one screen")
                val held = saved[0]
                if (held is UiBlock && held.blocks("arg").all { number(scope.eval(it.required("value"))) == number(values[it.label]) }) for (restored in held.blocks("state")) if (given.none { it is UiAttr && it.name == restored.label } && screen.blocks("state").none { it.label == restored.label && it.attr("local") != null && truth(scope.eval(it.required("local"))) }) values[restored.label] = scope.eval(restored.required("value"))
            }
        }
    }

    suspend fun save() = saving.withLock {
        val screen = tree
        if (screen != null && database.isNotEmpty()) {
            val me = user.id().toLong()
            val hcl = state.uiService.astToHcl(namespace = database, bytes = AppJson.encodeToString(JsonElement.serializer(), uiJson(scope.instance(listOf(screen)))).encodeToByteArray())
            if (instanceAssetId != 0L) {
                state.assetService.updateListFile(namespace = database, id = instanceAssetId, bytes = hcl)
            } else {
                val file = state.assetService.createListFile(namespace = database, bytes = hcl)
                val created = state.uiService.createListInstance(namespace = database, userId = me, screenId = screenId, argA = a.toULong(), assetId = file.id(0).toLong())
                instanceAssetId = created.assetId(0).toLong()
                if (instanceAssetId != file.id(0).toLong()) state.assetService.updateListFile(namespace = database, id = instanceAssetId, bytes = hcl)
            }
        }
    }
}

@Composable
fun UiScreen(state: State, name: String, a: Long, b: String) {
    val run = remember(name, a, b) { UiRun(state, name, a, b) }
    LaunchedEffect(run) {
        try {
            run.open()
        } catch (e: Exception) {
            state.log.e(e) { "[UiScreen] ${e.message}" }
            run.values["error"] = e.toString()
        }
        run.loaded = true
    }
    LaunchedEffect(run, state.nav.backStack.size) {
        val screen = run.tree
        if (run.loaded && screen != null) run.reread(screen)
    }
    run.density = LocalDensity.current.density
    run.uriHandler = LocalUriHandler.current
    val tree = run.tree
    if (tree == null) {
        val error = run.values["error"]
        if (error is String && error.isNotEmpty()) Text(error, color = MaterialTheme.colorScheme.error)
    } else {
        UiDrawBlock(run.scope, tree)
    }
}
