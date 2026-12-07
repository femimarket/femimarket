package market.femi.ui

import androidx.compose.runtime.Composable

/** The whole reader, as a browser window: the pages of the site `state` opens, their history, logins and audio. */
@Composable
fun UiApp(state: State) {
    Router(state)
    AudioSync(state)
    MediaSync(state)
}
