//package market.femi.music.song.extract.extracted
//
//import market.femi.NAMESPACE_MUSIC
//import androidx.compose.animation.AnimatedVisibility
//import androidx.compose.foundation.layout.Arrangement
//import androidx.compose.foundation.layout.Column
//import androidx.compose.foundation.layout.fillMaxSize
//import androidx.compose.foundation.layout.fillMaxWidth
//import androidx.compose.foundation.layout.height
//import androidx.compose.foundation.layout.padding
//import androidx.compose.foundation.layout.widthIn
//import androidx.compose.foundation.layout.wrapContentWidth
//import androidx.compose.foundation.rememberScrollState
//import androidx.compose.foundation.verticalScroll
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.ArrowBack
//import androidx.compose.material.icons.filled.Category
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.LinearProgressIndicator
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.material3.OutlinedTextField
//import androidx.compose.material3.Scaffold
//import androidx.compose.material3.Text
//import androidx.compose.material3.TextButton
//import androidx.compose.material3.TopAppBar
//import androidx.compose.material3.TopAppBarDefaults
//import androidx.compose.runtime.Composable
//import androidx.compose.runtime.LaunchedEffect
//import androidx.compose.runtime.getValue
//import androidx.compose.runtime.mutableStateOf
//import androidx.compose.runtime.remember
//import androidx.compose.runtime.setValue
//import androidx.compose.ui.Alignment
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.graphics.Color
//import androidx.compose.ui.text.style.TextOverflow
//import androidx.compose.ui.unit.dp
//import androidx.window.core.layout.WindowSizeClass
//import femi.app.shared.generated.resources.Res
//import femi.app.shared.generated.resources.music_extracted_genre
//import femi.app.shared.generated.resources.music_extracted_genre_title
//import kotlinx.coroutines.launch
//import market.femi.State
//import market.femi.models.MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_GENRE
//import org.jetbrains.compose.resources.stringResource
//
//@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
//@Composable
//fun ExtractedGenre(state: State, songId: Long) {
//    var byteArray by remember { mutableStateOf(ByteArray(0)) }
//    var working by remember { mutableStateOf(false) }
//    var error by remember { mutableStateOf<String?>(null) }
//    LaunchedEffect(songId) {
//        working = true
//        error = null
//        try {
//            byteArray = state.musicService.extractAsset(namespace = NAMESPACE_MUSIC, songId, MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_GENRE)
//        } catch (e: Exception) {
//            error = e.toString()
//        } finally {
//            working = false
//        }
//    }
//    Scaffold(
//        topBar = {
//            Column {
//                TopAppBar(
//                    title = { Text("Song $songId genre - ExtractedGenre.kt", maxLines = 1, overflow = TextOverflow.Ellipsis) },
//                    subtitle = { Text("Extraction process") },
//                    navigationIcon = {
//                        IconButton(onClick = { state.nav.goBack() }) {
//                            Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back")
//                        }
//                    },
//                    actions = {
//                        TextButton(
//                            enabled = byteArray.isNotEmpty() && !working,
//                            onClick = {
//                                state.scope.launch {
//                                    working = true
//                                    error = null
//                                    try {
//                                        state.assetService.createListFile(namespace = NAMESPACE_MUSIC, bytes = byteArray)
//                                        state.nav.openUi("music/song/extra-lyrics", songId)
//                                    } catch (e: Exception) {
//                                        error = e.toString()
//                                    } finally {
//                                        working = false
//                                    }
//                                }
//                            },
//                        ) {
//                            Text("Save")
//                        }
//                    },
//                    colors = TopAppBarDefaults.topAppBarColors(
//                        containerColor = MaterialTheme.colorScheme.primaryContainer,
//                        titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
//                    ),
//                )
//                AnimatedVisibility(visible = working) {
//                    LinearProgressIndicator(
//                        modifier = Modifier.fillMaxWidth().height(2.dp),
//                        color = MaterialTheme.colorScheme.primary,
//                        trackColor = Color.Transparent,
//                    )
//                }
//            }
//        },
//    ) { padding ->
//        Column(
//            modifier = Modifier
//                .fillMaxSize()
//                .padding(padding)
//                .verticalScroll(rememberScrollState())
//                .padding(24.dp),
//            verticalArrangement = Arrangement.spacedBy(16.dp),
//        ) {
//            Text(
//                text = stringResource(Res.string.music_extracted_genre_title),
//                style = MaterialTheme.typography.headlineSmall,
//                modifier = Modifier.fillMaxWidth().wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp).fillMaxWidth(),
//            )
//            Text(
//                text = stringResource(Res.string.music_extracted_genre),
//                style = MaterialTheme.typography.bodyLarge,
//                modifier = Modifier.fillMaxWidth().wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp).fillMaxWidth(),
//            )
//            error?.let {
//                Text(
//                    text = it,
//                    color = MaterialTheme.colorScheme.error,
//                    modifier = Modifier.fillMaxWidth().wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp).fillMaxWidth(),
//                )
//            }
//            if (byteArray.isNotEmpty()) {
//                OutlinedTextField(
//                    value = byteArray.decodeToString(),
//                    onValueChange = {},
//                    readOnly = true,
//                    label = { Text("Genre") },
//                    leadingIcon = { Icon(Icons.Filled.Category, contentDescription = null) },
//                    singleLine = true,
//                    modifier = Modifier.fillMaxWidth().wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp).fillMaxWidth(),
//                )
//            }
//        }
//    }
//}
//