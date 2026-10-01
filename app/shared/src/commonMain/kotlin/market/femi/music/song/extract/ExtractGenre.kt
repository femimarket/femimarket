package market.femi.music.song.extract

import androidx.compose.runtime.Composable
import femi.app.shared.generated.resources.Res
import femi.app.shared.generated.resources.extract_genre
import femi.app.shared.generated.resources.music_extract_genre
import femi.app.shared.generated.resources.music_extract_genre_title
import market.femi.ExtraLyricsRoute
import market.femi.State
import market.femi.models.MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_GENRE

@Composable
fun ExtractGenre(state: State, songId: Long) {
    ExtractAsset(
        state = state,
        songId = songId,
        extractType = MUSIC_EXTRACT_ASSET_EXTRACT_TYPE_GENRE,
        title = "Song $songId genre - ExtractGenre.kt",
        extractTitle = Res.string.music_extract_genre_title,
        extract = Res.string.music_extract_genre,
        extractImage = Res.drawable.extract_genre,
        onNext = { state.nav.navigateTo(ExtraLyricsRoute(songId)) },
    )
}
