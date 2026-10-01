package market.femi.music.song.extract

import androidx.compose.runtime.Composable
import femi.app.shared.generated.resources.Res
import femi.app.shared.generated.resources.extract_lyrics
import femi.app.shared.generated.resources.music_extract_lyrics
import femi.app.shared.generated.resources.music_extract_lyrics_title
import market.femi.ExtraProjectRoute
import market.femi.State
import market.femi.models.MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_LYRICS

@Composable
fun ExtraLyrics(state: State, songId: Long) {
    ExtractAsset(
        state = state,
        songId = songId,
        extractType = MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_LYRICS,
        title = "Song $songId lyrics - ExtraLyrics.kt",
        extractTitle = Res.string.music_extract_lyrics_title,
        extract = Res.string.music_extract_lyrics,
        extractImage = Res.drawable.extract_lyrics,
        onNext = { state.nav.navigateTo(ExtraProjectRoute(songId)) },
    )
}
