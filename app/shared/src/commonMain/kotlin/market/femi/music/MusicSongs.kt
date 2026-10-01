package market.femi.music

import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.GridItemSpan
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.input.clearText
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.automirrored.filled.ArrowForward
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.icons.filled.Clear
import androidx.compose.material.icons.filled.Favorite
import androidx.compose.material.icons.filled.Pause
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.Search
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.FloatingActionButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.ListItem
import androidx.compose.material3.ListItemDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.AssistChip
import androidx.compose.material3.CenterAlignedTopAppBar
import androidx.compose.material3.DockedSearchBar
import androidx.compose.material3.ExpandedDockedSearchBar
import androidx.compose.material3.ExpandedDockedSearchBarWithGap
import androidx.compose.material3.ExpandedFullScreenSearchBar
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.SearchBar
import androidx.compose.material3.SearchBarDefaults
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.rememberSearchBarState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.window.core.layout.WindowSizeClass
import coil3.compose.AsyncImage
import dev.shivathapaa.logger.api.Log
import femi.app.shared.generated.resources.Res
import femi.app.shared.generated.resources.menu_import_directory
import femi.app.shared.generated.resources.music_select_import
import femi.app.shared.generated.resources.music_select_import_title
import femi.app.shared.generated.resources.music_select_results
import femi.app.shared.generated.resources.music_select_results_title
import femi.app.shared.generated.resources.music_select_search
import femi.app.shared.generated.resources.music_select_add_song
import femi.app.shared.generated.resources.music_select_servers
import femi.app.shared.generated.resources.music_select_title
import femi.app.shared.generated.resources.music_settings_import
import femi.app.shared.generated.resources.music_nav_songs
import femi.app.shared.generated.resources.music_settings_song
import io.github.vinceglb.filekit.FileKit
import io.github.vinceglb.filekit.PlatformFile
import io.github.vinceglb.filekit.dialogs.FileKitType
import io.github.vinceglb.filekit.dialogs.openFilePicker
import io.github.vinceglb.filekit.name
import io.github.vinceglb.filekit.readBytes
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.coroutineScope
import market.femi.ExtractImageRoute
import market.femi.Footer
import market.femi.State
import market.femi.dialogs.HighlightText
import org.jetbrains.compose.resources.painterResource
import org.jetbrains.compose.resources.stringResource
import kotlinx.coroutines.launch
import market.femi.ActiveAudio
import market.femi.ActiveFieldState
import market.femi.ActiveObjectState
import market.femi.ActiveShowState
import market.femi.models.AssetListFileRef
import market.femi.models.Audio
import market.femi.models.Image
import market.femi.models.Video
import market.femi.services.AssetService
import market.femi.services.LogService
import market.femi.services.createRealLogService
import kotlin.collections.plusAssign
import kotlin.math.abs
import kotlin.io.encoding.Base64
import kotlin.uuid.Uuid


