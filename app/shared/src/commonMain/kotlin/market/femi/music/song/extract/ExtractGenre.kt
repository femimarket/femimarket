//package market.femi.music.song.extract
//
//import androidx.compose.foundation.Image
//import androidx.compose.foundation.layout.fillMaxWidth
//import androidx.compose.foundation.layout.height
//import androidx.compose.foundation.layout.widthIn
//import androidx.compose.foundation.layout.wrapContentWidth
//import androidx.compose.material3.MaterialTheme
//import androidx.compose.runtime.Composable
//import androidx.compose.ui.Alignment
//import androidx.compose.ui.Modifier
//import androidx.compose.ui.draw.clip
//import androidx.compose.ui.layout.ContentScale
//import androidx.compose.ui.unit.dp
//import androidx.window.core.layout.WindowSizeClass
//import femi.app.shared.generated.resources.Res
//import femi.app.shared.generated.resources.extract_genre
//import femi.app.shared.generated.resources.music_extract_genre
//import femi.app.shared.generated.resources.music_extract_genre_title
//import market.femi.State
//import org.jetbrains.compose.resources.painterResource
//
//@Composable
//fun ExtractGenre(state: State, songId: Long) {
//    ExtractAsset(
//        state = state,
//        title = "Song $songId genre - ExtractGenre.kt",
//        extractTitle = Res.string.music_extract_genre_title,
//        extract = Res.string.music_extract_genre,
//        onExtract = { state.nav.openUi("music/song/extracted-genre", songId) },
//        onNext = { state.nav.openUi("music/song/extra-lyrics", songId) },
//    ) {
//        Image(
//            painter = painterResource(Res.drawable.extract_genre),
//            contentDescription = null,
//            contentScale = ContentScale.Crop,
//            modifier = Modifier
//                .fillMaxWidth()
//                .wrapContentWidth(Alignment.CenterHorizontally)
//                .widthIn(max = WindowSizeClass.WIDTH_DP_EXPANDED_LOWER_BOUND.dp)
//                .fillMaxWidth()
//                .height(140.dp)
//                .clip(MaterialTheme.shapes.extraLarge),
//        )
//    }
//}
//