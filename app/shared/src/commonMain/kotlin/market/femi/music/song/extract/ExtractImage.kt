package market.femi.music.song.extract

import androidx.compose.runtime.Composable
import femi.app.shared.generated.resources.Res
import femi.app.shared.generated.resources.extract_image
import femi.app.shared.generated.resources.music_extract_image
import femi.app.shared.generated.resources.music_extract_image_title
import market.femi.ExtractGenreRoute
import market.femi.State
import market.femi.models.MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_IMAGE

@Composable
fun ExtractImage(state: State, songId: Long) {
    ExtractAsset(
        state = state,
        songId = songId,
        extractType = MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_IMAGE,
        title = "Song $songId image - ExtractImage.kt",
        extractTitle = Res.string.music_extract_image_title,
        extract = Res.string.music_extract_image,
        extractImage = Res.drawable.extract_image,
        onNext = { state.nav.navigateTo(ExtractGenreRoute(songId)) },
    )
}
