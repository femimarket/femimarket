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
//import androidx.compose.foundation.layout.size
//import androidx.compose.foundation.layout.widthIn
//import androidx.compose.foundation.layout.wrapContentWidth
//import androidx.compose.foundation.rememberScrollState
//import androidx.compose.foundation.verticalScroll
//import androidx.compose.material.icons.Icons
//import androidx.compose.material.icons.automirrored.filled.ArrowBack
//import androidx.compose.material3.AlertDialog
//import androidx.compose.material3.ExperimentalMaterial3Api
//import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
//import androidx.compose.material3.Icon
//import androidx.compose.material3.IconButton
//import androidx.compose.material3.LinearProgressIndicator
//import androidx.compose.material3.MaterialTheme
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
//import androidx.compose.ui.layout.ContentScale
//import androidx.compose.ui.text.style.TextOverflow
//import androidx.compose.ui.unit.dp
//import androidx.window.core.layout.WindowSizeClass
//import coil3.compose.AsyncImage
//import femi.app.shared.generated.resources.Res
//import femi.app.shared.generated.resources.music_extracted_image
//import femi.app.shared.generated.resources.music_extracted_image_title
//import kotlinx.coroutines.launch
//import market.femi.State
//import market.femi.models.ASSET_LIST_FILE_MIME_AUDIO_MP3
//import market.femi.models.ASSET_LIST_FILE_MIME_IMAGE_JPG
//import market.femi.models.ASSET_LIST_FILE_MIME_IMAGE_PNG
//import market.femi.models.ASSET_LIST_FILE_MIME_TEXT_PLAIN
//import market.femi.models.AssetListFileRef
//import market.femi.models.GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_SONG_COVER
//import market.femi.models.MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_IMAGE
//import market.femi.services.AssetService
//import market.femi.services.GraphService
//import org.jetbrains.compose.resources.stringResource
//
//@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
//@Composable
//fun ExtractedImage(state: State, songId: Long) {
//    var assetListFile by remember { mutableStateOf(AssetListFileRef(ByteArray(0))) }
//    var byteArray by remember { mutableStateOf(ByteArray(0)) }
//    var working by remember { mutableStateOf(false) }
//    var error by remember { mutableStateOf<String?>(null) }
//    var coverExists by remember { mutableStateOf(false) }
//    LaunchedEffect(songId) {
//        working = true
//        error = null
//        try {
//            assetListFile = state.assetService.listFile(namespace = NAMESPACE_MUSIC, id = songId, ops = AssetService.ListFile.OPS_ID_EQ)
//            byteArray = state.musicService.extractAsset(namespace = NAMESPACE_MUSIC, songId, MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_IMAGE)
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
//                    title = {
//                        if (assetListFile.size > 0) {
//                            val ext = when (assetListFile.mime()) {
//                                ASSET_LIST_FILE_MIME_AUDIO_MP3 -> "mp3"
//                                ASSET_LIST_FILE_MIME_IMAGE_PNG -> "png"
//                                ASSET_LIST_FILE_MIME_IMAGE_JPG -> "jpg"
//                                ASSET_LIST_FILE_MIME_TEXT_PLAIN -> "txt"
//                                else -> "${assetListFile.mime()}"
//                            }
//                            Text("${assetListFile.id()}.$ext - ExtractedImage.kt", maxLines = 1, overflow = TextOverflow.Ellipsis)
//                        }
//                    },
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
//                                        if (state.graphService.listLink(namespace = NAMESPACE_MUSIC, bId = songId, linkType = GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_SONG_COVER, ops = GraphService.ListLink.OPS_B_ID_EQ or GraphService.ListLink.OPS_LINK_TYPE_EQ).size > 0) {
//                                            coverExists = true
//                                        } else {
//                                            val assetListFileRef = state.assetService.createListFile(namespace = NAMESPACE_MUSIC, bytes = byteArray)
//                                            state.graphService.createListLink(namespace = NAMESPACE_MUSIC, aId = assetListFileRef.id().toLong(), bId = songId, linkType = GRAPH_LIST_LINK_LINK_TYPE_ASSET_TYPE_SONG_COVER)
//                                            state.nav.openUi("music/song/extract-genre", songId)
//                                        }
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
//                text = stringResource(Res.string.music_extracted_image_title),
//                style = MaterialTheme.typography.headlineSmall,
//                modifier = Modifier.fillMaxWidth().wrapContentWidth(Alignment.CenterHorizontally).widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp).fillMaxWidth(),
//            )
//            Text(
//                text = stringResource(Res.string.music_extracted_image),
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
//                AsyncImage(
//                    model = byteArray,
//                    contentDescription = null,
//                    contentScale = ContentScale.Fit,
//                    modifier = Modifier
//                        .widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)
//                        .size(280.dp),
//                )
//            }
//        }
//    }
//    if (coverExists) {
//        AlertDialog(
//            onDismissRequest = {},
//            title = { Text("This song already has a cover") },
//            text = { Text("Its cover is not overwritten. Continue goes to the next step.") },
//            confirmButton = {
//                TextButton(onClick = {
//                    coverExists = false
//                    state.nav.openUi("music/song/extract-genre", songId)
//                }) { Text("Continue") }
//            },
//        )
//    }
//}
//