class MusicSongsState(
    val state: State,
    private val log: LogService=createRealLogService("SelectAudioDialogState")
) : ActiveShowState(onShow = { state.showMenu.hide() }) {
    val enabled by derivedStateOf {
        state.data.audios.map.isNotEmpty()
    }
    val lyrics = ActiveFieldState()
    val project = ActiveFieldState()
    var audio = ActiveObjectState<Audio>()
    val existingAssetListFileRef = ActiveObjectState<AssetListFileRef>()
    val tooLongPlatformFile = ActiveObjectState<PlatformFile>()
    var renameSelected by mutableStateOf(false)

    fun searchLyrics(text: String="", group:String="") = state.scope.launch {
        lyrics.type(text)
        project.type(group)
        try {
            val audios = state.db.searchAudioLyrics(lyrics.value, project.value)
            state.data.audios.map.clear()
            state.data.audios.map.putAll(audios.associateBy { it.id })
        } catch (e: Exception) {
            Log.e("[audioDialogSearchLyrics] $e")
        }
    }

    fun playAudio(audio: Audio){
        state.audioDialog.audio.select(audio)
        state.play(audio.name)
    }

    fun pauseAudio(){
        state.audio.pause()
        state.audioDialog.audio.clear()
    }

    fun confirm() = state.scope.launch {
        require(audio.value != null) {
            state.log.e {
                "[selectAudio] audio not set"
            }
        }
        state.data.action.isSelectingAudio = true
        try {
            state.data.audio = ActiveAudio(audio.value!!)

            state.data.videos.map.clear()
            state.data.videos.map.putAll(
                state.db.videos(audio.value!!.project).associateBy { it.id }
            )

            state.data.images.map.clear()
            state.data.images.map.putAll(
                state.db.images(audio.value!!.project).associateBy { it.id }
            )

            require(state.data.audio !== null)
        } catch (e: Exception) {
            log.e(e) { "fn=confirm" }
        } finally {
            state.data.action.isSelectingAudio = false
            hide()
        }
    }

    fun addSong() = state.scope.launch {
        if (state.kv.password.isEmpty()) {
            state.nav.openLogin()
            return@launch
        }
        state.isWorking = true
        try {
            val file = FileKit.openFilePicker(type = FileKitType.File("mp3")) ?: return@launch
            upload(file, file.name)
        } catch (e: Exception) {
            state.log.e(e) { "[addSong]" }
            state.errorMessage = e.toString()
        } finally {
            state.isWorking = false
        }
    }

    suspend fun upload(platformFile: PlatformFile, name: String) {
        val sameNameAssetListFileRef = try {
            state.assetService.listFile(name = name, ops = AssetService.ListFile.OPS_NAME_EQ)
        } catch (e: IllegalArgumentException) {
            if (base64SafeUrlFileName(name) != null) tooLongPlatformFile.select(platformFile)
            throw e
        }
        if (sameNameAssetListFileRef.size > 0) {
            existingAssetListFileRef.select(sameNameAssetListFileRef)
            return
        }
        val assetListFileRef = state.assetService.createListFile(name = name, bytes = platformFile.readBytes())
        state.nav.navigateTo(ExtractImageRoute(assetListFileRef.id().toLong()))
    }

    fun uploadRenamed() = state.scope.launch {
        val platformFile = tooLongPlatformFile.value!!
        closeError()
        state.isWorking = true
        try {
            upload(platformFile, base64SafeUrlFileName(platformFile.name)!!)
        } catch (e: Exception) {
            state.log.e(e) { "[uploadRenamed]" }
            state.errorMessage = e.toString()
        } finally {
            state.isWorking = false
        }
    }

    fun closeError() {
        state.errorMessage = null
        tooLongPlatformFile.clear()
        renameSelected = false
    }

    fun continueWithExistingFile() {
        state.nav.navigateTo(ExtractImageRoute(existingAssetListFileRef.value!!.id().toLong()))
        existingAssetListFileRef.clear()
    }

    fun importDirectory() = state.scope.launch {
        state.data.audio = null
        state.isWorking = true
//        isImporting = true
        try {
            runCatching {
                val filenames =
                    state.fs.importDirectory()            // host boundary: user picks a directory; returns its filenames

                println("files $filenames")
                // Read each file's bytes, then its id3 + xmp — in parallel across files AND across the two
                // parsers (mirrors the real handler: files.map { async { … } }.awaitAll()). Each read is
                // isolated so one file's (or one parser's) failure can't sink the others.
                val parsed = coroutineScope {
                    filenames.map { filename ->
                        async {
                            val id3 = async {
                                runCatching { state.readAudioMeta(filename) }.getOrNull()
                            }
//                            val xmp = async {
//                                    runCatching {
//                                        state.meta.readXmp(
//                                            filename
//                                        )
//                                    }.getOrNull()
//                            }
                            Pair(filename, id3.await())
                        }
                    }.awaitAll()
                }

                // One directory, MANY media types. The real handler (Studio.kt:1086-1147) branches by
                // extension and builds the matching entity from the matching metadata: Audio from id3 (mp3),
                // Video from xmp (mp4), Image from xmp (png). Only the mp3 path is wired in the real app
                // today; the mp4/png branches are stubs carrying the intent, exactly as Studio.kt leaves them.
                val newAudios = mutableListOf<Audio>()
                val newVideos = mutableListOf<Video>()
                val newImages = mutableListOf<Image>()

                parsed.forEach { (filename, audio) ->

                    when {
                        // mp3 → Audio, from its id3 (+ the embedded cover written out as its own image file).
                        filename.endsWith("mp3") -> {
                            if (audio == null) {
                                println("audio 4 u $audio")
                                error("no id3")
                            }
                            if (audio.image.isBlank()) return@launch
                            println("go1 $filename ${audio.socialMediaBlueprint}")
                            newAudios += audio

                        }
                        // mp4 → Video, from its XMP (not id3). Studio.kt:1131 sketches the eventual mapping:
                        //   Video(project = xmp.projectName, genre = xmp.dmGenre, lyrics = xmp.dmLyrics,
                        //         orgId = xmp.mmOriginalDocumentID)
                        // Not wired yet, same as the real handler: Video carries `project` but not genre/
                        // lyrics/orgId, so it waits on those fields landing on Video.
                        filename.endsWith("mp4") -> {
                            // newVideos += Video(id = ids.uuidV7(), name = filename, project = xmp?.projectName ?: "Default")
                        }
                        // png → Image, from its XMP. Empty in the real handler too (Studio.kt:1144); mapping TBD.
                        filename.endsWith("png") -> {
                        }
                    }
                }

                if (newAudios.isNotEmpty() || newVideos.isNotEmpty() || newImages.isNotEmpty()) {
                    state.db.upsert(audios = newAudios, videos = newVideos, images = newImages)
                    newAudios.forEach { state.data.audios.map[it.id] = it }
                    newVideos.forEach { state.data.videos.map[it.id] = it }
                    newImages.forEach { state.data.images.map[it.id] = it }
                }

                require(newAudios.isNotEmpty() || newVideos.isNotEmpty() || newImages.isNotEmpty())

//                state._effects.tryEmit(UiEffect.TracksImported(newAudios.size))
                println()
                Unit
            }.onFailure {
                Log.e("[importDirectory]: sorry $it")
                println("[importDirectory] $it")
//                _effects.tryEmit(UiEffect.OperationFailed(OperationKind.IMPORT))
                Unit
            }
        } finally {
            state.isWorking = false
//            isImporting = false
            state.showMenu.hide()
            println("boom ${ state.data.audios.map.isNotEmpty()}")
        }
    }
}


