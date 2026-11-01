package market.femi.ui

import androidx.compose.runtime.Composable
import coil3.ImageLoader
import coil3.compose.setSingletonImageLoaderFactory
import coil3.network.ktor3.KtorNetworkFetcherFactory

/** Images load through the app's own HTTP client, so a picture carries the Basic login a page asked for, as in a browser. */
@Composable
fun HttpImages(state: State) {
    setSingletonImageLoaderFactory { context ->
        ImageLoader.Builder(context)
            .components { add(KtorNetworkFetcherFactory(httpClient = state.http.client)) }
            .build()
    }
}
