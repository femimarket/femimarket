package market.femi.ui

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier

// The UI layer's side of NativeVideoDecoder.getCurrentTexture(): it shows the opaque handle the platform's decoder
// gave back, scaled to fit inside `modifier`'s box with the picture's own shape kept. A null handle shows black.
// `refresh` changes on every screen refresh, so a handle that is the same object holding a new picture is drawn again.
@Composable
expect fun VideoTexture(texture: Any?, refresh: Int, modifier: Modifier)