fun base64SafeUrlFileName(name: String): String? {
    val stem = name.substringBeforeLast('.')
    return Uuid.parseOrNull(stem)?.let { uuid -> Base64.UrlSafe.withPadding(Base64.PaddingOption.ABSENT).encode(uuid.toByteArray()) + name.removePrefix(stem) }
}

private val GRADIENTS = listOf(
    Color(0xFFE57373) to Color(0xFFF06292), Color(0xFFBA68C8) to Color(0xFF9575CD),
    Color(0xFF7986CB) to Color(0xFF64B5F6), Color(0xFF4FC3F7) to Color(0xFF4DD0E1),
    Color(0xFF4DB6AC) to Color(0xFF81C784), Color(0xFFAED581) to Color(0xFFFF8A65),
    Color(0xFFFFB74D) to Color(0xFFA1887F),
)

// Artwork-first browse grouped by project (mirrors TabSection, specific to Audio). The selected
// project lives in state (state.audioDialog.project); "See All" re-searches scoped to it, back
// clears it. Each project = a full-span header + up to 12 preview cards; a card selects the audio.
@OptIn(ExperimentalLayoutApi::class, ExperimentalMaterial3Api::class,
    ExperimentalMaterial3ExpressiveApi::class
)
@Composable
fun MusicSelect(state: State) {
    val searchBarState = rememberSearchBarState()
    val textFieldState = rememberTextFieldState(state.audioDialog.lyrics.value)
    val scope = rememberCoroutineScope()
    LaunchedEffect(Unit) {
        snapshotFlow { textFieldState.text.toString() }.collect { state.audioDialog.searchLyrics(it) }
    }
    val inputField = @Composable {
        SearchBarDefaults.InputField(
            modifier = Modifier.fillMaxWidth().wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp).fillMaxWidth(),
            textFieldState = textFieldState,
            searchBarState = searchBarState,
            onSearch = { scope.launch { searchBarState.animateToCollapsed() } },
            placeholder = { Text("Search lyrics or keywords...") },
            leadingIcon = { Icon(Icons.Default.Search, contentDescription = "Search Lyrics") },
            trailingIcon = {
                if (textFieldState.text.isNotEmpty()) {
                    IconButton(onClick = { textFieldState.clearText() }) {
                        Icon(Icons.Default.Clear, contentDescription = "Clear Search")
                    }
                }
            },
            shape = MaterialTheme.shapes.extraLarge,
        )
    }
    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text("Songs Songs.kt") },
                subtitle = { Text("Search or add") },
                navigationIcon = {
                    if (state.nav.backStack.size > 1) {
                        IconButton(onClick = { state.nav.goBack() }) {
                            Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back")
                        }
                    }
                },
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = MaterialTheme.colorScheme.primaryContainer,
                    titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
                ),
            )
        },
