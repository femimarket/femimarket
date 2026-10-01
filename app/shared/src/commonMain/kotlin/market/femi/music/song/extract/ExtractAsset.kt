package market.femi.music.song.extract

import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.wrapContentWidth
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material3.AssistChip
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.window.core.layout.WindowSizeClass
import coil3.compose.AsyncImage
import market.femi.ActiveShowState
import market.femi.State
import market.femi.models.MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_IMAGE
import market.femi.services.LogService
import market.femi.services.createRealLogService
import org.jetbrains.compose.resources.DrawableResource
import org.jetbrains.compose.resources.StringResource
import org.jetbrains.compose.resources.painterResource
import org.jetbrains.compose.resources.stringResource

class ExtractAssetState(private val state: State) : ActiveShowState(load = { state.isWorking = it }) {
    private val log: LogService = createRealLogService("ExtractAssetState")
    var byteArray by mutableStateOf(ByteArray(0))

    fun extractAsset(songId: Long, extractType: UByte) {
        working(state.scope, log, ::extractAsset.name, requireShown = false) {
            byteArray = state.musicService.extractAsset(songId, extractType)
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class, ExperimentalLayoutApi::class)
@Composable
fun ExtractAsset(
    state: State,
    songId: Long,
    extractType: UByte,
    title: String,
    extractTitle: StringResource,
    extract: StringResource,
    extractImage: DrawableResource,
    onNext: () -> Unit,
) {
    LaunchedEffect(songId, extractType) {
        state.music.extractAssetState.byteArray = ByteArray(0)
        state.music.extractAssetState.err = ""
    }

    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text(title, maxLines = 1, overflow = TextOverflow.Ellipsis) },
                subtitle = { Text("Extraction process") },
                navigationIcon = {
                    IconButton(onClick = { state.nav.goBack() }) {
                        Icon(Icons.AutoMirrored.Filled.ArrowBack, contentDescription = "Back")
                    }
                },
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = MaterialTheme.colorScheme.primaryContainer,
                    titleContentColor = MaterialTheme.colorScheme.onPrimaryContainer,
                ),
            )
        },
    ) { padding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(padding)
                .verticalScroll(rememberScrollState())
                .wrapContentWidth(Alignment.CenterHorizontally)
                .widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)
                .fillMaxWidth()
                .padding(24.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            Text(
                text = stringResource(extractTitle),
                style = MaterialTheme.typography.headlineSmall,
            )
            Text(
                text = stringResource(extract),
                style = MaterialTheme.typography.bodyLarge,
            )
            if (state.music.extractAssetState.err.isNotEmpty()) {
                Text(
                    text = state.music.extractAssetState.err,
                    color = MaterialTheme.colorScheme.error,
                )
            }
            when {
                state.music.extractAssetState.byteArray.isEmpty() -> Image(
                    painter = painterResource(extractImage),
                    contentDescription = null,
                    contentScale = ContentScale.Crop,
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(140.dp)
                        .clip(MaterialTheme.shapes.extraLarge),
                )
                extractType == MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_IMAGE -> AsyncImage(
                    model = state.music.extractAssetState.byteArray,
                    contentDescription = null,
                    contentScale = ContentScale.Crop,
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(140.dp)
                        .clip(MaterialTheme.shapes.extraLarge),
                )
                else -> Text(
                    text = state.music.extractAssetState.byteArray.decodeToString(),
                    style = MaterialTheme.typography.bodyLarge,
                )
            }
            FlowRow(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                AssistChip(
                    onClick = { state.music.extractAssetState.extractAsset(songId, extractType) },
                    enabled = !state.music.extractAssetState.isWorking,
                    leadingIcon = if (state.music.extractAssetState.isWorking) {
                        { CircularProgressIndicator(modifier = Modifier.size(20.dp), strokeWidth = 2.dp) }
                    } else {
                        null
                    },
                    label = { Text("Extract") },
                )
                AssistChip(
                    onClick = onNext,
                    label = { Text(if (state.music.extractAssetState.byteArray.isNotEmpty()) "Next" else "Skip") },
                )
            }
        }
    }
}
