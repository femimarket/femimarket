package market.femi

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.tooling.preview.Preview
import market.femi.ui.UiScreen

@Composable
fun App(
    state: State= remember { State() }
) {
    UiScreen(state, "app", 0, "")
}

@Preview
@Composable
fun PreviewApp(){
    App(fakeState())
}