//        bottomBar = { Footer(state) },
        floatingActionButton = {
            FloatingActionButton(onClick = { state.audioDialog.addSong() }) {
                Icon(Icons.Filled.Add, contentDescription = stringResource(Res.string.music_select_add_song))
            }
        },
    ) { padding ->





    LazyVerticalGrid(
        columns = GridCells.Adaptive(minSize = 150.dp),
        modifier = Modifier.fillMaxSize().padding(padding),
        contentPadding = PaddingValues(24.dp),
        horizontalArrangement = Arrangement.spacedBy(12.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        item(span = { GridItemSpan(maxLineSpan) }) {
            Box(modifier = Modifier.fillMaxWidth()) {
                SearchBar(
                    state = searchBarState,
                    modifier = Modifier.fillMaxWidth().wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp).fillMaxWidth(),
                    inputField = inputField,
                )
                ExpandedDockedSearchBarWithGap(state = searchBarState, inputField = inputField) {
                    LazyColumn(modifier = Modifier.fillMaxSize()) {
                        items(state.data.audios.list, key = { it.id }) { audio ->
                            ListItem(
                                headlineContent = { Text(audio.project) },
                                supportingContent = { audio.lyrics?.let { Text(it, maxLines = 2, overflow = TextOverflow.Ellipsis) } },
                                modifier = Modifier.clickable {
                                    state.audioDialog.playAudio(audio)
                                    scope.launch { searchBarState.animateToCollapsed() }
                                },
                            )
                        }
                    }
                }
            }
        }

                item(span = { GridItemSpan(maxLineSpan) }) {
                    Text(
                        text = stringResource(Res.string.music_select_import_title),
                        style = MaterialTheme.typography.headlineSmall,
                        modifier = Modifier.fillMaxWidth().wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp).fillMaxWidth(),
                    )
                }
                item(span = { GridItemSpan(maxLineSpan) }) {
                    Text(
                        text = stringResource(Res.string.music_select_import),
                        style = MaterialTheme.typography.bodyLarge,
                        modifier = Modifier.fillMaxWidth().wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp).fillMaxWidth(),
                    )
                }
                item(span = { GridItemSpan(maxLineSpan) }) {
                    Image(
                        painter = painterResource(Res.drawable.music_settings_import),
                        contentDescription = null,
                        contentScale = ContentScale.Crop,
                        modifier = Modifier
                            .fillMaxWidth()
                            .wrapContentWidth(Alignment.CenterHorizontally)
                            .widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)
                            .fillMaxWidth()
                            .height(140.dp)
                            .clip(MaterialTheme.shapes.extraLarge),
                    )
                }
                item(span = { GridItemSpan(maxLineSpan) }) {
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        modifier = Modifier.fillMaxWidth().wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp).fillMaxWidth().padding(bottom = 8.dp),
                    ) {
                        AssistChip(
                            onClick = { state.nav.openMusicServer() },
                            label = { Text(stringResource(Res.string.music_select_servers)) },
                        )
                        AssistChip(
                            onClick = { state.audioDialog.importDirectory() },
                            enabled = !state.isWorking,
                            label = { Text(stringResource(Res.string.menu_import_directory)) },
                        )
                        AssistChip(
                            onClick = { state.audioDialog.addSong() },
                            enabled = !state.isWorking,
                            label = { Text(stringResource(Res.string.music_select_add_song)) },
                        )
                    }
                }

                item(span = { GridItemSpan(maxLineSpan) }) {
                    Text(
                        text = stringResource(Res.string.music_select_title),
                        style = MaterialTheme.typography.headlineSmall,
                        modifier = Modifier.fillMaxWidth().wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp).fillMaxWidth(),
                    )
                }
                item(span = { GridItemSpan(maxLineSpan) }) {
                    Text(
                        text = stringResource(Res.string.music_select_search),
                        style = MaterialTheme.typography.bodyLarge,
                        modifier = Modifier.fillMaxWidth().wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp).fillMaxWidth(),
                    )
                }
                item(span = { GridItemSpan(maxLineSpan) }) {
                    Image(
                        painter = painterResource(Res.drawable.music_settings_song),
                        contentDescription = null,
                        contentScale = ContentScale.Crop,
                        modifier = Modifier
                            .fillMaxWidth()
                            .wrapContentWidth(Alignment.CenterHorizontally)
                            .widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)
                            .fillMaxWidth()
                            .height(140.dp)
                            .clip(MaterialTheme.shapes.extraLarge),
                    )
                }
                item(span = { GridItemSpan(maxLineSpan) }) {
                    OutlinedTextField(
                        value = state.audioDialog.lyrics.value,
                        onValueChange = { state.audioDialog.searchLyrics(it) },   // group defaults "" → clears project filter
                        modifier = Modifier.fillMaxWidth().wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp).fillMaxWidth(),
                        placeholder = { Text("Search lyrics or keywords...") },
                        leadingIcon = { Icon(Icons.Default.Search, contentDescription = "Search Lyrics") },
                        trailingIcon = {
                            if (state.audioDialog.lyrics.value.isNotEmpty()) {
                                IconButton(onClick = { state.audioDialog.searchLyrics() }) {
                                    Icon(Icons.Default.Clear, contentDescription = "Clear Search")
                                }
                            }
                        },
                        singleLine = true,
                        shape = MaterialTheme.shapes.extraLarge,
                    )
                }

                if (state.data.audios.list.isNotEmpty()) {
                    item(span = { GridItemSpan(maxLineSpan) }) {
                        Text(
                            text = stringResource(Res.string.music_select_results_title),
                            style = MaterialTheme.typography.headlineSmall,
                            modifier = Modifier.fillMaxWidth().wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp).fillMaxWidth().padding(top = 8.dp),
                        )
                    }
                    item(span = { GridItemSpan(maxLineSpan) }) {
                        Text(
                            text = stringResource(Res.string.music_select_results),
                            style = MaterialTheme.typography.bodyLarge,
                            modifier = Modifier.fillMaxWidth().wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp).fillMaxWidth(),
                        )
                    }
                }

                    state.data.audios.list.groupBy { it.project.takeIf { p -> p.isNotBlank() } ?: "Default" }
                        .forEach { (project, projectAudios) ->

                            // Full-span project header — "See All" re-searches scoped to it; back-arrow clears.
                            item(span = { GridItemSpan(maxLineSpan) }, key = "hdr-$project") {
                                Row(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .clickable {
                                            state.audioDialog.searchLyrics(
                                                state.audioDialog.lyrics.value,
                                                if (state.audioDialog.project.value.isNotBlank()) "" else project,
                                            )
                                        }
                                        .padding(vertical = 4.dp),
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                    verticalAlignment = Alignment.CenterVertically,
                                ) {
                                    Row(verticalAlignment = Alignment.CenterVertically) {
                                        if (state.audioDialog.project.value.isNotBlank()) {
                                            Icon(
                                                Icons.AutoMirrored.Filled.ArrowBack,
                                                contentDescription = "Back to projects",
                                                modifier = Modifier.padding(end = 4.dp).size(20.dp),
                                            )
                                        }
                                        HighlightText(
                                            text = project.uppercase(),
                                            query = state.audioDialog.lyrics.value,
                                            style = MaterialTheme.typography.titleMedium.copy(
                                                fontWeight = FontWeight.Bold
                                            ),
                                        )
                                    }
                                    if (state.audioDialog.project.value.isBlank()) {
                                        Row(verticalAlignment = Alignment.CenterVertically) {
                                            Text("See All (${projectAudios.size})")
                                            Spacer(Modifier.width(4.dp))
                                            Icon(
                                                Icons.AutoMirrored.Filled.ArrowForward,
                                                contentDescription = "View project",
                                                modifier = Modifier.size(16.dp),
                                            )
                                        }
                                    }
                                }
                            }

                            // The cards — the ONE place the card is written. Preview 12 per project until drilled in.
                            items(
                                if (state.audioDialog.project.value.isNotBlank()) projectAudios else projectAudios.take(12),
                                key = { it.id },
                            ) { audio ->
                                val brush = remember(audio.id) {
                                    val (a, b) = GRADIENTS[abs(audio.id.hashCode()) % GRADIENTS.size]
                                    Brush.linearGradient(listOf(a, b))
                                }
                                // Up to 3 lyric lines containing any search word; null when there's no query/match.
                                val snippet = remember(audio.lyrics, state.audioDialog.lyrics.value) {
                                    val q = state.audioDialog.lyrics.value.trim()
                                    val lyrics = audio.lyrics
                                    if (q.isBlank() || lyrics.isNullOrBlank() || !lyrics.contains(q, ignoreCase = true)) null
                                    else lyrics.split("\n")
                                        .filter { line -> q.split("\\s+".toRegex()).any { line.contains(it, ignoreCase = true) } }
                                        .take(3).joinToString("\n")
                                }

                                Column(Modifier.fillMaxWidth()) {
                                    Box(
                                        modifier = Modifier
                                            .fillMaxWidth()
                                            .aspectRatio(1f)
                                            .clip(MaterialTheme.shapes.medium)
                                            .background(brush),
                                        contentAlignment = Alignment.Center,
                                    ) {
                                        if (!audio.image.isNullOrBlank()) {
                                            AsyncImage(
                                                model = state.kv.withFsUrl(audio.image),
                                                contentDescription = audio.project,
                                                modifier = Modifier.fillMaxSize(),
                                            )
                                        } else {
                                            Text(
                                                text = audio.genre?.uppercase() ?: audio.project.uppercase(),
                                                color = Color.White,
                                                style = MaterialTheme.typography.labelLarge,
                                                fontWeight = FontWeight.Bold,
                                                textAlign = TextAlign.Center,
                                                maxLines = 3,
                                                overflow = TextOverflow.Ellipsis,
                                                modifier = Modifier.padding(8.dp),
                                            )
                                        }

                                        if (audio.like == true) {
                                            Icon(
                                                imageVector = Icons.Default.Favorite,
                                                contentDescription = "Favorite",
                                                tint = Color(0xFFE91E63),
                                                modifier = Modifier.align(Alignment.BottomStart).padding(8.dp).size(20.dp),
                                            )
                                        }

                                        IconButton(
                                            onClick = {
                                                if (!state.audio.isPlaying) state.audioDialog.playAudio(audio)
                                                    else state.audioDialog.pauseAudio()
                                            },
                                            modifier = Modifier.background(Color.Black.copy(alpha = 0.5f), CircleShape),
                                        ) {
                                            Icon(
                                                if (state.audio.isPlaying) Icons.Default.Pause else Icons.Default.PlayArrow,
                                                contentDescription = if (state.audio.isPlaying) "Pause" else "Play",
                                                tint = Color.White,
                                            )
                                        }
                                    }

                                    if (snippet != null) {
                                        HighlightText(
                                            text = snippet,
                                            query = state.audioDialog.lyrics.value,
                                            style = MaterialTheme.typography.bodySmall,
                                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                                            maxLines = 3,
                                            overflow = TextOverflow.Ellipsis,
                                            modifier = Modifier.padding(top = 4.dp).fillMaxWidth(),
                                        )
                                    }
                                }
                            }
                        }
                item(span = { GridItemSpan(maxLineSpan) }) {
                    Row(
                        modifier = Modifier.fillMaxWidth().padding(top = 16.dp),
                        horizontalArrangement = Arrangement.End,
                    ) {
                        Button(
                            onClick = { state.audioDialog.confirm() },
                            enabled = state.audioDialog.audio.value != null,
                        ) { Text("Confirm") }
                    }
                }
    }
    }
    if (state.audioDialog.existingAssetListFileRef.value != null) {
        AlertDialog(
            onDismissRequest = { state.audioDialog.existingAssetListFileRef.clear() },
            title = { Text("This file already exists") },
            text = { Text("${state.audioDialog.existingAssetListFileRef.value!!.name()} is already uploaded. Continue goes to the next step with the file that is already there. The file you picked is not uploaded again, and nothing is overwritten.") },
            confirmButton = {
                TextButton(onClick = { state.audioDialog.continueWithExistingFile() }) { Text("Continue") }
            },
            dismissButton = {
                TextButton(onClick = { state.audioDialog.existingAssetListFileRef.clear() }) { Text("Cancel") }
            },
        )
    }
    if (state.errorMessage != null) {
        AlertDialog(
            onDismissRequest = { state.audioDialog.closeError() },
            title = { Text("The song was not uploaded") },
            text = {
                Column(modifier = Modifier.selectableGroup(), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(state.errorMessage!!)
                    if (state.audioDialog.tooLongPlatformFile.value != null) {
                        ListItem(
                            headlineContent = { Text("Rename to ${base64SafeUrlFileName(state.audioDialog.tooLongPlatformFile.value!!.name)}") },
                            leadingContent = { RadioButton(selected = state.audioDialog.renameSelected, onClick = null) },
                            colors = ListItemDefaults.colors(containerColor = Color.Transparent),
                            modifier = Modifier.selectable(
                                selected = state.audioDialog.renameSelected,
                                onClick = { state.audioDialog.renameSelected = true },
                                role = Role.RadioButton,
                            ),
                        )
                    }
                }
            },
            confirmButton = {
                TextButton(
                    onClick = {
                        if (state.audioDialog.tooLongPlatformFile.value != null) state.audioDialog.uploadRenamed()
                        else state.audioDialog.closeError()
                    },
                    enabled = state.audioDialog.tooLongPlatformFile.value == null || state.audioDialog.renameSelected,
                ) { Text("OK") }
            },
            dismissButton = if (state.audioDialog.tooLongPlatformFile.value != null) {
                { TextButton(onClick = { state.audioDialog.closeError() }) { Text("Cancel") } }
            } else null,
        )
    }
}
